//! Tauri commands: thin wrappers over the Vestige crates. Errors are codes ([`IpcError`]) that
//! the UI translates; nothing personal ever appears in an error or a log line (emails are
//! logged masked, passwords never).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use secrecy::SecretString;
use tauri::State;
use vestige_core::EmailAddress;
use vestige_core::plan::{StepKind, build_plan};
use vestige_core::scan::{BreachCheck, EmailKey, ScanResult, demo_result};
use vestige_core::scoring::ScoringWeights;
use vestige_ipc::{
    AcceptConsent, ActionPlanView, AppStatus, CONSENT_VERSION, DisplayMode, EmailPayload, EmailRef,
    IpcError, MAX_PROFILE_EMAILS, MAX_PROFILE_USERNAMES, Profile, ProfileEmail, ResetStorage,
    ScanRequest, SetDisplayMode, SetFlag, SetLocale, SetTheme, StepResolved, Theme,
    USERNAME_NOTICE_VERSION, UsernameCheckStatus, UsernamePayload, WEBVIEW_NOTICE_VERSION,
    normalize_username,
};
use vestige_providers::cache::{CacheKeyer, RefKind};
use vestige_providers::profiles::{CheckControl, UsernameInput, check_usernames as run_check};
use vestige_providers::scan::{
    ScanRequest as RunRequest, breach_check_without_removed, run_breach_check, unix_seconds,
};
use vestige_providers::service::EmailBreachService;
use vestige_storage::{Database, SettingKey};

use crate::cache::DbCache;
use crate::clock::{now_unix, today, today_utc};
use crate::results;
use crate::state::{AppState, SharedStorage, lock};

type CmdResult<T> = Result<T, IpcError>;

/// Runs `f` with the open database, or fails if storage is unavailable.
pub(crate) fn with_db<R>(
    state: &AppState,
    f: impl FnOnce(&Database) -> CmdResult<R>,
) -> CmdResult<R> {
    let storage = state.storage();
    let db = storage.db.as_ref().ok_or(IpcError::Storage)?;
    f(db)
}

/// Logs a storage error (no personal data in it) and maps it to a code.
pub(crate) fn storage_err(err: vestige_storage::StorageError) -> IpcError {
    tracing::error!(error = %err, "storage operation failed");
    IpcError::Storage
}

pub(crate) fn save(db: &Database, key: SettingKey, value: &str) -> CmdResult<()> {
    db.set_setting(key, value).map_err(storage_err)
}

fn read(db: &Database, key: SettingKey) -> Option<String> {
    db.setting(key).unwrap_or_else(|err| {
        tracing::error!(error = %err, setting = key.as_str(), "could not read setting");
        None
    })
}

pub(crate) fn flag(db: &Database, key: SettingKey) -> bool {
    read(db, key).as_deref() == Some("true")
}

pub(crate) fn status(state: &AppState) -> AppStatus {
    let storage = state.storage();
    let app_version = env!("CARGO_PKG_VERSION").to_owned();
    let offline = state.offline.is_offline();
    let test_data = state.mode != crate::datadir::DataMode::Real;
    let Some(db) = storage.db.as_ref() else {
        return AppStatus {
            app_version,
            storage_problem: storage.problem,
            cipher_version: None,
            consent_accepted: false,
            walkthrough_done: false,
            theme: Theme::default(),
            locale: None,
            offline,
            demo: false,
            username_notice_accepted: false,
            webview_notice_due: false,
            username_host_sites: false,
            username_host_site_count: host_site_count(state),
            test_data,
            generator: vestige_core::generator::GeneratorOptions::default(),
            display: DisplayMode::default(),
            display_chosen: false,
            start_here_dismissed: false,
        };
    };
    let display = read(db, SettingKey::DisplayMode);
    let consent_accepted = consent_current(db);
    AppStatus {
        app_version,
        storage_problem: None,
        cipher_version: storage.cipher_version.clone(),
        consent_accepted,
        walkthrough_done: flag(db, SettingKey::WalkthroughDone),
        theme: read(db, SettingKey::Theme)
            .as_deref()
            .and_then(Theme::parse)
            .unwrap_or_default(),
        locale: read(db, SettingKey::Locale),
        offline,
        demo: flag(db, SettingKey::DemoMode),
        username_notice_accepted: notice_accepted(db),
        // WebView2 is the Windows web engine: the notice is about it only.
        webview_notice_due: cfg!(windows) && !webview_notice_dismissed(db),
        username_host_sites: flag(db, SettingKey::UsernameHostSites),
        username_host_site_count: host_site_count(state),
        test_data,
        generator: read(db, SettingKey::GeneratorOptions)
            .and_then(|json| {
                serde_json::from_str::<vestige_core::generator::GeneratorOptions>(&json).ok()
            })
            .map(vestige_core::generator::GeneratorOptions::normalized)
            .unwrap_or_default(),
        display: display
            .as_deref()
            .and_then(DisplayMode::parse)
            .unwrap_or_default(),
        display_chosen: display.as_deref().and_then(DisplayMode::parse).is_some(),
        start_here_dismissed: flag(db, SettingKey::StartHereDismissed),
    }
}

