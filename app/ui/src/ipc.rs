//! Calls into the Tauri backend.
//!
//! Outside Tauri (the page opened in a normal browser, for UI work and screenshots), an
//! in-memory stand-in answers instead: nothing is saved, nothing leaves the machine, and scans
//! return the fake "Typical" example. A banner says so.

use std::cell::RefCell;

use serde::Serialize;
use serde::de::DeserializeOwned;
use vestige_core::EmailAddress;
use vestige_core::profile::{CheckStop, ProfileScan};
use vestige_core::scan::{BreachCheck, LookupProblem, PasswordOutcome, ScanResult, demo_result};
use vestige_core::scoring::ScoringWeights;
use vestige_ipc::{
    AcceptConsent, ActionPlanView, AppStatus, CONSENT_VERSION, EmailPayload, EmailRef, IpcError,
    Profile, ProfileEmail, ResetStorage, ScanRequest, SetFlag, SetLocale, SetTheme, StepResolved,
    StorageProblem, Theme, UsernameCheckStatus, UsernamePayload, cmd, normalize_username,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    async fn tauri_invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

/// True inside the Tauri window (the global API is injected by Tauri).
pub(crate) fn in_tauri() -> bool {
    web_sys::window()
        .is_some_and(|w| js_sys::Reflect::has(&w, &JsValue::from_str("__TAURI__")).unwrap_or(false))
}

#[derive(Serialize)]
struct Payload<T> {
    payload: T,
}

type IpcResult<T> = Result<T, IpcError>;

async fn call<A: Serialize, R: DeserializeOwned>(
    command: &str,
    payload: Option<A>,
) -> IpcResult<R> {
    let args = match payload {
        Some(payload) => {
            serde_wasm_bindgen::to_value(&Payload { payload }).map_err(|_| IpcError::Internal)?
        }
        None => JsValue::UNDEFINED,
    };
    let value = tauri_invoke(command, args)
        .await
        .map_err(|e| serde_wasm_bindgen::from_value::<IpcError>(e).unwrap_or(IpcError::Internal))?;
    serde_wasm_bindgen::from_value(value).map_err(|_| IpcError::Internal)
}

// ---------------------------------------------------------------------------------------------
// Browser-preview stand-in (never used inside Tauri)
// ---------------------------------------------------------------------------------------------

struct Preview {
    status: AppStatus,
    profile: Profile,
    scan: Option<ScanResult>,
    /// Simulated username check: site checks done so far.
    check: Option<u32>,
    /// The simulated check is a one-off check of a typed username.
    once: bool,
    /// Result of the last simulated one-off check.
    once_result: Option<ProfileScan>,
    /// Resolved plan steps (preview only).
    resolved: std::collections::BTreeSet<String>,
    /// "Clear history" was pressed (preview only).
    history_cleared: bool,
    /// "Clear" was pressed on the Network ledger page (preview only).
    ledger_cleared: bool,
}

thread_local! {
    /// Lost on reload, never persisted.
    static PREVIEW: RefCell<Preview> = RefCell::new(Preview {
        status: AppStatus {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            storage_problem: preview_storage_problem(),
            cipher_version: None,
            consent_accepted: preview_flag("skip-intro"),
            walkthrough_done: preview_flag("skip-intro"),
            theme: if preview_flag("light") { Theme::Light } else { Theme::Dark },
            locale: if preview_flag("fr") {
                Some("fr-CA".to_owned())
            } else if preview_flag("en") {
                Some("en-CA".to_owned())
            } else {
                None
            },
            offline: preview_flag("offline"),
            demo: preview_flag("demo"),
            username_notice_accepted: preview_flag("notice"),
            webview_notice_due: preview_flag("webview-notice"),
            username_host_sites: preview_flag("host-sites"),
            username_host_site_count: PREVIEW_HOST_SITES,
            test_data: preview_flag("test-data"),
            generator: vestige_core::generator::GeneratorOptions::default(),
            // `#advanced` opens in the Advanced view (Simple is the default).
            display: if preview_flag("advanced") {
                vestige_ipc::DisplayMode::Advanced
            } else {
                vestige_ipc::DisplayMode::Simple
            },
            display_chosen: preview_flag("skip-intro"),
            // `#bigger` turns on Bigger text.
            bigger_text: preview_flag("bigger"),
            // `#remember-computer`: My computer looks as soon as its page opens.
            computer_read_on_open: preview_flag("remember-computer"),
            // `#traffic-saved`: both Traffic opt-ins on (30 days).
            traffic_keep_days: if preview_flag("traffic-saved") { 30 } else { 0 },
            traffic_remember: preview_flag("traffic-saved"),
            traffic_capture: false,
            // `#linux` shows the Linux wording (Secret Service) for the keychain texts.
            keychain: if preview_flag("linux") {
                vestige_ipc::Keychain::SecretService
            } else {
                vestige_ipc::Keychain::WindowsCredentialManager
            },
        },
        profile: Profile {
            emails: vec![ProfileEmail {
                id: 1,
                masked: "s•••@e•••.com".to_owned(),
            }],
            usernames: vec!["sample_user".to_owned()],
            phones: Vec::new(),
        },
        scan: preview_scan(),
        check: (preview_value("check").as_deref() == Some("running")).then_some(260),
        once: false,
        once_result: None,
        resolved: std::collections::BTreeSet::new(),
        history_cleared: false,
        ledger_cleared: false,
    });
}

fn preview<R>(f: impl FnOnce(&mut Preview) -> R) -> R {
    PREVIEW.with(|p| f(&mut p.borrow_mut()))
}

/// Browser-preview shortcuts in the URL hash, e.g. `#skip-intro&light&fr&page=settings`.
/// Ignored inside Tauri: the real app always starts from its saved state.
fn preview_tokens() -> Vec<String> {
    if in_tauri() {
        return Vec::new();
    }
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .map(|hash| {
            hash.trim_start_matches('#')
                .split('&')
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn preview_flag(name: &str) -> bool {
    preview_tokens().iter().any(|t| t == name)
}

/// Value of a `key=value` preview shortcut (browser preview only).
pub(crate) fn preview_value(key: &str) -> Option<String> {
    preview_tokens()
        .into_iter()
        .find_map(|t| t.strip_prefix(&format!("{key}=")).map(str::to_owned))
}

/// `#storage=wrong-key` etc. shows the storage error screen in the browser preview.
fn preview_storage_problem() -> Option<StorageProblem> {
    match preview_value("storage").as_deref() {
        Some("key-missing") => Some(StorageProblem::KeyMissing),
        Some("wrong-key") => Some(StorageProblem::WrongKey),
        Some("keychain") => Some(StorageProblem::Keychain),
        Some("too-new") => Some(StorageProblem::TooNew),
        Some("in-use") => Some(StorageProblem::InUse),
        Some("other") => Some(StorageProblem::Other),
        _ => None,
    }
}

/// `#scan=typical|limited|down|offline|none-limited` starts the preview with a (fake) scan in
/// that state, to review every banner.
fn preview_scan() -> Option<ScanResult> {
    let state = preview_value("scan")?;
    let mut result = demo_result();
    let email = &mut result.emails[0];
    match state.as_str() {
        "typical" => return Some(result),
        "limited" => {
            email.from_cache = true;
            email.problem = Some(LookupProblem::RateLimited {
                retry_after_secs: Some(1_800),
            });
        }
        "down" => {
            email.from_cache = true;
            email.problem = Some(LookupProblem::Unavailable);
        }
        "offline" => {
            email.from_cache = true;
            email.problem = Some(LookupProblem::Offline);
            result.password = Some(PasswordOutcome::NotChecked {
                problem: LookupProblem::Offline,
            });
        }
        "none-limited" => {
            email.provider = None;
            email.breach_count = 0;
            email.fetched_at = None;
            email.problem = Some(LookupProblem::RateLimited {
                retry_after_secs: None,
            });
            // No saved result means no breach data: score only what was checked.
            result = ScanResult::build(
                result.scanned_at,
                result.as_of,
                Some(BreachCheck {
                    checked_at: result.scanned_at,
                    emails: result.emails,
                    password: result.password,
                    breaches: Vec::new(),
                }),
                result.profiles,
                &ScoringWeights::DEFAULT,
            );
        }
        _ => return None,
    }
    result.demo = false;
    Some(result)
}

// ---------------------------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------------------------

pub(crate) async fn app_status() -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::APP_STATUS, None::<()>).await
    } else {
        Ok(preview(|p| p.status.clone()))
    }
}

pub(crate) async fn accept_consent(own_data: bool) -> IpcResult<()> {
    if in_tauri() {
        let payload = AcceptConsent {
            own_data,
            version: CONSENT_VERSION,
        };
        call(cmd::ACCEPT_CONSENT, Some(payload)).await
    } else if own_data {
        preview(|p| p.status.consent_accepted = true);
        Ok(())
    } else {
        Err(IpcError::ConsentRequired)
    }
}

pub(crate) async fn finish_walkthrough() -> IpcResult<()> {
    if in_tauri() {
        call(cmd::FINISH_WALKTHROUGH, None::<()>).await
    } else {
        preview(|p| p.status.walkthrough_done = true);
        Ok(())
    }
}

pub(crate) async fn set_theme(theme: Theme) -> IpcResult<()> {
    if in_tauri() {
        call(cmd::SET_THEME, Some(SetTheme { theme })).await
    } else {
        preview(|p| p.status.theme = theme);
        Ok(())
    }
}

pub(crate) async fn set_display_mode(mode: vestige_ipc::DisplayMode) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(
            cmd::SET_DISPLAY_MODE,
            Some(vestige_ipc::SetDisplayMode { mode }),
        )
        .await
    } else {
        Ok(preview(|p| {
            p.status.display = mode;
            p.status.display_chosen = true;
            p.status.clone()
        }))
    }
}

