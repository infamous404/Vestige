//! The local database: SQLite encrypted with SQLCipher (AES-256), key in the OS keychain.
//!
//! - The key is 32 random bytes, passed to SQLCipher as a raw key (no passphrase, no KDF).
//! - It lives only in the OS keychain ([`SecretName::DatabaseKey`]) and in memory while the
//!   app runs (zeroized on drop by SQLCipher's own memory handling and our `Zeroizing` buffers).
//! - If the database exists but its key is gone, we stop with [`StorageError::KeyMissing`]
//!   instead of silently creating a new key (which would orphan the data).
//! - Only one process at a time may use the data folder: an exclusive OS file lock
//!   (`vestige.lock`) is held for as long as the [`Database`] lives. Without it, two instances
//!   starting together could each create a key and leave the database and keychain out of sync.
//! - After saving a new key we read it back from the keychain before creating the database.
//! - `secure_delete` overwrites deleted content; `foreign_keys` is on.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use rusqlite::{Connection, OptionalExtension, params};
use zeroize::Zeroizing;

use crate::secrets::{SecretError, SecretName, SecretStore};

/// Database file name inside the app data directory.
pub const DB_FILE: &str = "vestige.db";

/// Lock file guarding the data folder against a second running instance.
pub const LOCK_FILE: &str = "vestige.lock";

/// Latest schema version (SQLite `user_version`).
const SCHEMA_VERSION: i64 = 6;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error(transparent)]
    Secret(#[from] SecretError),
    #[error(
        "the database key is missing from the OS keychain, so the existing data cannot be opened"
    )]
    KeyMissing,
    #[error("the database could not be decrypted with the stored key")]
    WrongKey,
    #[error("the database was created by a newer version of Vestige")]
    TooNew,
    #[error("Vestige is already running and using this data")]
    InUse,
    #[error("database error: {0}")]
    Sql(String),
    #[error("file error: {0}")]
    Io(String),
}

impl From<rusqlite::Error> for StorageError {
    fn from(err: rusqlite::Error) -> Self {
        // rusqlite errors describe SQL and codes, never row contents we did not put in the SQL.
        Self::Sql(err.to_string())
    }
}

/// App settings stored in the database. Keys are stable strings; never rename one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingKey {
    /// Version of the ethical-use disclaimer the user accepted.
    ConsentVersion,
    /// Date (YYYY-MM-DD, UTC) the disclaimer was accepted.
    ConsentDate,
    /// The first-run walkthrough was completed or skipped.
    WalkthroughDone,
    /// "dark" or "light".
    Theme,
    /// "fr-CA" or "en-CA".
    Locale,
    /// "true" when offline mode is on (no lookups at all).
    OfflineMode,
    /// "true" when demo mode is on (fake example results).
    DemoMode,
    /// Version of the username-check notice the user confirmed ("each site will see a request").
    UsernameNotice,
    /// Version of the WebView2 diagnostic-data notice the user dismissed (Windows).
    WebviewNotice,
    /// "true" when the username check also visits sites that put the username in the host
    /// name (off by default: the DNS resolver and the network would see the username).
    UsernameHostSites,
    /// The password generator's options as JSON (length and character kinds; never a password).
    GeneratorOptions,
    /// "simple" or "advanced": how much detail the window shows (display only). Absent until
    /// the user picks a view (Simple is the default).
    DisplayMode,
    /// "true" when Simple uses bigger text (20 px instead of 18 px). Display only.
    BiggerText,
    /// "true" when My computer reads this computer as soon as its page opens ("Remember my
    /// choice"). Off by default: the page waits for a click.
    ComputerReadOnOpen,
    /// How many times the password checked on the Password maker was seen in leaks, saved
    /// only when the user chose "Add to my plan" (a number: never the password).
    PlanPasswordStep,
    /// Phone steps the user added with "Add to my plan": step ids only (`pin,dncl`), never a
    /// number.
    PlanPhoneSteps,
    /// Traffic: days a daily summary per program is kept (`7`, `30`, `90`); missing or `0` =
    /// nothing is saved (opt-in).
    TrafficKeepDays,
    /// Traffic: remember the names of programs seen on the internet (opt-in).
    TrafficRemember,
    /// Traffic expert mode: the separate capture opt-in (off by default; nothing captures yet).
    TrafficCapture,
}