/// The current version of the ethical-use disclaimer was accepted (same check everywhere).
fn consent_current(db: &Database) -> bool {
    read(db, SettingKey::ConsentVersion)
        .and_then(|v| v.parse::<u32>().ok())
        .is_some_and(|v| v >= CONSENT_VERSION)
}

fn notice_accepted(db: &Database) -> bool {
    read(db, SettingKey::UsernameNotice)
        .and_then(|v| v.parse::<u32>().ok())
        .is_some_and(|v| v >= USERNAME_NOTICE_VERSION)
}

/// How many sites of the list put the username in the host name (skipped by default).
fn host_site_count(state: &AppState) -> u32 {
    state
        .sites
        .as_ref()
        .map_or(0, |list| list.skipped.username_in_host)
}

fn webview_notice_dismissed(db: &Database) -> bool {
    read(db, SettingKey::WebviewNotice)
        .and_then(|v| v.parse::<u32>().ok())
        .is_some_and(|v| v >= WEBVIEW_NOTICE_VERSION)
}

/// The latest saved result, if it can be read.
fn latest(db: &Database) -> CmdResult<Option<ScanResult>> {
    results::load_latest(db)
}

/// Saves a result as the latest one, and adds its history entry.
fn save_result(storage: &SharedStorage, result: &ScanResult) -> CmdResult<()> {
    let guard = lock(storage);
    let db = guard.db.as_ref().ok_or(IpcError::Storage)?;
    results::save_new(db, result, now_unix_u64())
}

/// Rewrites the latest saved result in place (after an email address was removed).
fn replace_latest(storage: &SharedStorage, result: &ScanResult) -> CmdResult<()> {
    let guard = lock(storage);
    let db = guard.db.as_ref().ok_or(IpcError::Storage)?;
    results::replace(db, result)
}

/// Opaque references of the profile's current emails and usernames, to match saved results.
fn email_keys(keyer: &CacheKeyer, emails: &[EmailAddress]) -> Vec<EmailKey> {
    emails
        .iter()
        .map(|e| EmailKey {
            masked: e.masked(),
            email_ref: keyer.subject_ref(RefKind::Email, e.expose()),
        })
        .collect()
}

fn user_refs(keyer: &CacheKeyer, usernames: &[String]) -> Vec<String> {
    usernames
        .iter()
        .map(|u| keyer.subject_ref(RefKind::Username, u))
        .collect()
}

fn parse_emails(stored: &[String]) -> Vec<EmailAddress> {
    stored
        .iter()
        .filter_map(|e| EmailAddress::parse(e).ok())
        .collect()
}

/// The profile as the window may see it: email addresses masked, named by row id.
fn profile(db: &Database) -> CmdResult<Profile> {
    let emails = db
        .email_entries()
        .map_err(storage_err)?
        .into_iter()
        .filter_map(|(id, email)| {
            let masked = EmailAddress::parse(&email).ok()?.masked();
            Some(ProfileEmail { id, masked })
        })
        .collect();
    Ok(Profile {
        emails,
        usernames: db.usernames().map_err(storage_err)?,
    })
}

#[tauri::command]
pub(crate) fn app_status(state: State<'_, AppState>) -> AppStatus {
    tracing::debug!("app_status");
    status(&state)
}