pub(crate) async fn set_locale(locale: &str) -> IpcResult<()> {
    if in_tauri() {
        let payload = SetLocale {
            locale: locale.to_owned(),
        };
        call(cmd::SET_LOCALE, Some(payload)).await
    } else {
        preview(|p| p.status.locale = Some(locale.to_owned()));
        Ok(())
    }
}

/// "Start fresh": deletes unreadable data and its key (only with the user's confirmation).
pub(crate) async fn reset_storage(confirmed: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::RESET_STORAGE, Some(ResetStorage { confirmed })).await
    } else if confirmed {
        Ok(preview(|p| {
            p.status.storage_problem = None;
            p.status.consent_accepted = false;
            p.status.walkthrough_done = false;
            p.status.clone()
        }))
    } else {
        Err(IpcError::Internal)
    }
}

pub(crate) async fn get_profile() -> IpcResult<Profile> {
    if in_tauri() {
        call(cmd::GET_PROFILE, None::<()>).await
    } else {
        Ok(preview(|p| p.profile.clone()))
    }
}

pub(crate) async fn add_email(email: String) -> IpcResult<Profile> {
    if in_tauri() {
        call(cmd::ADD_EMAIL, Some(EmailPayload { email })).await
    } else {
        let parsed = EmailAddress::parse(&email).map_err(|_| IpcError::InvalidEmail)?;
        preview(|p| {
            let id = p.profile.emails.iter().map(|e| e.id).max().unwrap_or(0) + 1;
            p.profile.emails.push(ProfileEmail {
                id,
                masked: parsed.masked(),
            });
            Ok(p.profile.clone())
        })
    }
}

/// Removes an address, named by its id: the window never holds the address itself.
pub(crate) async fn remove_email(id: i64) -> IpcResult<Profile> {
    if in_tauri() {
        call(cmd::REMOVE_EMAIL, Some(EmailRef { id })).await
    } else {
        Ok(preview(|p| {
            p.profile.emails.retain(|e| e.id != id);
            p.profile.clone()
        }))
    }
}

pub(crate) async fn add_username(username: String) -> IpcResult<Profile> {
    if in_tauri() {
        call(cmd::ADD_USERNAME, Some(UsernamePayload { username })).await
    } else {
        let name = normalize_username(&username).ok_or(IpcError::InvalidUsername)?;
        preview(|p| {
            if p.profile.usernames.contains(&name) {
                return Err(IpcError::AlreadyAdded);
            }
            p.profile.usernames.push(name);
            Ok(p.profile.clone())
        })
    }
}

