//! The contract between the Tauri backend (`vestige-app`) and the Leptos UI (`vestige-ui`).
//!
//! Command names and payload shapes live here so both sides cannot drift apart. The only secret
//! that ever crosses is the optional password in [`ScanRequest`]: redacted in `Debug`, wiped on
//! drop, never stored.

use serde::{Deserialize, Serialize};

/// Bump when the ethical-use disclaimer changes in substance: users are asked again.
pub const CONSENT_VERSION: u32 = 1;

/// Tauri command names.
pub mod cmd {
    pub const APP_STATUS: &str = "app_status";
    pub const ACCEPT_CONSENT: &str = "accept_consent";
    pub const FINISH_WALKTHROUGH: &str = "finish_walkthrough";
    pub const SET_THEME: &str = "set_theme";
    pub const SET_DISPLAY_MODE: &str = "set_display_mode";
    pub const SET_BIGGER_TEXT: &str = "set_bigger_text";
    pub const SET_COMPUTER_READ_ON_OPEN: &str = "set_computer_read_on_open";
    pub const SET_LOCALE: &str = "set_locale";
    pub const RESET_STORAGE: &str = "reset_storage";
    pub const GET_PROFILE: &str = "get_profile";
    pub const ADD_EMAIL: &str = "add_email";
    pub const REMOVE_EMAIL: &str = "remove_email";
    pub const ADD_PHONE: &str = "add_phone";
    pub const REMOVE_PHONE: &str = "remove_phone";
    /// Works out the facts of every saved number (offline) and remembers that Home checked them.
    pub const CHECK_PHONES: &str = "check_phones";
    /// The facts of the saved numbers, if Home checked them in this session (else empty).
    pub const PHONE_RESULTS: &str = "phone_results";
    /// The three full formats of one saved number ("Show the full number").
    pub const PHONE_FORMATS: &str = "phone_formats";
    /// One number, not saved, not in history, no score change.
    pub const CHECK_PHONE_ONCE: &str = "check_phone_once";
    /// Adds a phone step ("Add to my plan"); the setting keeps the step key only.
    pub const ADD_PHONE_STEP: &str = "add_phone_step";
    /// Clean a file: the page tells the backend it is open (drops count only then).
    pub const CLEAN_PAGE: &str = "clean_page";
    /// The files on the Clean a file page (dropped or chosen), with their findings.
    pub const CLEAN_LIST: &str = "clean_list";
    /// The Clean a file list's change counter, polled by the page.
    pub const CLEAN_REVISION: &str = "clean_revision";
    /// "Choose files": the system dialog, opened from Rust; the paths stay in Rust.
    pub const CLEAN_CHOOSE: &str = "clean_choose";
    /// Writes the clean copies (all files, or the given ids) and checks them.
    pub const CLEAN_RUN: &str = "clean_run";
    pub const CLEAN_REMOVE: &str = "clean_remove";
    pub const CLEAN_CLEAR: &str = "clean_clear";
    pub const ADD_USERNAME: &str = "add_username";
    pub const REMOVE_USERNAME: &str = "remove_username";
    pub const RUN_SCAN: &str = "run_scan";
    pub const LATEST_SCAN: &str = "latest_scan";
    pub const SET_OFFLINE: &str = "set_offline";
    pub const SET_DEMO: &str = "set_demo";
    pub const CHECK_USERNAMES: &str = "check_usernames";
    /// One username typed on the page, checked once: kept in memory only, never saved or
    /// scored, no profile needed.
    pub const CHECK_USERNAME_ONCE: &str = "check_username_once";
    pub const USERNAME_ONCE_RESULT: &str = "username_once_result";
    pub const USERNAME_CHECK_STATUS: &str = "username_check_status";
    pub const CANCEL_USERNAME_CHECK: &str = "cancel_username_check";
    pub const ACCEPT_USERNAME_NOTICE: &str = "accept_username_notice";
    pub const GET_ACTION_PLAN: &str = "get_action_plan";
    pub const SET_STEP_RESOLVED: &str = "set_step_resolved";
    pub const PROFILE_CARDS: &str = "profile_cards";
    pub const GET_HISTORY: &str = "get_history";
    pub const DELETE_HISTORY_ENTRY: &str = "delete_history_entry";
    pub const CLEAR_HISTORY: &str = "clear_history";
    pub const EXPORT_PDF: &str = "export_pdf";
    pub const EXPORT_JSON: &str = "export_json";
    pub const DELETE_ALL_DATA: &str = "delete_all_data";
    pub const DISMISS_WEBVIEW_NOTICE: &str = "dismiss_webview_notice";
    pub const SET_USERNAME_HOST_SITES: &str = "set_username_host_sites";
    pub const GET_LEDGER: &str = "get_ledger";
    /// How many requests Vestige sent this session (a number only), for the top-bar indicator.
    pub const LEDGER_COUNT: &str = "ledger_count";
    pub const CLEAR_LEDGER: &str = "clear_ledger";
    pub const GENERATE_PASSWORD: &str = "generate_password";
    pub const COPY_PASSWORD: &str = "copy_password";
    /// "Is my password safe?" on the Password maker: one password, k-anonymity, never saved,
    /// never scored. Payload [`super::ScanRequest`], answer `PasswordOutcome`.
    pub const CHECK_PASSWORD: &str = "check_password";
    /// "Add to my plan" after the Password maker found the password in leaks: adds the step
    /// "Change this password everywhere you use it" (only a count is saved, never the password).
    pub const ADD_PASSWORD_STEP: &str = "add_password_step";
    pub const CONNECTIONS_SNAPSHOT: &str = "connections_snapshot";
    pub const WIFI_STATUS: &str = "wifi_status";
    /// Traffic: "Start watching" (a click only). Reads every two seconds until stopped.
    pub const TRAFFIC_START: &str = "traffic_start";
    /// Traffic: "Stop", leaving My computer or closing; drops everything watched.
    pub const TRAFFIC_STOP: &str = "traffic_stop";
    /// Traffic: the state, and the view when it changed. Payload [`super::TrafficSince`].
    pub const TRAFFIC_STATUS: &str = "traffic_status";
    /// Traffic opt-in: keep a daily summary per program for 7, 30 or 90 days, or 0 = off
    /// (turning it off deletes every saved day). Payload [`super::SetDays`].
    pub const SET_TRAFFIC_KEEP_DAYS: &str = "set_traffic_keep_days";
    /// Traffic opt-in: remember program names ("first time on the internet"); off deletes them.
    pub const SET_TRAFFIC_REMEMBER: &str = "set_traffic_remember";
    /// Traffic: the saved days, newest first ([`super::TrafficDays`]).
    pub const TRAFFIC_DAYS: &str = "traffic_days";
    /// Expert mode: is Npcap (Windows) or libpcap (Linux) installed? Checks that the library
    /// file exists; loads nothing.
    pub const CAPTURE_LIBRARY: &str = "capture_library";
    /// Expert mode: the separate capture opt-in (refused when no library is installed).
    pub const SET_TRAFFIC_CAPTURE: &str = "set_traffic_capture";
    /// Firewall tab: reads the firewall's settings once, after a click (never changes them).
    pub const FIREWALL_STATUS: &str = "firewall_status";
    pub const BEST_PRACTICES: &str = "best_practices";
    pub const OPEN_PRACTICE_LINK: &str = "open_practice_link";
}

