//! Tauri commands: thin wrappers over the Vestige crates. Errors are codes ([`IpcError`]) that
//! the UI translates; nothing personal ever appears in an error or a log line (emails are
//! logged masked, passwords never).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use secrecy::SecretString;
use tauri::State;
use vestige_core::plan::{StepKind, build_plan};
use vestige_core::scan::{ScanResult, demo_result};
use vestige_ipc::{
    AcceptConsent, ActionPlanView, AppStatus, CONSENT_VERSION, DisplayMode, EmailPayload, EmailRef,
    IpcError, Profile, ResetStorage, ScanRequest, SetDisplayMode, SetFlag, SetLocale, SetTheme,
    StepResolved, Theme, UsernameCheckStatus, UsernamePayload, WEBVIEW_NOTICE_VERSION,
    normalize_username,
};
use vestige_providers::cache::RefKind;
use vestige_providers::profiles::{CheckControl, UsernameInput, check_usernames as run_check};
use vestige_providers::scan::unix_seconds;
use vestige_storage::{Database, SettingKey};

use crate::clock::now_unix;
use crate::results;
use crate::state::AppState;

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

use vestige_session::profile::{
    consent_current, email_keys, notice_accepted, parse_emails, profile, read, user_refs,
};
pub(crate) use vestige_session::profile::{flag, save, storage_err};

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
            bigger_text: false,
            computer_read_on_open: false,
            traffic_keep_days: 0,
            traffic_remember: false,
            traffic_capture: false,
            keychain: vestige_ipc::Keychain::current(),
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
        bigger_text: flag(db, SettingKey::BiggerText),
        computer_read_on_open: flag(db, SettingKey::ComputerReadOnOpen),
        traffic_keep_days: vestige_session::traffic::keep_days(db),
        traffic_remember: vestige_session::traffic::remembers(db),
        traffic_capture: flag(db, SettingKey::TrafficCapture),
        keychain: vestige_ipc::Keychain::current(),
    }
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
    with_db(&state, vestige_session::profile::accept_consent)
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