impl SettingKey {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ConsentVersion => "consent.version",
            Self::ConsentDate => "consent.date",
            Self::WalkthroughDone => "walkthrough.done",
            Self::Theme => "ui.theme",
            Self::Locale => "ui.locale",
            Self::OfflineMode => "mode.offline",
            Self::DemoMode => "mode.demo",
            Self::UsernameNotice => "notice.usernames",
            Self::WebviewNotice => "notice.webview",
            Self::UsernameHostSites => "check.username_host_sites",
            Self::GeneratorOptions => "generator.options",
            Self::DisplayMode => "ui.display",
            Self::BiggerText => "ui.bigger_text",
            Self::ComputerReadOnOpen => "conn.read_on_open",
            Self::PlanPasswordStep => "plan.password_step",
            Self::PlanPhoneSteps => "plan.phone_steps",
            Self::TrafficKeepDays => "traffic.keep_days",
            Self::TrafficRemember => "traffic.remember_programs",
            Self::TrafficCapture => "traffic.capture",
        }
    }
}

/// An open, decrypted database.
pub struct Database {
    conn: Mutex<Connection>,
    path: PathBuf,
    /// Exclusive lock on the data folder, released when the database is dropped (or the
    /// process exits, even after a crash).
    _lock: Option<File>,
}

impl std::fmt::Debug for Database {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Database")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl Database {
    /// Opens the database in `dir` (creating it and its key on first run).
    ///
    /// Fails with [`StorageError::InUse`] if another process already has it open.
    pub fn open_in_dir(dir: &Path, secrets: &dyn SecretStore) -> Result<Self, StorageError> {
        std::fs::create_dir_all(dir).map_err(io_error)?;
        // Everything below happens under the lock: no other instance can race us.
        let lock = lock_dir(dir)?;
        let path = dir.join(DB_FILE);
        let stored = stored_key(secrets)?;
        let size = std::fs::metadata(&path).map(|m| m.len()).ok();

        let key = match (size, stored) {
            // Existing database (or an empty file left by an interrupted first run whose key
            // was saved): open it with the stored key.
            (Some(_), Some(key)) => key,
            // An empty file without a key holds no data: start over.
            (Some(0), None) => {
                std::fs::remove_file(&path).map_err(io_error)?;
                create_key(secrets)?
            }
            // Data exists but its key is gone: never create a new key over it.
            (Some(_), None) => return Err(StorageError::KeyMissing),
            // First run: a fresh key, replacing any stale one left by a deleted database.
            (None, _) => create_key(secrets)?,
        };
        let mut db = Self::open(&path, &key)?;
        db._lock = Some(lock);
        Ok(db)
    }

    /// Opens (or creates) the database at `path` with a raw 32-byte key.
    pub fn open(path: &Path, key: &[u8; 32]) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        // Built in one wiped buffer: no temporary copy of the key's text is left behind.
        let mut pragma = Zeroizing::new(String::with_capacity(84));
        pragma.push_str("PRAGMA key = \"x'");
        for byte in key {
            for nibble in [byte >> 4, byte & 0x0f] {
                pragma.push(char::from_digit(u32::from(nibble), 16).unwrap_or('0'));
            }
        }
        pragma.push_str("'\";");
        conn.execute_batch(&pragma)?;
        drop(pragma);
        // The first real read fails if the key is wrong (or the file is not a database).
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |row| {
            row.get::<_, i64>(0)
        })
        .map_err(|_| StorageError::WrongKey)?;
        // `temp_store = MEMORY`: SQLite never writes a temporary file for sorting or indexing
        // (those would sit outside the encrypted database).
        conn.execute_batch(
            "PRAGMA foreign_keys = ON; PRAGMA secure_delete = ON; PRAGMA temp_store = MEMORY;",
        )?;
        migrate(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            path: path.to_owned(),
            _lock: None,
        })
    }

    pub(crate) fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// SQLCipher version string; empty would mean plain SQLite (never acceptable).
    pub fn cipher_version(&self) -> Result<String, StorageError> {
        let version: Option<String> = self
            .conn()
            .query_row("PRAGMA cipher_version", [], |row| row.get(0))
            .optional()?;
        version.filter(|v| !v.is_empty()).ok_or_else(|| {
            StorageError::Sql(
                "SQLCipher is not available: the database would not be encrypted".into(),
            )
        })
    }

    pub fn setting(&self, key: SettingKey) -> Result<Option<String>, StorageError> {
        Ok(self
            .conn()
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key.as_str()],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Runs raw SQL. For tests in other crates that need to build an old database layout.
    #[doc(hidden)]
    pub fn execute_for_tests(&self, sql: &str) -> Result<(), StorageError> {
        Ok(self.conn().execute_batch(sql)?)
    }

    pub fn set_setting(&self, key: SettingKey, value: &str) -> Result<(), StorageError> {
        self.conn().execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key.as_str(), value],
        )?;
        Ok(())
    }
}