/// A copied password is removed from the clipboard after this many seconds (if it is still
/// Vestige's copy).
pub const CLIPBOARD_CLEAR_SECS: u32 = 30;
/// The generator page forgets the password it shows after this many seconds.
pub const PASSWORD_HIDE_SECS: u32 = 300;

/// Vestige is a self-check for one person: a profile holds at most this many email addresses
/// and this many usernames. It also bounds what a misbehaving window could ask the backend to
/// look up.
pub const MAX_PROFILE_EMAILS: usize = 10;
pub const MAX_PROFILE_USERNAMES: usize = 10;
pub const MAX_PROFILE_PHONES: usize = 10;

/// Version of the username-check notice. Bump to show it again after a meaningful change.
pub const USERNAME_NOTICE_VERSION: u32 = 1;

/// Version of the one-time notice about WebView2 diagnostic data (Windows). Bump to show it
/// again after a meaningful change.
pub const WEBVIEW_NOTICE_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

/// How much detail the window shows. Display only: it never changes what Vestige checks,
/// sends, stores, scores or exports. Simple is the default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    /// Plain language and the most useful actions.
    #[default]
    Simple,
    /// Adds technical details: identifiers, addresses, codes, sources.
    Advanced,
}

impl DisplayMode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::Advanced => "advanced",
        }
    }

    /// Only the two saved values are recognised; anything else is `None` (read as Simple).
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "simple" => Some(Self::Simple),
            "advanced" => Some(Self::Advanced),
            _ => None,
        }
    }

    #[must_use]
    pub fn is_advanced(self) -> bool {
        self == Self::Advanced
    }
}

