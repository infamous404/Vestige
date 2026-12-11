//! App state: the encrypted database (or why it is unavailable), the network client with its
//! offline switch, and the cache key.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::time::Duration;

use crate::clipboard::Clipboard;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use vestige_core::remediation::Card;
use vestige_ipc::{IpcError, StorageProblem};

use crate::datadir::{DataLocation, DataMode, secret_store};
use vestige_providers::cache::CacheKeyer;
use vestige_providers::http::{HttpConfig, OfflineSwitch, PoliteClient};
use vestige_providers::ledger::Ledger;
use vestige_providers::profiles::{self, CheckControl, SiteList};
use vestige_providers::sources::{PwnedPasswords, XposedOrNot};
use vestige_storage::secrets::SecretStore;
use vestige_storage::{SettingKey, StorageError, delete_all_data, reset_database};

pub(crate) use vestige_session::store::{SharedStorage, lock};
use vestige_session::store::{cache_keyer, open_storage};

/// What the app is connected to. Production values everywhere except in the flow tests, which
/// point the lookups at a local mock server (`flow_tests.rs`).
pub(crate) struct Wiring {
    /// Settings of the lookup client (breaches, password).
    pub(crate) lookup: HttpConfig,
    /// Base addresses of the lookup services; `None` means the real one.
    pub(crate) xposedornot: Option<tauri::Url>,
    pub(crate) pwned_passwords: Option<tauri::Url>,
    /// The username-check site list and its client settings; `None` means the bundled list.
    pub(crate) sites: Option<(SiteList, HttpConfig)>,
    /// Where copied passwords go, and how long until they are cleared.
    pub(crate) clipboard: Arc<dyn Clipboard>,
    pub(crate) clipboard_clear_after: Duration,
    /// Where My connections snapshots come from (the real table in production).
    pub(crate) connections: ConnectionSource,
    /// Where the Wi-Fi card's state comes from (the system in production).
    pub(crate) wifi: WifiSource,
    /// Where Traffic readings come from, and how often.
    pub(crate) traffic: crate::commands_traffic::TrafficWiring,
    /// Where the Firewall tab's settings come from (the system in production).
    pub(crate) firewall: FirewallSource,
    /// Hands a best-practices link to the default browser (a stand-in in tests).
    pub(crate) open_link: LinkOpener,
}

/// Opens a (validated) link in the default browser.
pub(crate) type LinkOpener = Arc<dyn Fn(&str) -> Result<(), ()> + Send + Sync>;

/// Reads the firewall's settings (never changes them).
pub(crate) type FirewallSource =
    Arc<dyn Fn() -> Option<vestige_core::firewall::FirewallReport> + Send + Sync>;

/// Reads the Wi-Fi card's state.
pub(crate) type WifiSource = Arc<dyn Fn() -> vestige_core::connections::WifiStatus + Send + Sync>;

/// Takes a connection snapshot at the given Unix time.
pub(crate) type ConnectionSource = Arc<
    dyn Fn(u64) -> Result<vestige_core::connections::Snapshot, vestige_connections::SnapshotError>
        + Send
        + Sync,
>;

impl Wiring {
    pub(crate) fn production() -> Self {
        Self {
            lookup: HttpConfig::default(),
            xposedornot: None,
            pwned_passwords: None,
            sites: None,
            clipboard: crate::clipboard::system(),
            clipboard_clear_after: Duration::from_secs(u64::from(
                vestige_ipc::CLIPBOARD_CLEAR_SECS,
            )),
            connections: Arc::new(vestige_connections::snapshot),
            wifi: Arc::new(vestige_connections::wifi::status),
            traffic: crate::commands_traffic::TrafficWiring::production(),
            firewall: Arc::new(vestige_connections::firewall::read),
            open_link: Arc::new(|url| crate::open_link::open_in_browser(url).map_err(|_| ())),
        }
    }
}