fn io_error(err: std::io::Error) -> StorageError {
    StorageError::Io(err.to_string())
}

/// Takes the exclusive lock on the data folder, or reports that another instance holds it.
fn lock_dir(dir: &Path) -> Result<File, StorageError> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(LOCK_FILE))
        .map_err(io_error)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(StorageError::InUse),
        Err(TryLockError::Error(err)) => Err(io_error(err)),
    }
}

/// The database key from the keychain, if any.
fn stored_key(secrets: &dyn SecretStore) -> Result<Option<Zeroizing<[u8; 32]>>, StorageError> {
    match secrets.get(SecretName::DatabaseKey)? {
        Some(bytes) if bytes.len() == 32 => {
            let mut key = Zeroizing::new([0u8; 32]);
            key.copy_from_slice(&bytes);
            Ok(Some(key))
        }
        Some(_) => Err(StorageError::Secret(SecretError::Corrupt)),
        None => Ok(None),
    }
}

/// Creates and saves a new key, then reads it back to be sure the keychain really holds it
/// before any data is encrypted with it.
fn create_key(secrets: &dyn SecretStore) -> Result<Zeroizing<[u8; 32]>, StorageError> {
    let mut key = Zeroizing::new([0u8; 32]);
    getrandom::fill(key.as_mut()).map_err(|_| SecretError::Random)?;
    secrets.set(SecretName::DatabaseKey, key.as_ref())?;
    match stored_key(secrets)? {
        Some(read_back) if *read_back == *key => Ok(key),
        _ => Err(StorageError::Secret(SecretError::Keychain(
            "the new database key could not be read back".into(),
        ))),
    }
}

/// "Start fresh" after the data became unreadable: deletes the database files and the database
/// key from `secrets`. Fails with [`StorageError::InUse`] if another instance is running.
pub fn reset_database(dir: &Path, secrets: &dyn SecretStore) -> Result<(), StorageError> {
    std::fs::create_dir_all(dir).map_err(io_error)?;
    let _lock = lock_dir(dir)?;
    delete_database_files(dir)?;
    secrets.delete(SecretName::DatabaseKey)?;
    Ok(())
}

/// Folder (inside the data folder) where WebView2 keeps its profile and cache.
pub const WEBVIEW_FOLDER: &str = "EBWebView";

/// Marker file asking the next start to delete [`WEBVIEW_FOLDER`]. WebView2 keeps that folder
/// open while the window exists, so it cannot be deleted while Vestige runs.
pub const WEBVIEW_CLEANUP_MARKER: &str = "delete-webview-data";

/// "Delete all my data": removes the database (profile, results, history, saved lookups,
/// settings) and **every** secret Vestige keeps in the keychain, and asks the next start to
/// delete the WebView2 folder. The caller must have closed the database first. Fails with
/// [`StorageError::InUse`] if another instance is running.
pub fn delete_all_data(dir: &Path, secrets: &dyn SecretStore) -> Result<(), StorageError> {
    std::fs::create_dir_all(dir).map_err(io_error)?;
    let _lock = lock_dir(dir)?;
    delete_database_files(dir)?;
    crate::secrets::delete_all(secrets)?;
    std::fs::write(dir.join(WEBVIEW_CLEANUP_MARKER), b"").map_err(io_error)?;
    Ok(())
}