/// Payload of [`cmd::SET_DISPLAY_MODE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetDisplayMode {
    pub mode: DisplayMode,
}

/// Why local storage is unavailable. The UI explains each case in plain language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageProblem {
    /// The database exists but its key is gone from the OS keychain.
    KeyMissing,
    /// The key in the keychain does not open the database.
    WrongKey,
    /// The OS keychain could not be used.
    Keychain,
    /// The database comes from a newer Vestige version.
    TooNew,
    /// Another Vestige window is already using the data.
    InUse,
    /// Anything else (disk full, permissions…).
    Other,
}

/// Everything the UI needs at start-up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppStatus {
    pub app_version: String,
    /// `None` when storage is ready.
    pub storage_problem: Option<StorageProblem>,
    /// SQLCipher version, shown in Settings/About as proof the database is encrypted.
    pub cipher_version: Option<String>,
    pub consent_accepted: bool,
    pub walkthrough_done: bool,
    pub theme: Theme,
    /// "fr-CA" / "en-CA"; `None` until the user picks one (the UI then follows the system).
    pub locale: Option<String>,
    /// Offline mode: no lookups at all.
    pub offline: bool,
    /// Demo mode: fake example results instead of the user's.
    pub demo: bool,
    /// The user confirmed the username-check notice ("each site will see a request").
    #[serde(default)]
    pub username_notice_accepted: bool,
    /// The one-time notice about WebView2 diagnostic data is still to be shown (Windows only).
    #[serde(default)]
    pub webview_notice_due: bool,
    /// The username check also visits the sites that put the username in the host name
    /// (`<username>.example.com`). Off by default: for those, the DNS resolver and the network
    /// see the username.
    #[serde(default)]
    pub username_host_sites: bool,
    /// How many such sites the list has.
    #[serde(default)]
    pub username_host_site_count: u32,
    /// This window uses a test data folder (development build or throwaway folder), never the
    /// user's real data. The UI says so.
    #[serde(default)]
    pub test_data: bool,
    /// The password generator's last options (never a password).
    #[serde(default)]
    pub generator: vestige_core::generator::GeneratorOptions,
    /// Simple or Advanced view (display only).
    #[serde(default)]
    pub display: DisplayMode,
    /// A view was chosen once. The first run no longer asks (Simple mode v2: Simple by
    /// default); kept so older saved settings still read.
    #[serde(default)]
    pub display_chosen: bool,
    /// Bigger text (Settings; display only).
    #[serde(default)]
    pub bigger_text: bool,
    /// My computer reads as soon as its page opens ("Remember my choice"; off by default).
    #[serde(default)]
    pub computer_read_on_open: bool,
    /// Traffic: days a daily summary is kept; 0 = off (default).
    #[serde(default)]
    pub traffic_keep_days: u32,
    /// Traffic: program names remembered (off by default).
    #[serde(default)]
    pub traffic_remember: bool,
    /// Traffic expert mode: capture opt-in (off by default).
    #[serde(default)]
    pub traffic_capture: bool,
    /// Where this system keeps Vestige's keys, so the window names it correctly.
    #[serde(default)]
    pub keychain: Keychain,
}

