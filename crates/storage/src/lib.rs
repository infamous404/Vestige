//! Vestige local storage.
//!
//! - [`db`]: the encrypted SQLite database (SQLCipher, AES-256).
//! - [`secrets`]: secrets kept in the OS keychain (Windows Credential Manager first).

pub mod db;
pub mod records;
pub mod secrets;

pub use db::{
    Database, SettingKey, StorageError, WEBVIEW_FOLDER, delete_all_data, finish_webview_cleanup,
    reset_database,
};
pub use records::{CacheRecord, HistoryRecord};