/// Simple or Advanced view, from the top-bar switch or Settings.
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
    with_db(&state, |db| {
        vestige_session::profile::add_email(db, &payload.email)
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
    // A running check read the profile at its start and would save the address back.
    let _busy = ScanGuard::acquire(&state.scanning)?;
    // The window names the address by its id: it never holds the address itself.
    vestige_session::checks::remove_email(
        &state.storage,
        state.keyer().ok(),
        &state.offline,
        payload.id,
    )
    .await
}

#[tauri::command]
pub(crate) fn add_username(
    state: State<'_, AppState>,
    payload: UsernamePayload,
) -> CmdResult<Profile> {
    with_db(&state, |db| {
        vestige_session::profile::add_username(db, &payload.username)
    })
}

#[tauri::command]
pub(crate) fn remove_username(
    state: State<'_, AppState>,
    payload: UsernamePayload,
) -> CmdResult<Profile> {
    // A running check read the profile at its start and would save the name's results back.
    let _busy = ScanGuard::acquire(&state.scanning)?;
    let keyer = state.keyer().ok();
    with_db(&state, |db| {
        let updated = vestige_session::profile::remove_username(db, &payload.username)?;
        // Its sites (their addresses hold the name in full) leave the saved result now, like an
        // email's leaks do, instead of being filtered out at each read.
        if let (Some(keyer), Some(latest)) = (keyer, results::load_latest(db)?) {
            let refs = user_refs(&keyer, &db.usernames().map_err(storage_err)?);
            let before = latest.profiles.clone();
            let trimmed = vestige_session::checks::without_removed_usernames(latest, &refs);
            if trimmed.profiles != before {
                results::replace(db, &trimmed)?;
            }
        }
        Ok(updated)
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
    // Taken before the profile is read, so Delete all or a removal cannot slip in between.
    let _running = ScanGuard::acquire(&state.scanning)?;
    let (demo, consent, stored) = with_db(&state, |db| {
        Ok((
            flag(db, SettingKey::DemoMode),
            consent_current(db),
            db.emails().map_err(storage_err)?,
        ))
    })?;
    if demo {
        tracing::info!("demo scan (fake data)");
        return Ok(demo_result());
    }
    if !consent {
        return Err(IpcError::ConsentRequired);
    }
    if parse_emails(&stored).is_empty() {
        return Err(IpcError::NoEmails);
    }
    let keyer = state.keyer()?;
    let keyer_for_names = keyer.clone();
    let client = state.client.clone().ok_or(IpcError::Internal)?;

    // The password becomes a secret immediately; the payload wipes any copy it still holds.
    let password = payload.password.take().map(SecretString::from);
    drop(payload);

    let xposedornot: Arc<dyn vestige_providers::traits::EmailBreachProvider> =
        Arc::new(state.xposedornot(client.clone()));
    let pwned = state.pwned_passwords(client);
    let result = vestige_session::checks::exposure_check(
        &state.storage,
        vestige_session::checks::BreachCheckInput {
            providers: vec![xposedornot],
            passwords: &pwned,
            keyer,
            offline: state.offline.clone(),
            password: password.as_ref(),
        },
    )
    .await;
    drop(password);
    // The window gets the profile's usernames in full, as from `latest_scan`.
    let result = result?;
    let usernames = with_db(&state, |db| db.usernames().map_err(storage_err))?;
    let refs = user_refs(&keyer_for_names, &usernames);
    let names: Vec<(String, String)> = refs.into_iter().zip(usernames).collect();
    Ok(vestige_session::checks::with_full_usernames(result, &names))
}

/// The latest scan (or the demo example in demo mode), for the window: the profile's own
/// usernames in full. Results of usernames removed since the check are left out (and no longer
/// score), without waiting for the next check.
#[tauri::command]
pub(crate) fn latest_scan(state: State<'_, AppState>) -> CmdResult<Option<ScanResult>> {
    latest_result(&state, true)
}

/// The latest scan with usernames masked (`full_usernames: false`): what exports use.
pub(crate) fn latest_result(
    state: &AppState,
    full_usernames: bool,
) -> CmdResult<Option<ScanResult>> {
    use vestige_session::checks::{with_full_usernames, without_removed_usernames};
    let (result, usernames) = with_db(state, |db| {
        if flag(db, SettingKey::DemoMode) {
            return Ok((Some(demo_result()), None));
        }
        Ok((latest(db)?, Some(db.usernames().map_err(storage_err)?)))
    })?;
    let result = match (result, usernames) {
        (Some(result), Some(usernames)) => match state.keyer() {
            Ok(keyer) => {
                let refs = user_refs(&keyer, &usernames);
                let names: Vec<(String, String)> = refs.iter().cloned().zip(usernames).collect();
                let result = without_removed_usernames(result, &refs);
                if full_usernames {
                    with_full_usernames(result, &names)
                } else {
                    result
                }
            }
            Err(_) => result,
        },
        (Some(demo), None) if full_usernames => {
            with_full_usernames(demo, &[("demo-user".into(), "sample_user".into())])
        }
        (Some(demo), None) => demo,
        (None, _) => return Ok(None),
    };
    Ok(Some(result))
}

/// The action plan for the latest scan (or the demo example), with the cards its steps use and
/// the steps marked resolved. Built locally: opening the plan or a card makes no network call.
#[tauri::command]
pub(crate) fn get_action_plan(state: State<'_, AppState>) -> CmdResult<ActionPlanView> {
    let (demo, scan, resolved, added) = {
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
            // The step added from the Password maker (a count only; never in demo mode).
            let added = if demo {
                None
            } else {
                read(db, SettingKey::PlanPasswordStep).and_then(|v| v.parse::<u64>().ok())
            };
            let phone = if demo {
                Vec::new()
            } else {
                crate::commands_phone::added_steps(read(db, SettingKey::PlanPhoneSteps))
            };
            Ok((demo, scan, resolved, (added, phone)))
        })?
    };
    let (added, phone_steps) = added;
    let phone_steps: Vec<vestige_core::plan::PlanStep> = phone_steps
        .into_iter()
        .map(|step| vestige_core::plan::PlanStep {
            key: step.key(),
            kind: StepKind::Phone { step },
        })
        .collect();
    let added_step = added.map(|times_seen| vestige_core::plan::PlanStep {
        key: ADDED_PASSWORD_STEP.into(),
        kind: StepKind::LeakedPassword { times_seen },
    });
    let Some(scan) = scan else {
        return Ok(ActionPlanView {
            demo,
            steps: added_step.into_iter().chain(phone_steps).collect(),
            resolved,
            ..ActionPlanView::default()
        });
    };
    let mut plan = build_plan(&scan, &state.cards);
    // A password found by a full check already leads the plan; otherwise the added one does.
    if let Some(step) = added_step
        && !plan
            .steps
            .iter()
            .any(|s| matches!(s.kind, StepKind::LeakedPassword { .. }))
    {
        plan.steps.insert(0, step);
    }
    plan.steps.extend(phone_steps);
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

/// Key of the step added from the Password maker ("Add to my plan").
pub(crate) const ADDED_PASSWORD_STEP: &str = "password:added";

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
    with_db(&state, vestige_session::profile::accept_notice)?;
    Ok(status(&state))
}

/// "Check my usernames": starts the check in the background and returns at once. The UI polls
/// [`username_check_status`] for progress and loads the result with [`latest_scan`] at the end.
/// Refused in offline mode, before the notice is confirmed, and while another check runs.
#[tauri::command]
pub(crate) fn check_usernames(state: State<'_, AppState>) -> CmdResult<()> {
    // Taken before the profile is read, so Delete all or a removal cannot slip in between.
    let guard = ScanGuard::acquire(&state.scanning)?;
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
        let outcome = vestige_session::checks::save_username_check(&storage, &keys, scan);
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
    // Real and made-up readings never mix: watching stops.
    crate::commands_traffic::stop(&state.traffic);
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
}

/// Settings: bigger text. Display only: saved like the theme, no network request.
#[tauri::command]
pub(crate) fn set_bigger_text(
    state: State<'_, AppState>,
    payload: SetFlag,
) -> CmdResult<AppStatus> {
    tracing::debug!(enabled = payload.enabled, "set_bigger_text");
    with_db(&state, |db| {
        save(db, SettingKey::BiggerText, &payload.enabled.to_string())
    })?;
    Ok(status(&state))
}

/// My computer: "Remember my choice" (read as soon as the page opens). Saving it reads nothing.
#[tauri::command]
pub(crate) fn set_computer_read_on_open(
    state: State<'_, AppState>,
    payload: SetFlag,
) -> CmdResult<AppStatus> {
    tracing::debug!(enabled = payload.enabled, "set_computer_read_on_open");
    with_db(&state, |db| {
        save(
            db,
            SettingKey::ComputerReadOnOpen,
            &payload.enabled.to_string(),
        )
    })?;
    Ok(status(&state))
}