/// The OS keychain that holds Vestige's encryption keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keychain {
    /// Windows Credential Manager.
    #[default]
    WindowsCredentialManager,
    /// The desktop's Secret Service on Linux (GNOME Keyring, KWallet).
    SecretService,
}

impl Keychain {
    /// The keychain of the system this was built for.
    #[must_use]
    pub fn current() -> Self {
        if cfg!(target_os = "linux") {
            Self::SecretService
        } else {
            Self::WindowsCredentialManager
        }
    }

    /// The message id to use for `id` on this system: the Linux wording has its own messages
    /// (`<id>-linux`) for the few texts that name a Windows service (the keychain, the
    /// clipboard history).
    #[must_use]
    pub fn message_id(self, id: &'static str) -> &'static str {
        match (self, id) {
            (Self::SecretService, "storage-error-key-missing") => "storage-error-key-missing-linux",
            (Self::SecretService, "storage-error-wrong-key") => "storage-error-wrong-key-linux",
            (Self::SecretService, "storage-error-keychain") => "storage-error-keychain-linux",
            (Self::SecretService, "settings-key-location") => "settings-key-location-linux",
            (Self::SecretService, "settings-delete-all-body") => "settings-delete-all-body-linux",
            (Self::SecretService, "settings-delete-all-note") => "settings-delete-all-note-linux",
            (Self::SecretService, "ledger-webview-note") => "ledger-webview-note-linux",
            (Self::SecretService, "generator-privacy-clipboard") => {
                "generator-privacy-clipboard-linux"
            }
            _ => id,
        }
    }
}

/// Answer of [`cmd::USERNAME_CHECK_STATUS`], polled by the UI while a check runs. Counts only.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsernameCheckStatus {
    pub running: bool,
    /// Site checks planned, done so far, and their outcomes so far.
    pub planned: u32,
    pub done: u32,
    pub found: u32,
    pub uncertain: u32,
    /// Sites in the list (per username), for the notice text.
    pub sites: u32,
    /// Site list label, e.g. "WhatsMyName 2026-11-09".
    pub dataset: String,
    /// Why the last check could not be saved, if it failed.
    pub error: Option<IpcError>,
    /// The running (or last) check is a one-off check of a typed username.
    #[serde(default)]
    pub once: bool,
    /// Entries of the site list Vestige never uses, by reason (Advanced view).
    #[serde(default)]
    pub excluded: ListExclusions,
}

/// Entries of the WhatsMyName list left out by Vestige's rules, by reason.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListExclusions {
    /// Marked broken in the list itself.
    pub broken: u32,
    /// Need a POST request.
    pub post: u32,
    /// Need cookies or other headers Vestige does not send.
    pub headers: u32,
    /// Plain, unencrypted HTTP.
    pub http: u32,
    /// Behind an anti-robot wall (CAPTCHA, proof of work).
    pub challenge: u32,
}

/// Payload of [`cmd::ACCEPT_CONSENT`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptConsent {
    /// The "this is my own data" checkbox. Must be true.
    pub own_data: bool,
    pub version: u32,
}

/// Payload of [`cmd::SET_THEME`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetTheme {
    pub theme: Theme,
}

/// Payload of [`cmd::RESET_STORAGE`]: deletes unreadable data and its key, then starts over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResetStorage {
    /// The user ticked "I understand my Vestige data on this computer will be deleted".
    pub confirmed: bool,
}