pub(crate) async fn remove_username(username: String) -> IpcResult<Profile> {
    if in_tauri() {
        call(cmd::REMOVE_USERNAME, Some(UsernamePayload { username })).await
    } else {
        Ok(preview(|p| {
            p.profile.usernames.retain(|u| *u != username);
            p.profile.clone()
        }))
    }
}

/// "Check my exposure". The password, if any, goes straight to the backend (in-process IPC, never over
/// the network) and is never stored.
pub(crate) async fn run_scan(password: Option<String>) -> IpcResult<ScanResult> {
    if in_tauri() {
        call(cmd::RUN_SCAN, Some(ScanRequest { password })).await
    } else {
        drop(ScanRequest { password });
        let result = demo_result();
        preview(|p| p.scan = Some(result.clone()));
        Ok(result)
    }
}

pub(crate) async fn latest_scan() -> IpcResult<Option<ScanResult>> {
    if in_tauri() {
        call(cmd::LATEST_SCAN, None::<()>).await
    } else {
        Ok(preview(|p| {
            if p.status.demo {
                Some(demo_result())
            } else {
                p.scan.clone()
            }
        }))
    }
}

pub(crate) async fn set_offline(enabled: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::SET_OFFLINE, Some(SetFlag { enabled })).await
    } else {
        Ok(preview(|p| {
            p.status.offline = enabled;
            p.status.clone()
        }))
    }
}

/// Settings: also check sites that put the username in their host name.
pub(crate) async fn set_username_host_sites(enabled: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::SET_USERNAME_HOST_SITES, Some(SetFlag { enabled })).await
    } else {
        Ok(preview(|p| {
            p.status.username_host_sites = enabled;
            p.status.clone()
        }))
    }
}

pub(crate) async fn set_demo(enabled: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::SET_DEMO, Some(SetFlag { enabled })).await
    } else {
        Ok(preview(|p| {
            p.status.demo = enabled;
            p.status.clone()
        }))
    }
}

// ---------------------------------------------------------------------------------------------
// Username check
// ---------------------------------------------------------------------------------------------

/// Sites in the preview's fake list (the real count comes from the backend).
/// Sites checked by default, and the ones with the username in the host name (off by default).
const PREVIEW_SITES: u32 = 632;
const PREVIEW_HOST_SITES: u32 = 21;

/// The user read the one-time notice about WebView2 diagnostic data.
pub(crate) async fn dismiss_webview_notice() -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::DISMISS_WEBVIEW_NOTICE, None::<()>).await
    } else {
        Ok(preview(|p| {
            p.status.webview_notice_due = false;
            p.status.clone()
        }))
    }
}

pub(crate) async fn accept_username_notice() -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::ACCEPT_USERNAME_NOTICE, None::<()>).await
    } else {
        Ok(preview(|p| {
            p.status.username_notice_accepted = true;
            p.status.clone()
        }))
    }
}

/// Starts the check in the background; poll [`username_check_status`].
pub(crate) async fn check_usernames() -> IpcResult<()> {
    if in_tauri() {
        call(cmd::CHECK_USERNAMES, None::<()>).await
    } else {
        preview(|p| {
            if p.status.demo {
                return Ok(());
            }
            if p.status.offline {
                return Err(IpcError::Offline);
            }
            if !p.status.username_notice_accepted {
                return Err(IpcError::NoticeRequired);
            }
            if p.profile.usernames.is_empty() {
                return Err(IpcError::NoUsernames);
            }
            if p.check.is_some() {
                return Err(IpcError::ScanInProgress);
            }
            p.check = Some(0);
            p.once = false;
            Ok(())
        })
    }
}

/// Checks one typed username once (memory only); poll [`username_check_status`], then load
/// [`username_once_result`].
pub(crate) async fn check_username_once(username: String) -> IpcResult<()> {
    if in_tauri() {
        call(cmd::CHECK_USERNAME_ONCE, Some(UsernamePayload { username })).await
    } else {
        preview(|p| {
            if vestige_ipc::normalize_username(&username).is_none() {
                return Err(IpcError::InvalidUsername);
            }
            if p.status.demo {
                p.once = true;
                p.once_result = demo_result().profiles;
                return Ok(());
            }
            if p.status.offline {
                return Err(IpcError::Offline);
            }
            if !p.status.username_notice_accepted {
                return Err(IpcError::NoticeRequired);
            }
            if p.check.is_some() {
                return Err(IpcError::ScanInProgress);
            }
            p.check = Some(0);
            p.once = true;
            p.once_result = None;
            Ok(())
        })
    }
}

pub(crate) async fn username_once_result() -> IpcResult<Option<ProfileScan>> {
    if in_tauri() {
        call(cmd::USERNAME_ONCE_RESULT, None::<()>).await
    } else {
        Ok(preview(|p| p.once_result.clone()))
    }
}

pub(crate) async fn username_check_status() -> IpcResult<UsernameCheckStatus> {
    if in_tauri() {
        call(cmd::USERNAME_CHECK_STATUS, None::<()>).await
    } else {
        Ok(preview(|p| {
            let planned = PREVIEW_SITES;
            let mut status = UsernameCheckStatus {
                sites: PREVIEW_SITES,
                dataset: "WhatsMyName 2026-11-09".into(),
                // Made-up counts for the preview (the app reports the real list's).
                excluded: vestige_ipc::ListExclusions {
                    broken: 30,
                    post: 2,
                    headers: 3,
                    http: 1,
                    challenge: 2,
                },
                ..UsernameCheckStatus::default()
            };
            let Some(done) = p.check else {
                return status;
            };
            // Each poll advances the fake check; it ends after a few seconds.
            let done = (done + 41).min(planned);
            status.once = p.once;
            if done >= planned {
                p.check = None;
                if p.once {
                    p.once_result = demo_result().profiles;
                } else {
                    p.scan = Some(preview_with_profiles(p.scan.as_ref(), None, planned));
                }
                return status;
            }
            p.check = Some(done);
            status.running = true;
            status.planned = planned;
            status.done = done;
            status.found = done * 3 / planned;
            status.uncertain = done * 2 / planned;
            status
        }))
    }
}