#[tauri::command]
pub(crate) fn accept_consent(state: State<'_, AppState>, payload: AcceptConsent) -> CmdResult<()> {
    tracing::debug!("accept_consent");
    if !payload.own_data || payload.version != CONSENT_VERSION {
        return Err(IpcError::ConsentRequired);
    }
    with_db(&state, |db| {
        save(db, SettingKey::ConsentVersion, &CONSENT_VERSION.to_string())?;
        save(db, SettingKey::ConsentDate, &today_utc())
    })
}

#[tauri::command]
pub(crate) fn finish_walkthrough(state: State<'_, AppState>) -> CmdResult<()> {
    tracing::debug!("finish_walkthrough");
    with_db(&state, |db| save(db, SettingKey::WalkthroughDone, "true"))
}

#[tauri::command]
pub(crate) fn set_theme(state: State<'_, AppState>, payload: SetTheme) -> CmdResult<()> {
    tracing::debug!(theme = payload.theme.as_str(), "set_theme");
    with_db(&state, |db| {
        save(db, SettingKey::Theme, payload.theme.as_str())
    })
}

/// Simple or Advanced view, from the first-run question, the top-bar switch or Settings.
/// Display only: saved like the theme (one of two fixed values), no network request.
#[tauri::command]
pub(crate) fn set_display_mode(
    state: State<'_, AppState>,
    payload: SetDisplayMode,
) -> CmdResult<AppStatus> {
    tracing::debug!(mode = payload.mode.as_str(), "set_display_mode");
    with_db(&state, |db| {
        save(db, SettingKey::DisplayMode, payload.mode.as_str())
    })?;
    Ok(status(&state))
}

#[tauri::command]
pub(crate) fn set_locale(state: State<'_, AppState>, payload: SetLocale) -> CmdResult<()> {
    if !matches!(payload.locale.as_str(), "fr-CA" | "en-CA") {
        return Err(IpcError::Internal);
    }
    // Logged only once it is known to be one of the two fixed values.
    tracing::debug!(locale = %payload.locale, "set_locale");
    with_db(&state, |db| save(db, SettingKey::Locale, &payload.locale))
}

/// "Start fresh" from the storage error screen. Requires the user's explicit confirmation and
/// is refused unless the data is unreadable. Returns the new status.
#[tauri::command]
pub(crate) fn reset_storage(
    state: State<'_, AppState>,
    payload: ResetStorage,
) -> CmdResult<AppStatus> {
    tracing::debug!("reset_storage");
    if !payload.confirmed {
        return Err(IpcError::Internal);
    }
    state.reset().map_err(|_| IpcError::Storage)?;
    Ok(status(&state))
}

#[tauri::command]
pub(crate) fn get_profile(state: State<'_, AppState>) -> CmdResult<Profile> {
    with_db(&state, profile)
}

#[tauri::command]
pub(crate) fn add_email(state: State<'_, AppState>, payload: EmailPayload) -> CmdResult<Profile> {
    let email = EmailAddress::parse(&payload.email).map_err(|_| IpcError::InvalidEmail)?;
    tracing::debug!(email = %email, "add_email");
    with_db(&state, |db| {
        let stored = db.emails().map_err(storage_err)?;
        if stored.iter().any(|e| e == email.expose()) {
            return Err(IpcError::AlreadyAdded);
        }
        if stored.len() >= MAX_PROFILE_EMAILS {
            return Err(IpcError::ProfileFull);
        }
        if !db
            .add_email(email.expose(), now_unix())
            .map_err(storage_err)?
        {
            return Err(IpcError::AlreadyAdded);
        }
        profile(db)
    })
}