/// Payload of [`cmd::SET_LOCALE`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetLocale {
    pub locale: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_strings_round_trip() {
        for theme in [Theme::Dark, Theme::Light] {
            assert_eq!(Theme::parse(theme.as_str()), Some(theme));
        }
        assert_eq!(Theme::parse("blue"), None);
        assert_eq!(Theme::default(), Theme::Dark);
    }

    /// Test 1 of the Simple/Advanced design: a missing or unknown value reads as Simple; only
    /// `simple` and `advanced` are recognised.
    #[test]
    fn display_mode_defaults_to_simple() {
        for mode in [DisplayMode::Simple, DisplayMode::Advanced] {
            assert_eq!(DisplayMode::parse(mode.as_str()), Some(mode));
        }
        for bad in ["", "Advanced", "expert", "true", "advanced "] {
            assert_eq!(DisplayMode::parse(bad), None, "{bad:?}");
        }
        assert_eq!(DisplayMode::default(), DisplayMode::Simple);
        let old: AppStatus = serde_json::from_str(
            r#"{"app_version":"0.1.0","storage_problem":null,"cipher_version":null,
            "consent_accepted":true,"walkthrough_done":true,"theme":"dark","locale":null,
            "offline":false,"demo":false}"#,
        )
        .unwrap();
        assert_eq!(old.display, DisplayMode::Simple);
        assert!(!old.display_chosen);
        assert!(serde_json::from_str::<SetDisplayMode>(r#"{"mode":"expert"}"#).is_err());
    }

    #[test]
    fn status_serializes_with_snake_case_enums() {
        let status = AppStatus {
            app_version: "0.1.0".into(),
            storage_problem: Some(StorageProblem::KeyMissing),
            cipher_version: None,
            consent_accepted: false,
            walkthrough_done: false,
            theme: Theme::Light,
            locale: Some("fr-CA".into()),
            offline: false,
            demo: true,
            username_notice_accepted: false,
            webview_notice_due: true,
            username_host_sites: false,
            username_host_site_count: 21,
            test_data: false,
            generator: vestige_core::generator::GeneratorOptions::default(),
            display: DisplayMode::Advanced,
            display_chosen: true,
            bigger_text: false,
            computer_read_on_open: false,
            traffic_keep_days: 0,
            traffic_remember: false,
            traffic_capture: false,
            keychain: Keychain::default(),
        };
        let json = serde_json::to_string(&status).unwrap();
        assert!(
            json.contains("\"storage_problem\":\"key_missing\""),
            "{json}"
        );
        assert!(json.contains("\"theme\":\"light\""), "{json}");
        assert_eq!(serde_json::from_str::<AppStatus>(&json).unwrap(), status);
    }
}

/// The user's profile as the window sees it. Full email addresses stay in the backend: the
/// window gets the masked form and an opaque id to name an address (to remove it).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub emails: Vec<ProfileEmail>,
    pub usernames: Vec<String>,
    /// Phone numbers, masked (`+1 ••• ••• ••23`), named by row id.
    #[serde(default)]
    pub phones: Vec<ProfilePhone>,
}

/// One phone number of the profile, masked; the full number stays in the backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfilePhone {
    pub id: i64,
    pub masked: String,
}

/// Payload of [`cmd::ADD_PHONE`] and [`cmd::CHECK_PHONE_ONCE`]: the only time a full number
/// crosses, when the user types it. Redacted in `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhonePayload {
    pub phone: String,
}

impl std::fmt::Debug for PhonePayload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhonePayload")
            .field("phone", &"<redacted>")
            .finish()
    }
}

/// Payload of [`cmd::REMOVE_PHONE`] / [`cmd::PHONE_FORMATS`]: the id from [`ProfilePhone`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneRef {
    pub id: i64,
}

/// One saved number's facts (masked inside).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneResult {
    pub id: i64,
    pub facts: vestige_core::phone::PhoneFacts,
}

/// Answer of [`cmd::CHECK_PHONE_ONCE`]: the facts and the formats of the number just typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneOnce {
    pub facts: vestige_core::phone::PhoneFacts,
    pub formats: vestige_core::phone::PhoneFormats,
}

/// Payload of [`cmd::ADD_PHONE_STEP`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneStepPayload {
    pub step: vestige_core::phone::PhoneStep,
}

/// One email address of the profile, masked (`j•••@e•••.com`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileEmail {
    pub id: i64,
    pub masked: String,
}