pub(crate) async fn cancel_username_check() -> IpcResult<()> {
    if in_tauri() {
        call(cmd::CANCEL_USERNAME_CHECK, None::<()>).await
    } else {
        preview(|p| {
            if let Some(done) = p.check.take() {
                if p.once {
                    p.once_result = demo_result().profiles.map(|mut s| {
                        s.stopped = Some(CheckStop::Cancelled);
                        s
                    });
                    return;
                }
                p.scan = Some(preview_with_profiles(
                    p.scan.as_ref(),
                    Some(CheckStop::Cancelled),
                    done,
                ));
            }
        });
        Ok(())
    }
}

/// Preview only: the fake example's profiles combined with the current (fake) breach part.
fn preview_with_profiles(
    current: Option<&ScanResult>,
    stopped: Option<CheckStop>,
    checked: u32,
) -> ScanResult {
    let mut profiles: ProfileScan = demo_result().profiles.unwrap_or_else(|| ProfileScan {
        checked_at: 0,
        dataset: String::new(),
        sites: 0,
        planned: 0,
        checked: 0,
        stopped: None,
        usernames: vec![],
        hits: vec![],
        results: vec![],
    });
    profiles.stopped = stopped;
    profiles.checked = checked.min(profiles.planned);
    let breach = current.and_then(|s| {
        s.breach_checked_at().map(|checked_at| BreachCheck {
            checked_at,
            emails: s.emails.clone(),
            password: s.password,
            breaches: s.breaches.clone(),
        })
    });
    let base = demo_result();
    ScanResult::build(
        base.scanned_at,
        base.as_of,
        breach,
        Some(profiles),
        &ScoringWeights::DEFAULT,
    )
}

// ---------------------------------------------------------------------------------------------
// Action plan
// ---------------------------------------------------------------------------------------------

pub(crate) async fn get_action_plan() -> IpcResult<ActionPlanView> {
    if in_tauri() {
        call(cmd::GET_ACTION_PLAN, None::<()>).await
    } else {
        Ok(preview(|p| {
            let scan = if p.status.demo {
                Some(demo_result())
            } else {
                p.scan.clone()
            };
            let Some(scan) = scan else {
                return ActionPlanView::default();
            };
            let cards = vec![preview_card()];
            let plan = vestige_core::plan::build_plan(&scan, &cards);
            ActionPlanView {
                steps: plan.steps,
                cards,
                resolved: p.resolved.iter().cloned().collect(),
                demo: scan.demo,
                has_scan: true,
            }
        }))
    }
}

pub(crate) async fn set_step_resolved(key: String, resolved: bool) -> IpcResult<()> {
    if in_tauri() {
        call(cmd::SET_STEP_RESOLVED, Some(StepResolved { key, resolved })).await
    } else {
        preview(|p| {
            if resolved {
                p.resolved.insert(key);
            } else {
                p.resolved.remove(&key);
            }
        });
        Ok(())
    }
}

/// Cards covering username-check sites (Profiles details panel).
pub(crate) async fn profile_cards() -> IpcResult<Vec<vestige_core::remediation::Card>> {
    if in_tauri() {
        call(cmd::PROFILE_CARDS, None::<()>).await
    } else {
        let mut card = preview_card();
        card.id = "examplesocial".into();
        card.name = "ExampleSocial".into();
        card.wmn_sites = vec!["ExampleSocial".into()];
        Ok(vec![card])
    }
}
/// Preview only: a fake card for the fake "ExampleShop" breach, to review the card layout
/// (one step verified in English only, to show the "Not verified" badge). Never in the app.
fn preview_card() -> vestige_core::remediation::Card {
    use vestige_core::remediation::{
        ActionKind, Card, CardAction, CardSource, Localized, LocalizedPath, Verified,
    };
    let text = |en: &str, fr: &str| Localized {
        en: en.into(),
        fr: fr.into(),
    };
    Card {
        id: "exampleshop".into(),
        name: "ExampleShop".into(),
        domains: vec!["exampleshop.test".into()],
        wmn_sites: vec![],
        last_verified: "2026-11-15".into(),
        sources: vec![CardSource {
            id: "help-en".into(),
            url: "https://help.exampleshop.test/account/password".into(),
            lang: "en".into(),
            title: "Change your password".into(),
            checked: "2026-11-15".into(),
        }],
        actions: vec![
            CardAction {
                id: "password".into(),
                kind: ActionKind::Password,
                title: text("Change your password", "Changer votre mot de passe"),
                body: text(
                    "Choose a new password you do not use anywhere else.",
                    "Choisissez un nouveau mot de passe que vous n’utilisez nulle part ailleurs.",
                ),
                path: Some(LocalizedPath {
                    en: vec!["Account".into(), "Security".into(), "Password".into()],
                    fr: vec!["Compte".into(), "Sécurité".into(), "Mot de passe".into()],
                }),
                verified: Verified {
                    en: true,
                    fr: false,
                },
                sources: vec!["help-en".into()],
            },
            CardAction {
                id: "delete".into(),
                kind: ActionKind::Delete,
                title: text("Delete your account", "Supprimer votre compte"),
                body: text(
                    "If you no longer shop there, close the account.",
                    "Si vous n’y magasinez plus, fermez le compte.",
                ),
                path: None,
                verified: Verified {
                    en: true,
                    fr: false,
                },
                sources: vec!["help-en".into()],
            },
        ],
    }
}

// ----- Step 6: history, PDF export, delete all -----

fn preview_history(demo: bool) -> vestige_ipc::HistoryView {
    let entries = vestige_core::history::demo_history()
        .into_iter()
        .enumerate()
        .map(|(i, entry)| vestige_ipc::HistoryItem {
            id: i64::try_from(i).unwrap_or(0),
            entry,
        })
        .collect();
    vestige_ipc::HistoryView {
        entries,
        demo,
        retention_months: 24,
    }
}

/// Past results, oldest first.
pub(crate) async fn get_history() -> IpcResult<vestige_ipc::HistoryView> {
    if in_tauri() {
        call(cmd::GET_HISTORY, None::<()>).await
    } else {
        Ok(preview(|p| {
            if p.status.demo || p.scan.as_ref().is_some_and(|s| s.demo) {
                preview_history(true)
            } else if p.scan.is_some() && !p.history_cleared {
                preview_history(false)
            } else {
                vestige_ipc::HistoryView {
                    retention_months: 24,
                    ..Default::default()
                }
            }
        }))
    }
}