pub(crate) struct AppState {
    dir: PathBuf,
    /// Real data, a development folder or a throwaway folder (see `datadir`).
    pub(crate) mode: DataMode,
    /// The keychain of this mode. `None` if the OS keychain could not be used.
    secrets: Option<Arc<dyn SecretStore>>,
    pub(crate) storage: SharedStorage,
    pub(crate) offline: OfflineSwitch,
    /// `None` only if the TLS stack could not be initialised.
    pub(crate) client: Option<Arc<PoliteClient>>,
    /// `None` only if the keychain and the system random generator both failed: lookups are
    /// refused then, because no trustworthy key exists for the cache and the result references.
    keyer: Mutex<Option<Arc<CacheKeyer>>>,
    /// Set while a breach check or a username check runs, so two never overlap.
    pub(crate) scanning: Arc<AtomicBool>,
    /// Separate client for the username check (shorter timeout, one attempt, 2 s per host).
    /// Its allowlist is the default site list: no site with the username in its host name.
    pub(crate) profile_client: Option<Arc<PoliteClient>>,
    /// The default site list: the bundled list **without** the sites that put the username in
    /// the host name. `None` only if the list could not be parsed.
    pub(crate) sites: Option<Arc<SiteList>>,
    /// The whole list and a client allowed to reach all of it. Used only when the user turned
    /// on "also check sites that show the username in their address".
    pub(crate) profile_client_all: Option<Arc<PoliteClient>>,
    pub(crate) sites_all: Option<Arc<SiteList>>,
    pub(crate) username_job: Arc<UsernameJob>,
    /// The bundled remediation cards (empty only if one failed to load; CI prevents that).
    pub(crate) cards: Arc<Vec<Card>>,
    /// Resolved marks in demo mode: in memory only, never mixed with real data.
    pub(crate) demo_resolved: Mutex<std::collections::BTreeSet<String>>,
    /// Times seen of the last leaked password the Password maker checked (a number, never the
    /// password), so "Add to my plan" adds what was really found. In memory only.
    pub(crate) last_password_seen: Mutex<Option<u64>>,
    /// Home checked the phone numbers in this session (their facts show until the app closes;
    /// they are worked out again from the saved numbers, never saved themselves).
    pub(crate) phones_checked: std::sync::atomic::AtomicBool,
    /// Clean a file: the page's files (in memory only, cleared when the page closes).
    pub(crate) clean: crate::commands_clean::Session,
    /// Every request the clients send, for the Network ledger page. In memory only.
    pub(crate) ledger: Arc<Ledger>,
    /// The clipboard for copied passwords; copies are numbered so only the latest copy's
    /// timer clears it.
    pub(crate) clipboard: Arc<dyn Clipboard>,
    pub(crate) clipboard_copies: Arc<AtomicU64>,
    pub(crate) clipboard_clear_after: Duration,
    /// My connections: the snapshot source and the reviewed list of known programs.
    pub(crate) connections: ConnectionSource,
    pub(crate) wifi: WifiSource,
    /// Traffic: the watch (memory only) and where its readings come from.
    pub(crate) traffic: crate::commands_traffic::Session,
    pub(crate) traffic_wiring: crate::commands_traffic::TrafficWiring,
    pub(crate) firewall: FirewallSource,
    pub(crate) open_link: LinkOpener,
    /// The best-practices entries (bundled data file, validated by tests).
    pub(crate) practices: Arc<Vec<vestige_core::practices::Practice>>,
    pub(crate) known_programs: Arc<Vec<vestige_core::connections::KnownProgram>>,
    /// The bundled DB-IP Lite databases (country, network owner), opened on the first look at
    /// My computer (never at start). Inside: `None` only if they could not be opened (tests
    /// prevent that); addresses are then shown without a country.
    pub(crate) geo: Arc<std::sync::OnceLock<Option<Arc<vestige_connections::geo::Geo>>>>,
    /// Lookup service addresses when they are not the real ones (tests only).
    xposedornot_url: Option<tauri::Url>,
    pwned_passwords_url: Option<tauri::Url>,
}

/// The running (or last) username check.
#[derive(Default)]
pub(crate) struct UsernameJob {
    /// `Some` while a check runs.
    pub(crate) control: Mutex<Option<Arc<CheckControl>>>,
    /// Why the last check could not be saved.
    pub(crate) error: Mutex<Option<IpcError>>,
    /// The running (or last) check is a one-off check of a typed username.
    pub(crate) once: std::sync::atomic::AtomicBool,
    /// Result of the last one-off check: in memory only, never saved, cleared by "Delete all
    /// my data" and when the app closes.
    pub(crate) once_result: Mutex<Option<vestige_core::profile::ProfileScan>>,
}