/// Payload of [`cmd::ADD_EMAIL`]: the only time a full address crosses, when the user types it.
/// Redacted in `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailPayload {
    pub email: String,
}

impl std::fmt::Debug for EmailPayload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmailPayload")
            .field("email", &"<redacted>")
            .finish()
    }
}

/// Payload of [`cmd::REMOVE_EMAIL`]: the id from [`ProfileEmail`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailRef {
    pub id: i64,
}

/// Payload of [`cmd::ADD_USERNAME`] / [`cmd::REMOVE_USERNAME`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsernamePayload {
    pub username: String,
}

/// Payload of [`cmd::RUN_SCAN`] and [`cmd::CHECK_PASSWORD`]. The password (optional) is checked with k-anonymity and then
/// dropped: it is redacted in `Debug` and wiped from memory when this value is dropped.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanRequest {
    pub password: Option<String>,
}

impl std::fmt::Debug for ScanRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScanRequest")
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl Drop for ScanRequest {
    fn drop(&mut self) {
        if let Some(password) = self.password.as_mut() {
            zeroize::Zeroize::zeroize(password);
        }
    }
}

/// Answer of [`cmd::GENERATE_PASSWORD`] and payload of [`cmd::COPY_PASSWORD`]: one generated
/// password. Redacted in `Debug`, wiped from memory when dropped. Never saved or logged.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedPassword {
    pub password: String,
}

impl std::fmt::Debug for GeneratedPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("GeneratedPassword(<redacted>)")
    }
}

impl Drop for GeneratedPassword {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut self.password);
    }
}

/// Answer of [`cmd::COPY_PASSWORD`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyResult {
    /// Seconds until the clipboard is cleared (if it still holds this copy).
    pub clear_after_secs: u32,
}

/// Payload of [`cmd::OPEN_PRACTICE_LINK`]: an entry id, never a URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenPracticeLink {
    pub id: String,
    /// Open the French page when the entry has one.
    pub french: bool,
}

/// Payload of [`cmd::SET_OFFLINE`] / [`cmd::SET_DEMO`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetFlag {
    pub enabled: bool,
}

/// Errors returned by commands. Codes only: the UI shows a translated message, and nothing
/// personal (such as an email address) is ever included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IpcError {
    InvalidEmail,
    InvalidUsername,
    InvalidPhone,
    AlreadyAdded,
    /// The profile already holds the most addresses or usernames it can.
    ProfileFull,
    NoEmails,
    ScanInProgress,
    NoUsernames,
    NoticeRequired,
    Offline,
    ConsentRequired,
    /// Nothing to export or show yet.
    NoResults,
    /// The PDF could not be written to the Downloads folder.
    ExportFailed,
    /// The link could not be handed to the default browser.
    OpenLink,
    /// My connections: the connection table could not be read (or no support on this system).
    Connections,
    /// The clipboard could not be used (another program holds it, or no clipboard support).
    Clipboard,
    Storage,
    Internal,
}

impl IpcError {
    /// Fluent message id of the translated message.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::InvalidEmail => "error-invalid-email",
            Self::InvalidUsername => "error-invalid-username",
            Self::InvalidPhone => "error-invalid-phone",
            Self::AlreadyAdded => "error-already-added",
            Self::ProfileFull => "error-profile-full",
            Self::NoEmails => "error-no-emails",
            Self::ScanInProgress => "error-scan-in-progress",
            Self::NoUsernames => "error-no-usernames",
            Self::NoticeRequired => "error-notice-required",
            Self::Offline => "error-offline",
            Self::Storage => "error-storage",
            Self::NoResults => "error-no-results",
            Self::ExportFailed => "error-export",
            Self::Clipboard => "error-clipboard",
            Self::Connections => "error-connections",
            Self::OpenLink => "error-open-link",
            Self::ConsentRequired | Self::Internal => "error-internal",
        }
    }
}