/// At start, before the window exists: if "Delete all my data" asked for it, deletes the
/// WebView2 folder, then the marker. Returns true if the folder was deleted. If the folder
/// cannot be deleted yet, the marker stays and the next start tries again.
pub fn finish_webview_cleanup(dir: &Path) -> Result<bool, StorageError> {
    let marker = dir.join(WEBVIEW_CLEANUP_MARKER);
    if !marker.exists() {
        return Ok(false);
    }
    match std::fs::remove_dir_all(dir.join(WEBVIEW_FOLDER)) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(io_error(e)),
    }
    std::fs::remove_file(&marker).map_err(io_error)?;
    Ok(true)
}

fn migrate(conn: &Connection) -> Result<(), StorageError> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version > SCHEMA_VERSION {
        return Err(StorageError::TooNew);
    }
    if version < 1 {
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE settings (
                 key   TEXT PRIMARY KEY NOT NULL,
                 value TEXT NOT NULL
             ) STRICT;
             PRAGMA user_version = 1;
             COMMIT;",
        )?;
    }
    if version < 2 {
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE profile_emails (
                 email    TEXT PRIMARY KEY NOT NULL,
                 added_at INTEGER NOT NULL
             ) STRICT;
             CREATE TABLE profile_usernames (
                 username TEXT PRIMARY KEY NOT NULL,
                 added_at INTEGER NOT NULL
             ) STRICT;
             CREATE TABLE scans (
                 id              INTEGER PRIMARY KEY,
                 scanned_at      INTEGER NOT NULL,
                 score           INTEGER NOT NULL,
                 level           TEXT NOT NULL,
                 weights_version INTEGER NOT NULL,
                 result_json     TEXT NOT NULL
             ) STRICT;
             CREATE TABLE provider_cache (
                 key        TEXT PRIMARY KEY NOT NULL,
                 provider   TEXT NOT NULL,
                 value_json TEXT NOT NULL,
                 stored_at  INTEGER NOT NULL,
                 expires_at INTEGER NOT NULL
             ) STRICT;
             PRAGMA user_version = 2;
             COMMIT;",
        )?;
    }
    if version < 3 {
        // Action plan steps the user marked resolved, by stable step key. Kept apart from scans:
        // the score never depends on them.
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE plan_resolved (
                 step_key    TEXT PRIMARY KEY NOT NULL,
                 resolved_at INTEGER NOT NULL
             ) STRICT;
             PRAGMA user_version = 3;
             COMMIT;",
        )?;
    }
    if version < 4 {
        // One latest full result plus a history of reduced entries (score, finding names),
        // instead of a full result per scan. The old `scans` table stays until the app has
        // converted its rows (see `legacy_scans`), then it is dropped.
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE latest_result (
                 id          INTEGER PRIMARY KEY CHECK (id = 1),
                 result_json TEXT NOT NULL
             ) STRICT;
             CREATE TABLE history (
                 id         INTEGER PRIMARY KEY,
                 scanned_at INTEGER NOT NULL,
                 entry_json TEXT NOT NULL
             ) STRICT;
             INSERT INTO latest_result (id, result_json)
                 SELECT 1, result_json FROM scans ORDER BY scanned_at DESC, id DESC LIMIT 1;
             PRAGMA user_version = 4;
             COMMIT;",
        )?;
    }
    if version < 5 {
        // The user's own phone numbers (E.164 only), checked offline.
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE profile_phones (
                 phone            TEXT PRIMARY KEY,
                 read_as_plus_one INTEGER NOT NULL,
                 added_at         INTEGER NOT NULL
             ) STRICT;
             PRAGMA user_version = 5;
             COMMIT;",
        )?;
    }
    if version < 6 {
        // Traffic opt-ins: a daily summary per program (JSON: never an address, port or time of
        // day) and the names of programs seen on the internet.
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE traffic_days (
                 day          TEXT NOT NULL,
                 program      TEXT NOT NULL,
                 summary_json TEXT NOT NULL,
                 PRIMARY KEY (day, program)
             ) STRICT;
             CREATE TABLE traffic_known (
                 program TEXT PRIMARY KEY
             ) STRICT;
             PRAGMA user_version = 6;
             COMMIT;",
        )?;
    }
    Ok(())
}