/// Removes an address from the profile, and with it everything Vestige kept about it: its saved
/// lookup is deleted, and the latest result is rebuilt without it (from the saved lookups of the
/// addresses that remain, no network), so its breaches stop showing and scoring at once.
#[tauri::command]
pub(crate) async fn remove_email(
    state: State<'_, AppState>,
    payload: EmailRef,
) -> CmdResult<Profile> {
    // The window names the address by its id: it never holds the address itself.
    let found = with_db(&state, |db| db.email_by_id(payload.id).map_err(storage_err))?;
    let Some(email) = found.and_then(|e| EmailAddress::parse(&e).ok()) else {
        // Already gone: nothing to do.
        return with_db(&state, profile);
    };
    tracing::debug!(email = %email, "remove_email");
    let (updated, stored, previous) = with_db(&state, |db| {
        db.remove_email(email.expose()).map_err(storage_err)?;
        Ok((profile(db)?, db.emails().map_err(storage_err)?, latest(db)?))
    })?;
    let Ok(keyer) = state.keyer() else {
        // No key means nothing was ever cached or scanned in this state.
        return Ok(updated);
    };
    let service = EmailBreachService::new(
        Vec::new(),
        Arc::new(DbCache::new(state.storage.clone())),
        keyer,
        state.offline.clone(),
    );
    service.forget(&email).await;

    let Some(previous) = previous else {
        return Ok(updated);
    };
    if let Some(checked_at) = previous.breach_checked_at() {
        let before = BreachCheck {
            checked_at,
            emails: previous.emails.clone(),
            password: previous.password,
            breaches: previous.breaches.clone(),
        };
        let check = breach_check_without_removed(&service, before, &parse_emails(&stored)).await;
        let result = ScanResult::build(
            previous.scanned_at,
            previous.as_of,
            Some(check),
            previous.profiles.clone(),
            &ScoringWeights::DEFAULT,
        );
        replace_latest(&state.storage, &result)?;
    }
    Ok(updated)
}

#[tauri::command]
pub(crate) fn add_username(
    state: State<'_, AppState>,
    payload: UsernamePayload,
) -> CmdResult<Profile> {
    let username = normalize_username(&payload.username).ok_or(IpcError::InvalidUsername)?;
    tracing::debug!("add_username");
    with_db(&state, |db| {
        let stored = db.usernames().map_err(storage_err)?;
        if stored.contains(&username) {
            return Err(IpcError::AlreadyAdded);
        }
        if stored.len() >= MAX_PROFILE_USERNAMES {
            return Err(IpcError::ProfileFull);
        }
        if !db
            .add_username(&username, now_unix())
            .map_err(storage_err)?
        {
            return Err(IpcError::AlreadyAdded);
        }
        profile(db)
    })
}

#[tauri::command]
pub(crate) fn remove_username(
    state: State<'_, AppState>,
    payload: UsernamePayload,
) -> CmdResult<Profile> {
    let username = normalize_username(&payload.username).ok_or(IpcError::InvalidUsername)?;
    tracing::debug!("remove_username");
    with_db(&state, |db| {
        db.remove_username(&username).map_err(storage_err)?;
        profile(db)
    })
}

/// Marks a breach check or username check as running for as long as it lives (also inside the
/// background task of a username check).
struct ScanGuard(Arc<AtomicBool>);

impl ScanGuard {
    fn acquire(flag: &Arc<AtomicBool>) -> CmdResult<Self> {
        if flag.swap(true, Ordering::SeqCst) {
            return Err(IpcError::ScanInProgress);
        }
        Ok(Self(flag.clone()))
    }
}

impl Drop for ScanGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// "Check my exposure": every email through XposedOrNot (with cache fallback), the optional password
/// through Pwned Passwords (k-anonymity), then scoring and the summary, combined with the latest
/// username check. In demo mode, returns the fake "Typical" example and touches nothing.
#[tauri::command]
pub(crate) async fn run_scan(
    state: State<'_, AppState>,
    mut payload: ScanRequest,
) -> CmdResult<ScanResult> {
    let (demo, consent, stored, usernames, previous) = with_db(&state, |db| {
        Ok((
            flag(db, SettingKey::DemoMode),
            consent_current(db),
            db.emails().map_err(storage_err)?,
            db.usernames().map_err(storage_err)?,
            latest(db)?,
        ))
    })?;
    if demo {
        tracing::info!("demo scan (fake data)");
        return Ok(demo_result());
    }
    if !consent {
        return Err(IpcError::ConsentRequired);
    }
    let emails = parse_emails(&stored);
    if emails.is_empty() {
        return Err(IpcError::NoEmails);
    }
    let keyer = state.keyer()?;
    let _running = ScanGuard::acquire(&state.scanning)?;
    let client = state.client.clone().ok_or(IpcError::Internal)?;

    // The password becomes a secret immediately; the payload wipes any copy it still holds.
    let password = payload.password.take().map(SecretString::from);
    drop(payload);

    tracing::info!(
        emails = emails.len(),
        offline = state.offline.is_offline(),
        "scan started"
    );
    let xposedornot = Arc::new(state.xposedornot(client.clone()));
    let pwned = state.pwned_passwords(client);
    let service = EmailBreachService::new(
        vec![xposedornot],
        Arc::new(DbCache::new(state.storage.clone())),
        keyer.clone(),
        state.offline.clone(),
    );
    let check = run_breach_check(
        &service,
        &pwned,
        &state.offline,
        RunRequest {
            emails: &emails,
            password: password.as_ref(),
            now: SystemTime::now(),
        },
    )
    .await;
    drop(password);

    // Keep the latest username check, minus usernames removed since.
    let profiles = previous.and_then(|p| p.profiles_for(&user_refs(&keyer, &usernames)));
    let result = ScanResult::build(
        check.checked_at,
        today(),
        Some(check),
        profiles,
        &ScoringWeights::DEFAULT,
    );
    save_result(&state.storage, &result)?;
    Ok(result)
}