pub(crate) async fn delete_history_entry(id: i64) -> IpcResult<vestige_ipc::HistoryView> {
    if in_tauri() {
        call(
            cmd::DELETE_HISTORY_ENTRY,
            Some(vestige_ipc::HistoryDelete { id }),
        )
        .await
    } else {
        // The preview keeps no real history: deleting one entry is not simulated.
        get_history().await
    }
}

pub(crate) async fn clear_history() -> IpcResult<vestige_ipc::HistoryView> {
    if in_tauri() {
        call(cmd::CLEAR_HISTORY, None::<()>).await
    } else {
        preview(|p| p.history_cleared = !p.status.demo);
        get_history().await
    }
}

/// Writes the PDF report to the Downloads folder; returns where.
pub(crate) async fn export_pdf(
    locale: &str,
    full_details: bool,
) -> IpcResult<vestige_ipc::ExportedPdf> {
    if in_tauri() {
        call(
            cmd::EXPORT_PDF,
            Some(vestige_ipc::ExportPdf {
                locale: locale.to_owned(),
                full_details,
            }),
        )
        .await
    } else if preview(|p| p.scan.is_some() || p.status.demo) {
        // Nothing is written in the preview: a made-up name shows the layout.
        Ok(vestige_ipc::ExportedPdf {
            file_name: "Vestige-report-2026-11-15.pdf".to_owned(),
        })
    } else {
        Err(IpcError::NoResults)
    }
}

/// Writes the JSON export to the Downloads folder; returns the file's name.
pub(crate) async fn export_json(full_details: bool) -> IpcResult<vestige_ipc::ExportedPdf> {
    if in_tauri() {
        call(
            cmd::EXPORT_JSON,
            Some(vestige_ipc::ExportJson { full_details }),
        )
        .await
    } else if preview(|p| p.scan.is_some() || p.status.demo) {
        // Nothing is written in the preview: a made-up name shows the layout.
        Ok(vestige_ipc::ExportedPdf {
            file_name: "Vestige-export-2026-11-18.json".to_owned(),
        })
    } else {
        Err(IpcError::NoResults)
    }
}

/// "Delete all my data". Returns the status of the fresh, empty app.
pub(crate) async fn delete_all_data(confirmed: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(
            cmd::DELETE_ALL_DATA,
            Some(vestige_ipc::DeleteAll { confirmed }),
        )
        .await
    } else if confirmed {
        Ok(preview(|p| {
            p.profile = Profile::default();
            p.scan = None;
            p.resolved.clear();
            p.status.consent_accepted = false;
            p.status.walkthrough_done = false;
            p.status.offline = false;
            p.status.demo = false;
            p.status.username_notice_accepted = false;
            p.status.theme = Theme::Dark;
            p.status.locale = None;
            p.status.clone()
        }))
    } else {
        Err(IpcError::Internal)
    }
}

// ---------------------------------------------------------------------------------------------
// Network ledger
// ---------------------------------------------------------------------------------------------

/// The requests Vestige sent this session and the hosts it can contact.
pub(crate) async fn get_ledger() -> IpcResult<vestige_ipc::LedgerView> {
    if in_tauri() {
        call(cmd::GET_LEDGER, None::<()>).await
    } else {
        Ok(preview_ledger(preview(|p| p.ledger_cleared)))
    }
}

pub(crate) async fn clear_ledger() -> IpcResult<vestige_ipc::LedgerView> {
    if in_tauri() {
        call(cmd::CLEAR_LEDGER, None::<()>).await
    } else {
        preview(|p| p.ledger_cleared = true);
        Ok(preview_ledger(true))
    }
}

/// A made-up ledger for the browser preview (fake hosts under `example.com`, except the two
/// real lookup services, which are not contacted).
fn preview_ledger(cleared: bool) -> vestige_ipc::LedgerView {
    use vestige_core::ledger::{LedgerEntry, Purpose};
    let host_sites_on = preview(|p| p.status.username_host_sites);
    let entry = |at: u64, host: &str, purpose, sent, received, status| LedgerEntry {
        at,
        host: host.to_owned(),
        purpose,
        bytes_sent: sent,
        bytes_received: received,
        status,
    };
    let start = 1_794_725_000;
    let mut entries = vec![
        entry(
            start,
            "api.xposedornot.com",
            Purpose::BreachLookup,
            148,
            2_310,
            Some(200),
        ),
        entry(
            start + 1,
            "api.pwnedpasswords.com",
            Purpose::PasswordCheck,
            121,
            38_400,
            Some(200),
        ),
    ];
    for i in 0..40_u32 {
        entries.push(entry(
            start + 60 + u64::from(i),
            &format!("site{i}.example.com"),
            Purpose::UsernameCheck,
            130 + i,
            if i % 9 == 0 { 0 } else { 18_000 + 317 * i },
            (i % 9 != 0).then_some(if i % 4 == 0 { 404 } else { 200 }),
        ));
    }
    if host_sites_on {
        entries.push(entry(
            start + 120,
            "*.example.org",
            Purpose::UsernameCheck,
            118,
            9_200,
            Some(200),
        ));
    }
    if cleared || preview_flag("ledger-empty") {
        entries.clear();
    }
    vestige_ipc::LedgerView {
        entries,
        dropped: 0,
        lookup_hosts: vec![
            vestige_ipc::AllowedHost {
                host: "api.xposedornot.com".into(),
                purpose: Some(Purpose::BreachLookup),
            },
            vestige_ipc::AllowedHost {
                host: "api.pwnedpasswords.com".into(),
                purpose: Some(Purpose::PasswordCheck),
            },
        ],
        username_hosts: (0..40).map(|i| format!("site{i}.example.com")).collect(),
        username_host_patterns: vec!["*.example.org".into(), "*.example.net".into()],
        host_sites_on,
    }
}