impl UsernameJob {
    pub(crate) fn control(&self) -> MutexGuard<'_, Option<Arc<CheckControl>>> {
        self.control.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn error(&self) -> MutexGuard<'_, Option<IpcError>> {
        self.error.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn once_result(&self) -> MutexGuard<'_, Option<vestige_core::profile::ProfileScan>> {
        self.once_result
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl AppState {
    pub(crate) fn open(location: DataLocation) -> Self {
        Self::open_wired(location, Wiring::production())
    }

    pub(crate) fn open_wired(location: DataLocation, wiring: Wiring) -> Self {
        let DataLocation { dir, mode } = location;
        let secrets = secret_store(mode)
            .inspect_err(|err| tracing::error!(error = %err, "keychain unavailable"))
            .ok();
        let storage = open_storage(&dir, secrets.as_deref());
        let offline_on = storage
            .db
            .as_ref()
            .and_then(|db| db.setting(SettingKey::OfflineMode).ok().flatten())
            .is_some_and(|v| v == "true");
        let offline = OfflineSwitch::new(offline_on);
        // One ledger for every client: no request can be sent without being recorded.
        let ledger = Arc::new(Ledger::default());
        let new_client = |config: HttpConfig| match PoliteClient::new(config, offline.clone()) {
            Ok(client) => Some(Arc::new(client.with_ledger(ledger.clone()))),
            Err(err) => {
                tracing::error!(error = %err, "network client unavailable");
                None
            }
        };
        let client = new_client(wiring.lookup);
        // Two lists, each with a client whose allowlist is exactly that list's hosts: the
        // default client cannot reach a `<username>.example.com` host at all.
        let (full, test_config) = match wiring.sites {
            Some((list, config)) => (Some(list), Some(config)),
            None => (
                SiteList::bundled()
                    .inspect_err(|err| tracing::error!(error = %err, "site list unavailable"))
                    .ok(),
                None,
            ),
        };
        let default_list = full.as_ref().map(SiteList::without_username_in_host);
        let config_for = |list: &SiteList| {
            test_config
                .clone()
                .unwrap_or_else(|| profiles::http_config(list))
        };
        let profile_client = default_list
            .as_ref()
            .and_then(|l| new_client(config_for(l)));
        let profile_client_all = full.as_ref().and_then(|l| new_client(config_for(l)));
        let sites = default_list.map(Arc::new);
        let sites_all = full.map(Arc::new);
        let keyer = cache_keyer(secrets.as_deref()).map(Arc::new);
        Self {
            dir,
            mode,
            secrets,
            storage: Arc::new(Mutex::new(storage)),
            offline,
            client,
            keyer: Mutex::new(keyer),
            scanning: Arc::new(AtomicBool::new(false)),
            profile_client,
            sites,
            profile_client_all,
            sites_all,
            username_job: Arc::new(UsernameJob::default()),
            cards: Arc::new(vestige_remediation::load_all().unwrap_or_else(|err| {
                tracing::error!(error = %err, "remediation cards unavailable");
                Vec::new()
            })),
            demo_resolved: Mutex::new(std::collections::BTreeSet::new()),
            last_password_seen: Mutex::new(None),
            phones_checked: std::sync::atomic::AtomicBool::new(false),
            clean: crate::commands_clean::Session::default(),
            ledger,
            clipboard: wiring.clipboard,
            clipboard_copies: Arc::new(AtomicU64::new(0)),
            clipboard_clear_after: wiring.clipboard_clear_after,
            connections: wiring.connections,
            wifi: wiring.wifi,
            traffic: Default::default(),
            traffic_wiring: wiring.traffic,
            firewall: wiring.firewall,
            open_link: wiring.open_link,
            // Drafts wait for the owner's review: shown only outside the real data folder
            // (development builds and throwaway folders), with a "Draft" mark.
            practices: Arc::new(
                if mode == DataMode::Real {
                    vestige_practices::published()
                } else {
                    vestige_practices::load()
                }
                .unwrap_or_else(|_| {
                    tracing::warn!("best-practices file could not be read");
                    Vec::new()
                }),
            ),
            geo: Arc::new(std::sync::OnceLock::new()),
            known_programs: Arc::new(vestige_connections::known::load().unwrap_or_else(|_| {
                tracing::warn!("known-programs list could not be read");
                Vec::new()
            })),
            xposedornot_url: wiring.xposedornot,
            pwned_passwords_url: wiring.pwned_passwords,
        }
    }

    /// The breach lookup service on this client (the real one unless wired otherwise).
    pub(crate) fn xposedornot(&self, client: Arc<PoliteClient>) -> XposedOrNot {
        match &self.xposedornot_url {
            Some(url) => XposedOrNot::with_base_url(client, url.clone()),
            None => XposedOrNot::new(client),
        }
    }

    /// The password check service on this client (the real one unless wired otherwise).
    pub(crate) fn pwned_passwords(&self, client: Arc<PoliteClient>) -> PwnedPasswords {
        match &self.pwned_passwords_url {
            Some(url) => PwnedPasswords::with_base_url(client, url.clone()),
            None => PwnedPasswords::new(client),
        }
    }

    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    /// The key for cache entries and result references, or an error if none could be made.
    pub(crate) fn keyer(&self) -> Result<Arc<CacheKeyer>, IpcError> {
        self.keyer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .ok_or(IpcError::Internal)
    }

    pub(crate) fn storage(&self) -> MutexGuard<'_, vestige_session::store::Storage> {
        lock(&self.storage)
    }