/// The latest scan (or the demo example in demo mode). Results of usernames removed since the
/// check are left out (and no longer score), without waiting for the next check.
#[tauri::command]
pub(crate) fn latest_scan(state: State<'_, AppState>) -> CmdResult<Option<ScanResult>> {
    let (result, usernames) = with_db(&state, |db| {
        if flag(db, SettingKey::DemoMode) {
            return Ok((Some(demo_result()), None));
        }
        Ok((latest(db)?, Some(db.usernames().map_err(storage_err)?)))
    })?;
    match (result, usernames) {
        (Some(result), Some(usernames)) => Ok(Some(match state.keyer() {
            Ok(keyer) => without_removed_usernames(result, &user_refs(&keyer, &usernames)),
            Err(_) => result,
        })),
        (result, _) => Ok(result),
    }
}

/// Drops the username results of usernames that are no longer in the profile, rescoring only
/// when something was dropped.
fn without_removed_usernames(result: ScanResult, current_refs: &[String]) -> ScanResult {
    let profiles = result.profiles_for(current_refs);
    if profiles == result.profiles {
        return result;
    }
    let breach = result.breach_checked_at().map(|checked_at| BreachCheck {
        checked_at,
        emails: result.emails.clone(),
        password: result.password,
        breaches: result.breaches.clone(),
    });
    ScanResult::build(
        result.scanned_at,
        result.as_of,
        breach,
        profiles,
        &ScoringWeights::DEFAULT,
    )
}

/// The action plan for the latest scan (or the demo example), with the cards its steps use and
/// the steps marked resolved. Built locally: opening the plan or a card makes no network call.
#[tauri::command]
pub(crate) fn get_action_plan(state: State<'_, AppState>) -> CmdResult<ActionPlanView> {
    let (demo, scan, resolved) = {
        let scan = latest_scan(state.clone())?;
        with_db(&state, |db| {
            let demo = flag(db, SettingKey::DemoMode);
            let resolved = if demo {
                state
                    .demo_resolved
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .iter()
                    .cloned()
                    .collect()
            } else {
                db.resolved_steps().map_err(storage_err)?
            };
            Ok((demo, scan, resolved))
        })?
    };
    let Some(scan) = scan else {
        return Ok(ActionPlanView {
            demo,
            ..ActionPlanView::default()
        });
    };
    let plan = build_plan(&scan, &state.cards);
    let used: std::collections::BTreeSet<&str> = plan
        .steps
        .iter()
        .filter_map(|s| match &s.kind {
            StepKind::BreachedAccount { card, .. } | StepKind::PublicProfile { card, .. } => {
                card.as_deref()
            }
            _ => None,
        })
        .collect();
    let cards = state
        .cards
        .iter()
        .filter(|c| used.contains(c.id.as_str()))
        .cloned()
        .collect();
    Ok(ActionPlanView {
        steps: plan.steps,
        cards,
        resolved,
        demo,
        has_scan: true,
    })
}

/// The verified cards that cover sites of the username check, for the Profiles details panel.
/// Bundled data: no network call.
#[tauri::command]
pub(crate) fn profile_cards(state: State<'_, AppState>) -> Vec<vestige_core::remediation::Card> {
    state
        .cards
        .iter()
        .filter(|c| !c.wmn_sites.is_empty())
        .cloned()
        .collect()
}