/// Usernames: 1 to 64 characters, no whitespace or control characters. Trimmed.
pub fn normalize_username(input: &str) -> Option<String> {
    let name = input.trim();
    let valid = (1..=64).contains(&name.chars().count())
        && !name.chars().any(|c| c.is_whitespace() || c.is_control());
    valid.then(|| name.to_owned())
}

#[cfg(test)]
mod more_tests {
    use super::*;

    #[test]
    fn scan_request_never_shows_the_password() {
        let request = ScanRequest {
            password: Some("hunter2-fake".into()),
        };
        assert!(!format!("{request:?}").contains("hunter2"));
    }

    #[test]
    fn email_payload_never_shows_the_address() {
        let payload = EmailPayload {
            email: "sample.user@example.com".into(),
        };
        assert!(!format!("{payload:?}").contains("sample"));
    }

    #[test]
    fn usernames() {
        assert_eq!(
            normalize_username("  sample_user "),
            Some("sample_user".into())
        );
        assert_eq!(normalize_username(""), None);
        assert_eq!(normalize_username("two words"), None);
        assert_eq!(normalize_username(&"x".repeat(65)), None);
    }

    #[test]
    fn errors_serialize_as_codes() {
        let json = serde_json::to_string(&IpcError::InvalidEmail).unwrap();
        assert_eq!(json, "\"invalid_email\"");
    }
}

/// Answer of [`cmd::GET_ACTION_PLAN`]: the numbered steps (built from the latest scan), the cards
/// they refer to, and which steps the user marked resolved. Resolved marks never change the score.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionPlanView {
    pub steps: Vec<vestige_core::plan::PlanStep>,
    /// Only the cards some step refers to.
    pub cards: Vec<vestige_core::remediation::Card>,
    /// Keys of resolved steps.
    pub resolved: Vec<String>,
    /// Built from the fake demo example.
    pub demo: bool,
    /// A scan exists (an empty plan then means "nothing to act on", not "no results yet").
    pub has_scan: bool,
}

/// Payload of [`cmd::SET_STEP_RESOLVED`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepResolved {
    pub key: String,
    pub resolved: bool,
}

/// One history entry with its id (to delete it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: i64,
    pub entry: vestige_core::history::HistoryEntry,
}

/// Answer of [`cmd::GET_HISTORY`]: past results, oldest first. Entries hold scores and finding
/// names only (no address, username or profile address).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryView {
    pub entries: Vec<HistoryItem>,
    /// The fake demo history (demo mode): nothing can be deleted.
    pub demo: bool,
    /// Entries older than this many months are deleted automatically.
    pub retention_months: u32,
}

/// Payload of [`cmd::DELETE_HISTORY_ENTRY`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryDelete {
    pub id: i64,
}

/// Payload of [`cmd::EXPORT_PDF`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportPdf {
    /// "fr-CA" or "en-CA".
    pub locale: String,
    /// Off by default: with it, the file shows full email addresses and profile addresses.
    pub full_details: bool,
}

/// Payload of [`cmd::EXPORT_JSON`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportJson {
    /// Off by default: with it, the file includes the addresses of public profiles. Email
    /// addresses are always masked in the JSON export.
    pub full_details: bool,
}

/// Answer of [`cmd::EXPORT_PDF`]: the name of the file written in the Downloads folder. Not
/// its full path, which contains the Windows user name and is of no use to the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedPdf {
    pub file_name: String,
}

/// Payload of [`cmd::DELETE_ALL_DATA`]: the user ticked the confirmation box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteAll {
    pub confirmed: bool,
}

/// One host the lookup client may contact, and what for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllowedHost {
    pub host: String,
    /// `None` only for a host that is not one of the real lookup services (tests).
    pub purpose: Option<vestige_core::ledger::Purpose>,
}