    /// "Start fresh": only when the existing data cannot be decrypted. Deletes the database
    /// and its key, then opens a new, empty database.
    pub(crate) fn reset(&self) -> Result<(), String> {
        let mut storage = self.storage();
        if !matches!(
            storage.problem,
            Some(StorageProblem::KeyMissing | StorageProblem::WrongKey)
        ) {
            return Err("starting fresh is only offered when the data cannot be opened".into());
        }
        storage.db = None;
        let keychain = self
            .secrets
            .as_deref()
            .ok_or_else(|| "the keychain is unavailable".to_owned())?;
        reset_database(&self.dir, keychain).map_err(|err| {
            tracing::error!(error = %err, "reset failed");
            "the data could not be reset".to_owned()
        })?;
        tracing::info!("database reset by the user");
        *storage = open_storage(&self.dir, self.secrets.as_deref());
        match storage.problem {
            None => Ok(()),
            Some(_) => Err("a new database could not be created".into()),
        }
    }

    /// "Delete all my data": the database (profile, results, history, saved lookups, settings),
    /// every key in the OS keychain, and (at the next start, see `finish_webview_cleanup`) the
    /// WebView2 folder. Then a new, empty database is opened so the first-run screens can show.
    /// Refused while a check runs, and holds the check flag throughout so no check can start
    /// (and save into the new database) while it deletes.
    pub(crate) fn delete_all(&self) -> Result<(), IpcError> {
        if self
            .scanning
            .swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            return Err(IpcError::ScanInProgress);
        }
        let mut storage = self.storage();
        // Close the database first: its files and its lock must be free.
        storage.db = None;
        let outcome = self
            .secrets
            .as_deref()
            .ok_or_else(|| {
                StorageError::Secret(vestige_storage::secrets::SecretError::Keychain(
                    "unavailable".into(),
                ))
            })
            .and_then(|keychain| delete_all_data(&self.dir, keychain));
        if let Err(err) = &outcome {
            tracing::error!(error = %err, "deleting all data failed");
        } else {
            tracing::info!("all data deleted by the user");
        }
        // Whatever happened, never leave the app without storage.
        *storage = open_storage(&self.dir, self.secrets.as_deref());
        drop(storage);
        // The old cache key is gone with the keychain entries: make a new one.
        *self.keyer.lock().unwrap_or_else(PoisonError::into_inner) =
            cache_keyer(self.secrets.as_deref()).map(Arc::new);
        self.demo_resolved
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        *self
            .last_password_seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
        self.phones_checked
            .store(false, std::sync::atomic::Ordering::SeqCst);
        *self.clean.lock().unwrap_or_else(PoisonError::into_inner) = Default::default();
        crate::commands_traffic::stop(&self.traffic);
        *self.username_job.error() = None;
        *self.username_job.once_result() = None;
        self.ledger.clear();
        self.offline.set(false);
        self.scanning
            .store(false, std::sync::atomic::Ordering::SeqCst);
        outcome.map_err(|_| IpcError::Storage)
    }
}