/// Longest step key accepted (keys are built by the plan: "breach:<id>", "profile:<site>:<ref>").
const MAX_STEP_KEY: usize = 300;

/// Marks a plan step resolved or not. Stored locally; never changes the score. In demo mode the
/// mark is kept in memory only.
///
/// Only a step of the current plan can be marked: the window cannot store arbitrary text. A
/// mark can always be removed (its step may have left the plan since).
#[tauri::command]
pub(crate) fn set_step_resolved(
    state: State<'_, AppState>,
    payload: StepResolved,
) -> CmdResult<()> {
    if payload.key.is_empty()
        || payload.key.len() > MAX_STEP_KEY
        || payload.key.chars().any(char::is_control)
    {
        return Err(IpcError::Internal);
    }
    if payload.resolved {
        let plan = get_action_plan(state.clone())?;
        if !plan.steps.iter().any(|step| step.key == payload.key) {
            return Err(IpcError::Internal);
        }
    }
    with_db(&state, |db| {
        if flag(db, SettingKey::DemoMode) {
            let mut demo = state
                .demo_resolved
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if payload.resolved {
                demo.insert(payload.key.clone());
            } else {
                demo.remove(&payload.key);
            }
            return Ok(());
        }
        db.set_step_resolved(&payload.key, payload.resolved, now_unix())
            .map_err(storage_err)
    })
}

/// The user confirmed the username-check notice ("each site will see a request").
#[tauri::command]
pub(crate) fn accept_username_notice(state: State<'_, AppState>) -> CmdResult<AppStatus> {
    tracing::info!("username notice accepted");
    with_db(&state, |db| {
        save(
            db,
            SettingKey::UsernameNotice,
            &USERNAME_NOTICE_VERSION.to_string(),
        )
    })?;
    Ok(status(&state))
}

/// "Check my usernames": starts the check in the background and returns at once. The UI polls
/// [`username_check_status`] for progress and loads the result with [`latest_scan`] at the end.
/// Refused in offline mode, before the notice is confirmed, and while another check runs.
#[tauri::command]
pub(crate) fn check_usernames(state: State<'_, AppState>) -> CmdResult<()> {
    let (host_sites, demo, consent, notice, usernames, stored) = with_db(&state, |db| {
        Ok((
            flag(db, SettingKey::UsernameHostSites),
            flag(db, SettingKey::DemoMode),
            consent_current(db),
            notice_accepted(db),
            db.usernames().map_err(storage_err)?,
            db.emails().map_err(storage_err)?,
        ))
    })?;
    if demo {
        // Demo mode shows the fake example's profiles; nothing is checked.
        return Ok(());
    }
    if !consent {
        return Err(IpcError::ConsentRequired);
    }
    if state.offline.is_offline() {
        return Err(IpcError::Offline);
    }
    if !notice {
        return Err(IpcError::NoticeRequired);
    }
    if usernames.is_empty() {
        return Err(IpcError::NoUsernames);
    }
    let keyer = state.keyer()?;
    // By default, no site that puts the username in its host name: the default client cannot
    // even reach one. The whole list only if the user turned that on in Settings.
    let (client, sites) = if host_sites {
        (state.profile_client_all.clone(), state.sites_all.clone())
    } else {
        (state.profile_client.clone(), state.sites.clone())
    };
    let client = client.ok_or(IpcError::Internal)?;
    let sites = sites.ok_or(IpcError::Internal)?;
    let guard = ScanGuard::acquire(&state.scanning)?;

    let users: Vec<UsernameInput> = usernames
        .iter()
        .map(|u| UsernameInput {
            username: u.clone(),
            user_ref: keyer.subject_ref(RefKind::Username, u),
        })
        .collect();
    let keys = email_keys(&keyer, &parse_emails(&stored));
    let control = Arc::new(CheckControl::new());
    *state.username_job.control() = Some(control.clone());
    *state.username_job.error() = None;
    state.username_job.once.store(false, Ordering::SeqCst);
    let storage = state.storage.clone();
    let job = state.username_job.clone();
    tracing::info!(
        usernames = users.len(),
        sites = sites.sites.len(),
        "username check started"
    );

    tauri::async_runtime::spawn(async move {
        let scan = run_check(&client, &sites, &users, &control, now_unix_u64()).await;
        // Keep the latest breach check if the profile's emails are unchanged.
        let previous = {
            let db_guard = lock(&storage);
            db_guard.db.as_ref().map(latest)
        };
        let outcome = match previous {
            Some(Ok(previous)) => {
                let breach = previous.and_then(|p| p.breach_check_for(&keys));
                let result = ScanResult::build(
                    scan.checked_at,
                    today(),
                    breach,
                    Some(scan),
                    &ScoringWeights::DEFAULT,
                );
                save_result(&storage, &result)
            }
            Some(Err(err)) => Err(err),
            None => Err(IpcError::Storage),
        };
        if let Err(err) = outcome {
            *job.error() = Some(err);
        }
        // Free the scan slot first, so "not running" always means a new check can start.
        drop(guard);
        *job.control() = None;
    });
    Ok(())
}