/// A new password from the backend (the operating system's secure random generator). Never
/// saved by the backend; only the options are remembered.
pub(crate) async fn generate_password(
    options: vestige_core::generator::GeneratorOptions,
) -> IpcResult<vestige_ipc::GeneratedPassword> {
    if in_tauri() {
        call(cmd::GENERATE_PASSWORD, Some(options)).await
    } else {
        // Browser preview: the browser's secure generator (`crypto.getRandomValues`), so even
        // a preview password is random. Nothing is saved.
        preview(|p| p.status.generator = options.normalized());
        let crypto = web_sys::window()
            .and_then(|w| w.crypto().ok())
            .ok_or(IpcError::Internal)?;
        let mut source = |buf: &mut [u8]| {
            crypto
                .get_random_values_with_u8_array(buf)
                .map(|_| ())
                .map_err(|_| vestige_core::generator::GenerateError::Random)
        };
        let mut password = vestige_core::generator::generate(&options, &mut source)
            .map_err(|_| IpcError::Internal)?;
        Ok(vestige_ipc::GeneratedPassword {
            password: std::mem::take(&mut *password),
        })
    }
}

/// "Is my password safe?" (Password maker): the password goes straight to the backend (in-process
/// IPC); only the first 5 characters of its SHA-1 leave the computer. Never saved, never scored.
pub(crate) async fn check_password(password: String) -> IpcResult<PasswordOutcome> {
    let payload = ScanRequest {
        password: Some(password),
    };
    if in_tauri() {
        call(cmd::CHECK_PASSWORD, Some(&payload)).await
    } else {
        // Browser preview: no lookup.
        drop(payload);
        Ok(PasswordOutcome::Checked { times_seen: 0 })
    }
}

/// Fake facts for the browser preview (no libphonenumber in the window): a Quebec number in
/// NANPA's fiction range, the same facts the app shows for its demo number.
fn preview_phone_facts(masked: String) -> vestige_core::phone::PhoneFacts {
    use vestige_core::connections::Localized;
    let quebec = Localized {
        en: "Quebec".to_owned(),
        fr: "Québec".to_owned(),
    };
    vestige_core::phone::PhoneFacts {
        masked,
        valid: true,
        possible: true,
        country_code: 1,
        region: Some("CA".to_owned()),
        country: Some(Localized {
            en: "Canada".to_owned(),
            fr: "Canada".to_owned(),
        }),
        area: Some(quebec.clone()),
        area_broad: Some(quebec),
        line_type: vestige_core::phone::LineType::FixedLineOrMobile,
        carrier: None,
        time_zones: vec!["America/Toronto".to_owned()],
        read_as_plus_one: true,
    }
}

pub(crate) async fn add_phone(phone: String) -> IpcResult<Profile> {
    if in_tauri() {
        call(cmd::ADD_PHONE, Some(vestige_ipc::PhonePayload { phone })).await
    } else {
        let digits: String = phone.chars().filter(char::is_ascii_digit).collect();
        if digits.len() < 7 {
            return Err(IpcError::InvalidPhone);
        }
        preview(|p| {
            let id = p.profile.phones.iter().map(|e| e.id).max().unwrap_or(0) + 1;
            p.profile.phones.push(vestige_ipc::ProfilePhone {
                id,
                masked: vestige_core::phone::mask(&format!("+1{digits}"), 1),
            });
            Ok(p.profile.clone())
        })
    }
}

pub(crate) async fn remove_phone(id: i64) -> IpcResult<Profile> {
    if in_tauri() {
        call(cmd::REMOVE_PHONE, Some(vestige_ipc::PhoneRef { id })).await
    } else {
        Ok(preview(|p| {
            p.profile.phones.retain(|e| e.id != id);
            p.profile.clone()
        }))
    }
}

fn preview_phone_results() -> Vec<vestige_ipc::PhoneResult> {
    preview(|p| {
        p.profile
            .phones
            .iter()
            .map(|ph| vestige_ipc::PhoneResult {
                id: ph.id,
                facts: preview_phone_facts(ph.masked.clone()),
            })
            .collect()
    })
}

/// Part of Home's Check: facts of every saved number, worked out offline in the backend.
pub(crate) async fn check_phones() -> IpcResult<Vec<vestige_ipc::PhoneResult>> {
    if in_tauri() {
        call(cmd::CHECK_PHONES, None::<()>).await
    } else {
        Ok(preview_phone_results())
    }
}

/// The facts again when Home reopens (empty until Home checked them in this session).
pub(crate) async fn phone_results() -> IpcResult<Vec<vestige_ipc::PhoneResult>> {
    if in_tauri() {
        call(cmd::PHONE_RESULTS, None::<()>).await
    } else {
        Ok(Vec::new())
    }
}

/// "Show the full number": the three formats of one saved number.
pub(crate) async fn phone_formats(id: i64) -> IpcResult<vestige_core::phone::PhoneFormats> {
    if in_tauri() {
        call(cmd::PHONE_FORMATS, Some(vestige_ipc::PhoneRef { id })).await
    } else {
        Ok(vestige_core::phone::PhoneFormats {
            international: "+1 514-555-0123".to_owned(),
            national: "(514) 555-0123".to_owned(),
            e164: "+15145550123".to_owned(),
        })
    }
}

/// "Check a number once, without saving it".
pub(crate) async fn check_phone_once(phone: String) -> IpcResult<vestige_ipc::PhoneOnce> {
    if in_tauri() {
        call(
            cmd::CHECK_PHONE_ONCE,
            Some(vestige_ipc::PhonePayload { phone }),
        )
        .await
    } else {
        let digits: String = phone.chars().filter(char::is_ascii_digit).collect();
        if digits.len() < 7 {
            return Err(IpcError::InvalidPhone);
        }
        Ok(vestige_ipc::PhoneOnce {
            facts: preview_phone_facts(vestige_core::phone::mask("+15145550123", 1)),
            formats: phone_formats(0).await?,
        })
    }
}

/// "Add to my plan" on a phone result.
pub(crate) async fn add_phone_step(step: vestige_core::phone::PhoneStep) -> IpcResult<()> {
    if in_tauri() {
        call(
            cmd::ADD_PHONE_STEP,
            Some(vestige_ipc::PhoneStepPayload { step }),
        )
        .await
    } else {
        Ok(())
    }
}

/// "Add to my plan" after the Password maker found the password in leaks.
pub(crate) async fn add_password_step() -> IpcResult<()> {
    if in_tauri() {
        call(cmd::ADD_PASSWORD_STEP, None::<()>).await
    } else {
        Ok(())
    }
}