/// Answer of [`cmd::GET_LEDGER`] / [`cmd::CLEAR_LEDGER`]: the requests Vestige itself sent this
/// session, and every host it is able to contact. No personal data: hosts, times, purposes and
/// sizes only. Requests of the window's web engine (WebView2) are not Vestige's and are not
/// here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerView {
    /// Oldest first. In memory only: gone when Vestige closes.
    pub entries: Vec<vestige_core::ledger::LedgerEntry>,
    /// Older entries dropped because the ledger was full.
    pub dropped: u64,
    /// Hosts of the lookup services.
    pub lookup_hosts: Vec<AllowedHost>,
    /// Hosts of the username check's default site list (sorted).
    pub username_hosts: Vec<String>,
    /// Sites that put the username in the host name, as `*.example.com` (sorted). Only
    /// contacted when `host_sites_on`.
    pub username_host_patterns: Vec<String>,
    /// The user turned those sites on in Settings.
    pub host_sites_on: bool,
}

#[cfg(test)]
mod keychain_tests {
    use super::Keychain;

    #[test]
    fn linux_wording_only_for_texts_that_name_a_windows_service() {
        let windows = Keychain::WindowsCredentialManager;
        let linux = Keychain::SecretService;
        for id in [
            "storage-error-key-missing",
            "storage-error-wrong-key",
            "storage-error-keychain",
            "settings-key-location",
            "settings-delete-all-body",
            "generator-privacy-clipboard",
        ] {
            assert_eq!(windows.message_id(id), id);
            assert_eq!(linux.message_id(id), format!("{id}-linux"));
        }
        assert_eq!(
            linux.message_id("storage-error-too-new"),
            "storage-error-too-new"
        );
    }
}

/// One file on the Clean a file page, as the window sees it: its name (never its path), what
/// it reveals, and the result of cleaning it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanFile {
    pub id: u32,
    /// File name only.
    pub name: String,
    pub format: Option<vestige_core::clean::Format>,
    pub size: u64,
    pub findings: Vec<vestige_core::clean::Finding>,
    /// Could not be read (unsupported, too big, broken, protected).
    pub problem: Option<vestige_core::clean::CleanProblem>,
    pub result: Option<CleanResult>,
}

/// The clean copy of one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanResult {
    /// The copy's file name (in the same folder as the original).
    pub name: Option<String>,
    pub size: u64,
    /// The copy read again (nothing removable is left).
    pub after: Vec<vestige_core::clean::Finding>,
    pub problem: Option<vestige_core::clean::CleanProblem>,
}

/// Payload of [`cmd::SET_TRAFFIC_KEEP_DAYS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetDays {
    pub days: u32,
}

/// Answer of [`cmd::TRAFFIC_DAYS`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrafficDays {
    pub days: Vec<vestige_core::traffic::SavedDay>,
    /// Demo mode: made-up days.
    pub demo: bool,
}

/// Payload of [`cmd::TRAFFIC_STATUS`]: the revision the page already shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrafficSince {
    pub revision: u64,
}

/// Why watching stopped by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrafficStop {
    /// After [`vestige_core::traffic::MAX_MINUTES`] minutes ("Start again").
    TimeLimit,
    /// The connection table could not be read.
    Unavailable,
}

/// Answer of [`cmd::TRAFFIC_STATUS`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrafficStatus {
    pub watching: bool,
    pub stopped: Option<TrafficStop>,
    /// Goes up with every reading.
    pub revision: u64,
    /// Only when `revision` differs from the one the page sent.
    pub view: Option<vestige_core::traffic::TrafficView>,
}

/// The page's list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanList {
    pub files: Vec<CleanFile>,
    /// Demo mode: built-in sample files, nothing written.
    pub demo: bool,
    /// More files were dropped than the page takes.
    pub truncated: bool,
    /// Change counter ([`cmd::CLEAN_REVISION`]).
    #[serde(default)]
    pub revision: u64,
}

/// Payload of [`cmd::CLEAN_RUN`]: which files (`None` = all), and the language of the copy's
/// name (`-clean` / `-nettoye`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanRun {
    pub ids: Option<Vec<u32>>,
    pub locale: String,
}

/// Payload of [`cmd::CLEAN_REMOVE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanRef {
    pub id: u32,
}