/// "Check this username": one username typed on the page, checked once against the same list
/// with the same polite client (every request in the Network ledger). No email and no profile
/// needed. The result stays in memory only: never saved, never in history, never scored, and
/// the username itself is not kept once the check ends (results hold it masked, plus the
/// public profile addresses of found and error sites). Same guards as "Check my usernames":
/// consent, the one-time notice, offline mode, one check at a time.
#[tauri::command]
pub(crate) fn check_username_once(
    state: State<'_, AppState>,
    payload: UsernamePayload,
) -> CmdResult<()> {
    let username = normalize_username(&payload.username).ok_or(IpcError::InvalidUsername)?;
    drop(payload);
    let (host_sites, demo, consent, notice) = with_db(&state, |db| {
        Ok((
            flag(db, SettingKey::UsernameHostSites),
            flag(db, SettingKey::DemoMode),
            consent_current(db),
            notice_accepted(db),
        ))
    })?;
    if demo {
        // Demo mode: the fake example's sites, nothing is checked.
        *state.username_job.once_result() = demo_result().profiles;
        state.username_job.once.store(true, Ordering::SeqCst);
        return Ok(());
    }
    if !consent {
        return Err(IpcError::ConsentRequired);
    }
    if state.offline.is_offline() {
        return Err(IpcError::Offline);
    }
    if !notice {
        return Err(IpcError::NoticeRequired);
    }
    let (client, sites) = if host_sites {
        (state.profile_client_all.clone(), state.sites_all.clone())
    } else {
        (state.profile_client.clone(), state.sites.clone())
    };
    let client = client.ok_or(IpcError::Internal)?;
    let sites = sites.ok_or(IpcError::Internal)?;
    let guard = ScanGuard::acquire(&state.scanning)?;

    let users = vec![UsernameInput {
        username,
        user_ref: "once".to_owned(),
    }];
    let control = Arc::new(CheckControl::new());
    *state.username_job.control() = Some(control.clone());
    *state.username_job.error() = None;
    *state.username_job.once_result() = None;
    state.username_job.once.store(true, Ordering::SeqCst);
    let job = state.username_job.clone();
    tracing::info!(sites = sites.sites.len(), "one-off username check started");

    tauri::async_runtime::spawn(async move {
        let scan = run_check(&client, &sites, &users, &control, now_unix_u64()).await;
        drop(users);
        *job.once_result() = Some(scan);
        drop(guard);
        *job.control() = None;
    });
    Ok(())
}

/// The result of the last one-off check (memory only), or `None`.
#[tauri::command]
pub(crate) fn username_once_result(
    state: State<'_, AppState>,
) -> Option<vestige_core::profile::ProfileScan> {
    state.username_job.once_result().clone()
}

pub(crate) fn now_unix_u64() -> u64 {
    unix_seconds(SystemTime::now())
}