/// Copies the password; the backend clears the clipboard after the returned delay.
pub(crate) async fn copy_password(password: String) -> IpcResult<vestige_ipc::CopyResult> {
    let payload = vestige_ipc::GeneratedPassword { password };
    if in_tauri() {
        call(cmd::COPY_PASSWORD, Some(&payload)).await
    } else {
        // Browser preview: the clipboard is not touched.
        Ok(vestige_ipc::CopyResult {
            clear_after_secs: vestige_ipc::CLIPBOARD_CLEAR_SECS,
        })
    }
}

/// My connections: a live snapshot taken by the backend (made-up data in demo mode).
pub(crate) async fn connections_snapshot() -> IpcResult<vestige_core::connections::ConnectionsReport>
{
    use vestige_core::connections::{
        KnownKind, KnownProgram, Localized, Os, analyze_with, demo_place, demo_snapshot,
    };
    if in_tauri() {
        call(cmd::CONNECTIONS_SNAPSHOT, None::<()>).await
    } else {
        // Browser preview: the demo snapshot with a two-entry stand-in list (fake data only).
        let entry = |id: &str, name: &str, kind, en: &str, fr: &str| KnownProgram {
            id: id.to_owned(),
            os: Os::Windows,
            category: vestige_core::connections::KnownCategory::default(),
            names: vec![name.to_owned()],
            kind,
            publisher: "Example".to_owned(),
            description: Localized {
                en: en.to_owned(),
                fr: fr.to_owned(),
            },
            folders: Vec::new(),
            source: "https://example.com/".to_owned(),
            name_documented: true,
            name_source: None,
            last_verified: "2026-11-17".to_owned(),
        };
        let list = vec![
            entry(
                "mozilla-firefox",
                "firefox.exe",
                KnownKind::App,
                "Firefox web browser.",
                "Navigateur Web Firefox.",
            ),
            entry(
                "windows-svchost",
                "svchost.exe",
                KnownKind::System,
                "Windows service host.",
                "Hôte de services Windows.",
            ),
        ];
        let now = (js_sys::Date::now() / 1000.0) as u64;
        Ok(analyze_with(
            &demo_snapshot(Os::Windows, now),
            &list,
            true,
            &demo_place,
        ))
    }
}

/// The minimal Wi-Fi card (made-up values in demo mode and the browser preview).
pub(crate) async fn wifi_status() -> IpcResult<vestige_core::connections::WifiStatus> {
    use vestige_core::connections::{Encryption, Protection, WifiStatus};
    if in_tauri() {
        call(cmd::WIFI_STATUS, None::<()>).await
    } else {
        Ok(WifiStatus::Connected {
            protection: Some(Protection::Wpa2Personal),
            encryption: Some(Encryption::Ccmp),
            bars: Some(4),
            internet_elsewhere: false,
        })
    }
}

/// The best-practices entries (the bundled data file).
pub(crate) async fn best_practices() -> IpcResult<Vec<vestige_core::practices::Practice>> {
    if in_tauri() {
        call(cmd::BEST_PRACTICES, None::<()>).await
    } else {
        preview_practices()
    }
}

/// Browser preview, development builds: the same file the app bundles. Release builds have no
/// preview data (the window always runs inside Vestige).
#[cfg(debug_assertions)]
fn preview_practices() -> IpcResult<Vec<vestige_core::practices::Practice>> {
    vestige_practices::published().map_err(|_| IpcError::Internal)
}

#[cfg(not(debug_assertions))]
fn preview_practices() -> IpcResult<Vec<vestige_core::practices::Practice>> {
    Ok(Vec::new())
}

/// Asks the backend to open entry `id`'s page in the default browser (by id, never a URL).
pub(crate) async fn open_practice_link(id: String, french: bool) -> IpcResult<()> {
    if in_tauri() {
        call(
            cmd::OPEN_PRACTICE_LINK,
            Some(vestige_ipc::OpenPracticeLink { id, french }),
        )
        .await
    } else {
        // Browser preview: nothing is opened.
        Ok(())
    }
}

/// How many requests Vestige sent this session (top-bar indicator; a number only).
pub(crate) async fn ledger_count() -> IpcResult<u64> {
    if in_tauri() {
        call(cmd::LEDGER_COUNT, None::<()>).await
    } else {
        let cleared = preview(|p| p.ledger_cleared);
        Ok(preview_ledger(cleared).entries.len() as u64)
    }
}

pub(crate) async fn set_bigger_text(enabled: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::SET_BIGGER_TEXT, Some(SetFlag { enabled })).await
    } else {
        Ok(preview(|p| {
            p.status.bigger_text = enabled;
            p.status.clone()
        }))
    }
}

/// My computer: "Remember my choice". Saving it reads nothing.
pub(crate) async fn set_computer_read_on_open(enabled: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::SET_COMPUTER_READ_ON_OPEN, Some(SetFlag { enabled })).await
    } else {
        Ok(preview(|p| {
            p.status.computer_read_on_open = enabled;
            p.status.clone()
        }))
    }
}

/// Traffic opt-in: keep a daily summary (7, 30 or 90 days; 0 = off, deletes them).
pub(crate) async fn set_traffic_keep_days(days: u32) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(
            cmd::SET_TRAFFIC_KEEP_DAYS,
            Some(vestige_ipc::SetDays { days }),
        )
        .await
    } else {
        Ok(preview(|p| {
            p.status.traffic_keep_days = days;
            p.status.clone()
        }))
    }
}

/// Traffic opt-in: remember program names (off deletes them).
pub(crate) async fn set_traffic_remember(enabled: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::SET_TRAFFIC_REMEMBER, Some(SetFlag { enabled })).await
    } else {
        Ok(preview(|p| {
            p.status.traffic_remember = enabled;
            p.status.clone()
        }))
    }
}

/// Traffic: the saved days, newest first (made-up ones in the preview).
pub(crate) async fn traffic_days() -> IpcResult<vestige_ipc::TrafficDays> {
    if in_tauri() {
        call(cmd::TRAFFIC_DAYS, None::<()>).await
    } else {
        Ok(vestige_ipc::TrafficDays {
            days: vestige_core::traffic::demo_days(preview_os()),
            demo: true,
        })
    }
}