/// Removes the database file and its SQLite side files from `dir`.
pub fn delete_database_files(dir: &Path) -> Result<(), StorageError> {
    for name in [
        DB_FILE,
        "vestige.db-journal",
        "vestige.db-wal",
        "vestige.db-shm",
    ] {
        match std::fs::remove_file(dir.join(name)) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(StorageError::Io(e.to_string())),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::MemorySecretStore;

    /// A keychain that silently loses writes (simulates a broken credential store).
    #[derive(Debug)]
    struct ForgetfulStore;

    impl SecretStore for ForgetfulStore {
        fn get(&self, _: SecretName) -> Result<Option<Zeroizing<Vec<u8>>>, SecretError> {
            Ok(None)
        }
        fn set(&self, _: SecretName, _: &[u8]) -> Result<(), SecretError> {
            Ok(())
        }
        fn delete(&self, _: SecretName) -> Result<(), SecretError> {
            Ok(())
        }
    }

    /// Nothing readable on disk, and no temporary file outside the encrypted database.
    #[test]
    fn no_plain_text_and_no_temporary_files_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open_in_dir(dir.path(), &MemorySecretStore::new()).unwrap();
        let temp_store: i64 = db
            .conn()
            .query_row("PRAGMA temp_store", [], |row| row.get(0))
            .unwrap();
        assert_eq!(temp_store, 2, "temporary tables and indexes stay in memory");

        for i in 0..200 {
            db.add_email(&format!("sample.user{i}@example.com"), i)
                .unwrap();
            db.add_username(&format!("zzsampleuser{i}"), i).unwrap();
        }
        // A sort big enough that SQLite would use temporary storage for it.
        let sorted = db.emails().unwrap();
        assert_eq!(sorted.len(), 200);
        drop(db);

        for entry in std::fs::read_dir(dir.path()).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            assert!(
                name == DB_FILE || name == LOCK_FILE || name.starts_with("vestige.db-"),
                "unexpected file in the data folder: {name}"
            );
            let bytes = std::fs::read(entry.path()).unwrap();
            for needle in [
                &b"sample.user"[..],
                b"example.com",
                b"zzsampleuser",
                b"SQLite format",
            ] {
                assert!(
                    !bytes.windows(needle.len()).any(|w| w == needle),
                    "{name} contains readable text"
                );
            }
        }
    }

    #[test]
    fn a_second_instance_is_refused_while_the_first_runs() {
        let dir = tempfile::tempdir().unwrap();
        let secrets = MemorySecretStore::new();
        let first = Database::open_in_dir(dir.path(), &secrets).unwrap();
        let key_before = secrets.get(SecretName::DatabaseKey).unwrap().unwrap();

        assert!(matches!(
            Database::open_in_dir(dir.path(), &secrets),
            Err(StorageError::InUse)
        ));
        assert!(matches!(
            reset_database(dir.path(), &secrets),
            Err(StorageError::InUse)
        ));
        // The refused attempts changed nothing.
        let key_after = secrets.get(SecretName::DatabaseKey).unwrap().unwrap();
        assert_eq!(key_before.as_slice(), key_after.as_slice());

        drop(first);
        Database::open_in_dir(dir.path(), &secrets).unwrap();
    }

    #[test]
    fn empty_file_without_a_key_starts_over() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(DB_FILE), b"").unwrap();
        let secrets = MemorySecretStore::new();
        let db = Database::open_in_dir(dir.path(), &secrets).unwrap();
        db.set_setting(SettingKey::Theme, "dark").unwrap();
        assert!(secrets.get(SecretName::DatabaseKey).unwrap().is_some());
    }

    #[test]
    fn empty_file_with_a_saved_key_is_opened_with_that_key() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(DB_FILE), b"").unwrap();
        let secrets = MemorySecretStore::new();
        secrets.set(SecretName::DatabaseKey, &[5; 32]).unwrap();
        drop(Database::open_in_dir(dir.path(), &secrets).unwrap());
        assert_eq!(
            secrets
                .get(SecretName::DatabaseKey)
                .unwrap()
                .unwrap()
                .as_slice(),
            &[5; 32]
        );
        // It really is encrypted with the saved key.
        Database::open(&dir.path().join(DB_FILE), &[5; 32]).unwrap();
    }

    #[test]
    fn a_key_the_keychain_cannot_return_is_never_used() {
        let dir = tempfile::tempdir().unwrap();
        let err = Database::open_in_dir(dir.path(), &ForgetfulStore).unwrap_err();
        assert!(
            matches!(err, StorageError::Secret(SecretError::Keychain(_))),
            "{err:?}"
        );
        assert!(
            !dir.path().join(DB_FILE).exists(),
            "no data encrypted with a lost key"
        );
    }

    #[test]
    fn reset_deletes_the_database_and_its_key() {
        let dir = tempfile::tempdir().unwrap();
        let secrets = MemorySecretStore::new();
        Database::open_in_dir(dir.path(), &secrets)
            .unwrap()
            .set_setting(SettingKey::Theme, "light")
            .unwrap();
        // Simulate the bug: the key in the keychain no longer matches the data.
        secrets.set(SecretName::DatabaseKey, &[9; 32]).unwrap();
        assert!(matches!(
            Database::open_in_dir(dir.path(), &secrets),
            Err(StorageError::WrongKey)
        ));

        reset_database(dir.path(), &secrets).unwrap();
        assert!(!dir.path().join(DB_FILE).exists());
        assert!(secrets.get(SecretName::DatabaseKey).unwrap().is_none());

        let db = Database::open_in_dir(dir.path(), &secrets).unwrap();
        assert_eq!(
            db.setting(SettingKey::Theme).unwrap(),
            None,
            "fresh, empty database"
        );
    }

    #[test]
    fn delete_all_my_data_removes_the_database_every_secret_and_the_webview_folder() {
        let dir = tempfile::tempdir().unwrap();
        let secrets = MemorySecretStore::new();
        {
            let db = Database::open_in_dir(dir.path(), &secrets).unwrap();
            db.add_email("jane.doe@example.com", 1).unwrap();
            db.add_username("sample_user", 1).unwrap();
            db.set_latest_result("{\"fake\":true}").unwrap();
            db.add_history(100, "{}").unwrap();
            db.set_step_resolved("password:leaked", true, 1).unwrap();
            db.set_setting(SettingKey::Theme, "light").unwrap();
        }
        secrets.set(SecretName::CacheHmacKey, &[7; 32]).unwrap();
        // WebView2's profile folder, with a file in it.
        let webview = dir.path().join(WEBVIEW_FOLDER).join("Default");
        std::fs::create_dir_all(&webview).unwrap();
        std::fs::write(webview.join("Cookies"), b"fake").unwrap();

        delete_all_data(dir.path(), &secrets).unwrap();

        for name in [
            DB_FILE,
            "vestige.db-journal",
            "vestige.db-wal",
            "vestige.db-shm",
        ] {
            assert!(!dir.path().join(name).exists(), "{name} is gone");
        }
        for name in SecretName::ALL {
            assert!(secrets.get(name).unwrap().is_none(), "{name:?} is gone");
        }
        // The WebView2 folder goes at the next start, before the window exists.
        assert!(dir.path().join(WEBVIEW_CLEANUP_MARKER).exists());
        assert!(finish_webview_cleanup(dir.path()).unwrap());
        assert!(!dir.path().join(WEBVIEW_FOLDER).exists());
        assert!(!dir.path().join(WEBVIEW_CLEANUP_MARKER).exists());
        assert!(!finish_webview_cleanup(dir.path()).unwrap(), "only once");

        // What is left: the lock file only. A new database starts empty, with a new key.
        let left: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left, [LOCK_FILE]);
        let db = Database::open_in_dir(dir.path(), &secrets).unwrap();
        assert!(db.emails().unwrap().is_empty() && db.usernames().unwrap().is_empty());
        assert_eq!(db.latest_result().unwrap(), None);
        assert!(db.history().unwrap().is_empty() && db.resolved_steps().unwrap().is_empty());
        assert_eq!(db.setting(SettingKey::Theme).unwrap(), None);
    }

    #[test]
    fn delete_all_is_refused_while_the_database_is_open() {
        let dir = tempfile::tempdir().unwrap();
        let secrets = MemorySecretStore::new();
        let _db = Database::open_in_dir(dir.path(), &secrets).unwrap();
        assert!(matches!(
            delete_all_data(dir.path(), &secrets),
            Err(StorageError::InUse)
        ));
        assert!(dir.path().join(DB_FILE).exists(), "nothing was deleted");
        assert!(secrets.get(SecretName::DatabaseKey).unwrap().is_some());
    }

    /// Fake marker that must never appear in plain text on disk.
    const MARKER: &str = "FAKE-MARKER-jane.doe@example.com";

    #[test]
    fn file_on_disk_is_encrypted() {
        let dir = tempfile::tempdir().unwrap();
        let secrets = MemorySecretStore::new();
        {
            let db = Database::open_in_dir(dir.path(), &secrets).unwrap();
            db.set_setting(SettingKey::Locale, MARKER).unwrap();
        }
        let bytes = std::fs::read(dir.path().join(DB_FILE)).unwrap();
        assert!(
            !bytes.starts_with(b"SQLite format 3\0"),
            "plain SQLite header found"
        );
        assert!(
            !bytes.windows(MARKER.len()).any(|w| w == MARKER.as_bytes()),
            "plain text found in the database file"
        );
    }

    #[test]
    fn sqlcipher_is_linked() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open_in_dir(dir.path(), &MemorySecretStore::new()).unwrap();
        let version = db.cipher_version().unwrap();
        assert!(
            version.starts_with('4'),
            "unexpected SQLCipher version {version}"
        );
    }

    #[test]
    fn reopens_with_the_stored_key() {
        let dir = tempfile::tempdir().unwrap();
        let secrets = MemorySecretStore::new();
        Database::open_in_dir(dir.path(), &secrets)
            .unwrap()
            .set_setting(SettingKey::Theme, "light")
            .unwrap();
        let db = Database::open_in_dir(dir.path(), &secrets).unwrap();
        assert_eq!(
            db.setting(SettingKey::Theme).unwrap().as_deref(),
            Some("light")
        );
        db.set_setting(SettingKey::Theme, "dark").unwrap();
        assert_eq!(
            db.setting(SettingKey::Theme).unwrap().as_deref(),
            Some("dark")
        );
        assert_eq!(db.setting(SettingKey::Locale).unwrap(), None);
    }

    #[test]
    fn wrong_key_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DB_FILE);
        Database::open(&path, &[1; 32]).unwrap();
        assert!(matches!(
            Database::open(&path, &[2; 32]),
            Err(StorageError::WrongKey)
        ));
    }

    #[test]
    fn missing_key_never_overwrites_existing_data() {
        let dir = tempfile::tempdir().unwrap();
        Database::open_in_dir(dir.path(), &MemorySecretStore::new()).unwrap();
        let before = std::fs::read(dir.path().join(DB_FILE)).unwrap();

        let empty = MemorySecretStore::new();
        assert!(matches!(
            Database::open_in_dir(dir.path(), &empty),
            Err(StorageError::KeyMissing)
        ));
        assert!(
            empty.get(SecretName::DatabaseKey).unwrap().is_none(),
            "no new key created"
        );
        assert_eq!(std::fs::read(dir.path().join(DB_FILE)).unwrap(), before);
    }

    #[test]
    fn newer_schema_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DB_FILE);
        {
            let db = Database::open(&path, &[3; 32]).unwrap();
            db.conn()
                .execute_batch("PRAGMA user_version = 99;")
                .unwrap();
        }
        assert!(matches!(
            Database::open(&path, &[3; 32]),
            Err(StorageError::TooNew)
        ));
    }

    #[test]
    fn delete_removes_files_and_a_new_database_gets_a_new_key() {
        let dir = tempfile::tempdir().unwrap();
        let secrets = MemorySecretStore::new();
        Database::open_in_dir(dir.path(), &secrets).unwrap();
        let old_key = secrets.get(SecretName::DatabaseKey).unwrap().unwrap();
        delete_database_files(dir.path()).unwrap();
        assert!(!dir.path().join(DB_FILE).exists());
        delete_database_files(dir.path()).unwrap(); // idempotent

        Database::open_in_dir(dir.path(), &secrets).unwrap();
        let new_key = secrets.get(SecretName::DatabaseKey).unwrap().unwrap();
        assert_ne!(old_key.as_slice(), new_key.as_slice());
    }
}