/// Progress of the running username check (counts only).
#[tauri::command]
pub(crate) fn username_check_status(state: State<'_, AppState>) -> UsernameCheckStatus {
    let host_sites =
        with_db(&state, |db| Ok(flag(db, SettingKey::UsernameHostSites))).unwrap_or(false);
    let list = if host_sites {
        &state.sites_all
    } else {
        &state.sites
    };
    let (sites, dataset, excluded) = list.as_ref().map_or(
        (0, String::new(), vestige_ipc::ListExclusions::default()),
        |s| {
            (
                u32::try_from(s.sites.len()).unwrap_or(u32::MAX),
                s.dataset.clone(),
                vestige_ipc::ListExclusions {
                    broken: s.skipped.broken,
                    post: s.skipped.post,
                    headers: s.skipped.headers,
                    http: s.skipped.http,
                    challenge: s.skipped.challenge,
                },
            )
        },
    );
    let control = state.username_job.control().clone();
    let progress = control.as_ref().map(|c| c.progress()).unwrap_or_default();
    UsernameCheckStatus {
        running: control.is_some(),
        planned: progress.planned,
        done: progress.done,
        found: progress.found,
        uncertain: progress.uncertain,
        sites,
        dataset,
        error: *state.username_job.error(),
        once: state.username_job.once.load(Ordering::SeqCst),
        excluded,
    }
}

/// Cancel: no new site request starts, requests in flight are abandoned. What was checked so far
/// is saved and marked incomplete.
#[tauri::command]
pub(crate) fn cancel_username_check(state: State<'_, AppState>) {
    if let Some(control) = state.username_job.control().as_ref() {
        tracing::info!("username check cancelled");
        control.cancel();
    }
}

/// The user read the one-time notice about WebView2 diagnostic data.
#[tauri::command]
pub(crate) fn dismiss_webview_notice(state: State<'_, AppState>) -> CmdResult<AppStatus> {
    with_db(&state, |db| {
        save(
            db,
            SettingKey::WebviewNotice,
            &WEBVIEW_NOTICE_VERSION.to_string(),
        )
    })?;
    Ok(status(&state))
}

/// Settings: also check the sites that put the username in their host name. Off by default.
#[tauri::command]
pub(crate) fn set_username_host_sites(
    state: State<'_, AppState>,
    payload: SetFlag,
) -> CmdResult<AppStatus> {
    tracing::info!(enabled = payload.enabled, "set_username_host_sites");
    with_db(&state, |db| {
        save(
            db,
            SettingKey::UsernameHostSites,
            &payload.enabled.to_string(),
        )
    })?;
    Ok(status(&state))
}

#[tauri::command]
pub(crate) fn set_offline(state: State<'_, AppState>, payload: SetFlag) -> CmdResult<AppStatus> {
    tracing::info!(enabled = payload.enabled, "set_offline");
    with_db(&state, |db| {
        save(db, SettingKey::OfflineMode, &payload.enabled.to_string())
    })?;
    state.offline.set(payload.enabled);
    Ok(status(&state))
}

#[tauri::command]
pub(crate) fn set_demo(state: State<'_, AppState>, payload: SetFlag) -> CmdResult<AppStatus> {
    tracing::info!(enabled = payload.enabled, "set_demo");
    with_db(&state, |db| {
        save(db, SettingKey::DemoMode, &payload.enabled.to_string())
    })?;
    Ok(status(&state))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_never_overlap() {
        let flag = Arc::new(AtomicBool::new(false));
        let first = ScanGuard::acquire(&flag).unwrap();
        assert_eq!(
            ScanGuard::acquire(&flag).err(),
            Some(IpcError::ScanInProgress)
        );
        drop(first);
        assert!(
            ScanGuard::acquire(&flag).is_ok(),
            "released when the scan ends"
        );
    }

    #[test]
    fn removed_usernames_stop_showing_and_scoring() {
        let demo = demo_result();
        let same = without_removed_usernames(demo.clone(), &["demo-user".to_owned()]);
        assert_eq!(same, demo, "nothing removed: unchanged");

        let removed = without_removed_usernames(demo.clone(), &["someone-else".to_owned()]);
        assert_eq!(removed.profiles, None);
        assert!(
            removed.report.total < demo.report.total,
            "their points are gone"
        );
        assert_eq!(removed.breaches, demo.breaches, "the breach part stays");
        assert_eq!(removed.as_of, demo.as_of);
    }
}

/// The user dismissed the Dashboard's "Start here" checklist. Display only.
#[tauri::command]
pub(crate) fn dismiss_start_here(state: State<'_, AppState>) -> CmdResult<AppStatus> {
    with_db(&state, |db| {
        save(db, SettingKey::StartHereDismissed, "true")
    })?;
    Ok(status(&state))
}