/// Expert mode: the capture library the user installed (`#capture` in the preview).
pub(crate) async fn capture_library() -> IpcResult<Option<vestige_core::traffic::CaptureLibrary>> {
    if in_tauri() {
        call(cmd::CAPTURE_LIBRARY, None::<()>).await
    } else {
        Ok(preview_flag("capture").then(|| {
            if preview_os() == vestige_core::connections::Os::Linux {
                vestige_core::traffic::CaptureLibrary::Libpcap
            } else {
                vestige_core::traffic::CaptureLibrary::Npcap
            }
        }))
    }
}

/// Expert mode: the separate capture opt-in (refused without a library).
pub(crate) async fn set_traffic_capture(enabled: bool) -> IpcResult<AppStatus> {
    if in_tauri() {
        call(cmd::SET_TRAFFIC_CAPTURE, Some(SetFlag { enabled })).await
    } else {
        Ok(preview(|p| {
            p.status.traffic_capture = enabled && preview_flag("capture");
            p.status.clone()
        }))
    }
}

// ----- Clean a file -----
// The browser preview has no files: it shows an empty list (layout work only).

/// The page is open (`true`) or left (`false`, the list is cleared).
pub(crate) async fn clean_page(open: bool) -> IpcResult<vestige_ipc::CleanList> {
    if in_tauri() {
        call(cmd::CLEAN_PAGE, Some(SetFlag { enabled: open })).await
    } else {
        Ok(vestige_ipc::CleanList::default())
    }
}

pub(crate) async fn clean_revision() -> IpcResult<u64> {
    if in_tauri() {
        call(cmd::CLEAN_REVISION, None::<()>).await
    } else {
        Ok(0)
    }
}

pub(crate) async fn clean_list() -> IpcResult<vestige_ipc::CleanList> {
    if in_tauri() {
        call(cmd::CLEAN_LIST, None::<()>).await
    } else {
        Ok(vestige_ipc::CleanList::default())
    }
}

/// "Choose files": the system dialog, opened by the backend (the paths stay there).
pub(crate) async fn clean_choose() -> IpcResult<vestige_ipc::CleanList> {
    if in_tauri() {
        call(cmd::CLEAN_CHOOSE, None::<()>).await
    } else {
        Ok(vestige_ipc::CleanList::default())
    }
}

pub(crate) async fn clean_run(
    ids: Option<Vec<u32>>,
    locale: String,
) -> IpcResult<vestige_ipc::CleanList> {
    if in_tauri() {
        call(cmd::CLEAN_RUN, Some(vestige_ipc::CleanRun { ids, locale })).await
    } else {
        Ok(vestige_ipc::CleanList::default())
    }
}

pub(crate) async fn clean_remove(id: u32) -> IpcResult<vestige_ipc::CleanList> {
    if in_tauri() {
        call(cmd::CLEAN_REMOVE, Some(vestige_ipc::CleanRef { id })).await
    } else {
        Ok(vestige_ipc::CleanList::default())
    }
}

pub(crate) async fn clean_clear() -> IpcResult<vestige_ipc::CleanList> {
    if in_tauri() {
        call(cmd::CLEAN_CLEAR, None::<()>).await
    } else {
        Ok(vestige_ipc::CleanList::default())
    }
}

thread_local! {
    /// Browser preview of Traffic: a made-up watch, lost on reload (fake data only).
    static PREVIEW_TRAFFIC: RefCell<Option<(vestige_core::traffic::Watch, u64)>> =
        const { RefCell::new(None) };
}

/// Browser preview: Linux readings when the `#linux` shortcut is on, else Windows.
fn preview_os() -> vestige_core::connections::Os {
    if preview_tokens().iter().any(|t| t == "linux") {
        vestige_core::connections::Os::Linux
    } else {
        vestige_core::connections::Os::Windows
    }
}

/// Traffic: "Start watching". The page calls it only from a click (guard test).
pub(crate) async fn traffic_start() -> IpcResult<vestige_ipc::TrafficStatus> {
    if in_tauri() {
        call(cmd::TRAFFIC_START, None::<()>).await
    } else {
        let now = (js_sys::Date::now() / 1000.0) as u64;
        PREVIEW_TRAFFIC.with(|t| {
            *t.borrow_mut() = Some((vestige_core::traffic::Watch::new(preview_os(), now), 0));
        });
        traffic_status(u64::MAX).await
    }
}

/// Traffic: Stop (also when the page closes). Drops everything watched.
pub(crate) async fn traffic_stop() -> IpcResult<vestige_ipc::TrafficStatus> {
    if in_tauri() {
        call(cmd::TRAFFIC_STOP, None::<()>).await
    } else {
        PREVIEW_TRAFFIC.with(|t| *t.borrow_mut() = None);
        Ok(vestige_ipc::TrafficStatus::default())
    }
}

/// Traffic: the state, and the view when it changed since `revision`.
pub(crate) async fn traffic_status(revision: u64) -> IpcResult<vestige_ipc::TrafficStatus> {
    if in_tauri() {
        call(
            cmd::TRAFFIC_STATUS,
            Some(vestige_ipc::TrafficSince { revision }),
        )
        .await
    } else {
        // One made-up reading per call (the page asks every two seconds).
        Ok(PREVIEW_TRAFFIC.with(|t| {
            let mut t = t.borrow_mut();
            let Some((watch, tick)) = t.as_mut() else {
                return vestige_ipc::TrafficStatus::default();
            };
            let at = watch.started_at() + *tick * vestige_core::traffic::SAMPLE_SECS;
            let os = preview_os();
            watch.add(
                &vestige_core::traffic::demo_sample(os, *tick, at),
                &vestige_core::connections::demo_place,
            );
            *tick += 1;
            vestige_ipc::TrafficStatus {
                watching: true,
                stopped: None,
                revision: *tick,
                view: Some(watch.view(&[], true)),
            }
        }))
    }
}

/// Firewall tab: the firewall's settings, read once after a click (made-up data in demo mode and
/// in the browser preview).
pub(crate) async fn firewall_status() -> IpcResult<vestige_core::firewall::FirewallReport> {
    if in_tauri() {
        call(cmd::FIREWALL_STATUS, None::<()>).await
    } else {
        Ok(vestige_core::firewall::demo_report(preview_os()))
    }
}
