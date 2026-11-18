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
use vestige_storage::secrets::{SecretName, SecretStore, load_or_create_key32};
use vestige_storage::{Database, SettingKey, StorageError, delete_all_data, reset_database};

pub(crate) struct Storage {
    pub(crate) db: Option<Database>,
    pub(crate) problem: Option<StorageProblem>,
    pub(crate) cipher_version: Option<String>,
}

pub(crate) type SharedStorage = Arc<Mutex<Storage>>;

pub(crate) fn lock(storage: &SharedStorage) -> MutexGuard<'_, Storage> {
    storage.lock().unwrap_or_else(PoisonError::into_inner)
}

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
    /// Hands a best-practices link to the default browser (a stand-in in tests).
    pub(crate) open_link: LinkOpener,
}

/// Opens a (validated) link in the default browser.
pub(crate) type LinkOpener = Arc<dyn Fn(&str) -> Result<(), ()> + Send + Sync>;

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
    pub(crate) open_link: LinkOpener,
    /// The best-practices entries (bundled data file, validated by tests).
    pub(crate) practices: Arc<Vec<vestige_core::practices::Practice>>,
    pub(crate) known_programs: Arc<Vec<vestige_core::connections::KnownProgram>>,
    /// The bundled DB-IP Lite databases (country, network owner). `None` only if they could
    /// not be opened (tests prevent that); addresses are then shown without a country.
    pub(crate) geo: Option<Arc<vestige_connections::geo::Geo>>,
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

fn problem_of(err: &StorageError) -> StorageProblem {
    match err {
        StorageError::KeyMissing => StorageProblem::KeyMissing,
        StorageError::WrongKey => StorageProblem::WrongKey,
        StorageError::Secret(_) => StorageProblem::Keychain,
        StorageError::TooNew => StorageProblem::TooNew,
        StorageError::InUse => StorageProblem::InUse,
        StorageError::Sql(_) | StorageError::Io(_) => StorageProblem::Other,
    }
}

/// Opens the encrypted database in `dir`. Never panics: problems are reported to the UI.
fn open_storage(dir: &Path, secrets: Option<&dyn SecretStore>) -> Storage {
    let opened = secrets
        .ok_or_else(|| {
            StorageError::Secret(vestige_storage::secrets::SecretError::Keychain(
                "unavailable".into(),
            ))
        })
        .and_then(|keychain| Database::open_in_dir(dir, keychain))
        .and_then(|db| db.cipher_version().map(|version| (db, version)));
    match opened {
        Ok((db, version)) => {
            tracing::info!(cipher = %version, "encrypted database ready");
            // Results saved by earlier versions become history entries; then retention.
            crate::results::convert_legacy(&db);
            crate::results::apply_retention(
                &db,
                u64::try_from(crate::clock::now_unix()).unwrap_or(0),
            );
            Storage {
                db: Some(db),
                problem: None,
                cipher_version: Some(version),
            }
        }
        Err(err) => {
            tracing::error!(error = %err, "local storage unavailable");
            Storage {
                db: None,
                problem: Some(problem_of(&err)),
                cipher_version: None,
            }
        }
    }
}

/// The cache key secret from the keychain, so cached results survive restarts.
fn cache_keyer(secrets: Option<&dyn SecretStore>) -> Option<CacheKeyer> {
    let persisted = secrets
        .ok_or_else(|| vestige_storage::secrets::SecretError::Keychain("unavailable".into()))
        .and_then(|keychain| load_or_create_key32(keychain, SecretName::CacheHmacKey));
    match persisted {
        Ok(secret) => Some(CacheKeyer::new(secret)),
        Err(err) => {
            tracing::warn!(error = %err, "cache key not persisted; cache lasts this session only");
            // Never a fixed key: without a random one, lookups are refused.
            CacheKeyer::random()
                .inspect_err(|err| tracing::error!(error = %err, "no cache key: lookups disabled"))
                .ok()
        }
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
            ledger,
            clipboard: wiring.clipboard,
            clipboard_copies: Arc::new(AtomicU64::new(0)),
            clipboard_clear_after: wiring.clipboard_clear_after,
            connections: wiring.connections,
            wifi: wiring.wifi,
            open_link: wiring.open_link,
            practices: Arc::new(vestige_practices::load().unwrap_or_else(|_| {
                tracing::warn!("best-practices file could not be read");
                Vec::new()
            })),
            geo: vestige_connections::geo::Geo::bundled().map(Arc::new).ok(),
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

    pub(crate) fn storage(&self) -> MutexGuard<'_, Storage> {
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
    /// Refused while a check runs.
    pub(crate) fn delete_all(&self) -> Result<(), IpcError> {
        if self.scanning.load(std::sync::atomic::Ordering::SeqCst) {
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
        *self.username_job.error() = None;
        *self.username_job.once_result() = None;
        self.ledger.clear();
        self.offline.set(false);
        outcome.map_err(|_| IpcError::Storage)
    }
}
