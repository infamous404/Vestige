//! Saved results: the latest full result (one, replaced by each new check) and the history
//! (reduced entries: score, level, date, finding names and counts). Also the retention rules.

use vestige_core::history::{HistoryEntry, history_cutoff, lookup_cutoff};
use vestige_core::scan::ScanResult;
use vestige_ipc::{HistoryItem, IpcError};
use vestige_storage::{Database, StorageError};

fn storage_err(err: StorageError) -> IpcError {
    tracing::error!(error = %err, "storage operation failed");
    IpcError::Storage
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, IpcError> {
    serde_json::to_string(value).map_err(|err| {
        tracing::error!(error = %err, "could not serialize a result");
        IpcError::Internal
    })
}

fn secs(time: u64) -> i64 {
    i64::try_from(time).unwrap_or(i64::MAX)
}

/// The latest saved result, if it can be read.
pub fn load_latest(db: &Database) -> Result<Option<ScanResult>, IpcError> {
    let Some(json) = db.latest_result().map_err(storage_err)? else {
        return Ok(None);
    };
    match serde_json::from_str::<ScanResult>(&json) {
        Ok(result) => Ok(Some(result)),
        Err(err) => {
            tracing::warn!(error = %err, "saved result could not be read (older format?)");
            Ok(None)
        }
    }
}

/// Saves a new result: it replaces the latest full result and adds one history entry. Then
/// applies the retention rules. A result where nothing was checked is not saved: it would
/// look like a clean check in Past checks.
pub fn save_new(db: &Database, result: &ScanResult, now: u64) -> Result<(), IpcError> {
    if result.nothing_checked() {
        return Ok(());
    }
    db.set_latest_result(&to_json(result)?)
        .map_err(storage_err)?;
    db.add_history(
        secs(result.scanned_at),
        &to_json(&HistoryEntry::from_result(result))?,
    )
    .map_err(storage_err)?;
    apply_retention(db, now);
    Ok(())
}

/// Corrects the latest result in place (an email address was removed): the full result and its
/// history entry are rewritten, no new entry is added.
pub fn replace(db: &Database, result: &ScanResult) -> Result<(), IpcError> {
    db.set_latest_result(&to_json(result)?)
        .map_err(storage_err)?;
    db.replace_latest_history(&to_json(&HistoryEntry::from_result(result))?)
        .map_err(storage_err)?;
    Ok(())
}

/// Retention: history entries older than 24 months and saved lookups fetched more than 30 days
/// ago are deleted. Failures are logged, never fatal.
pub fn apply_retention(db: &Database, now: u64) {
    match db.prune_history(secs(history_cutoff(now))) {
        Ok(0) => {}
        Ok(n) => tracing::info!(entries = n, "old history entries deleted"),
        Err(err) => tracing::warn!(error = %err, "history retention failed"),
    }
    match db.cache_prune(secs(lookup_cutoff(now))) {
        Ok(0) => {}
        Ok(n) => tracing::info!(entries = n, "old saved lookups deleted"),
        Err(err) => tracing::warn!(error = %err, "lookup retention failed"),
    }
    if let Err(err) = crate::traffic::prune(db, &crate::clock::today_utc()) {
        tracing::warn!(error = %err, "traffic days retention failed");
    }
}

/// One-time conversion of results saved by earlier versions (a full result per scan): each
/// becomes a history entry, then the old full results are deleted for good.
pub fn convert_legacy(db: &Database) {
    let rows = match db.legacy_scans() {
        Ok(rows) => rows,
        Err(err) => {
            tracing::warn!(error = %err, "old results could not be read");
            return;
        }
    };
    let mut converted = 0_u32;
    for (scanned_at, json) in &rows {
        let Ok(result) = serde_json::from_str::<ScanResult>(json) else {
            continue; // an older format: nothing useful to keep
        };
        if result.demo {
            continue;
        }
        if let Ok(entry) = to_json(&HistoryEntry::from_result(&result))
            && db.add_history(*scanned_at, &entry).is_ok()
        {
            converted += 1;
        }
    }
    match db.drop_legacy_scans() {
        Ok(()) if !rows.is_empty() => {
            tracing::info!(converted, "old results converted to history entries");
        }
        Ok(()) => {}
        Err(err) => tracing::warn!(error = %err, "old results could not be deleted"),
    }
}

/// The history, oldest first. Entries that cannot be read are skipped.
pub fn history(db: &Database) -> Result<Vec<HistoryItem>, IpcError> {
    Ok(db
        .history()
        .map_err(storage_err)?
        .into_iter()
        .filter_map(|record| {
            serde_json::from_str::<HistoryEntry>(&record.entry_json)
                .ok()
                .map(|entry| HistoryItem {
                    id: record.id,
                    entry,
                })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use vestige_core::history::{HISTORY_RETENTION_SECS, LOOKUP_RETENTION_SECS};
    use vestige_core::scan::demo_result;
    use vestige_storage::CacheRecord;
    use vestige_storage::secrets::MemorySecretStore;

    use super::*;

    fn db() -> (tempfile::TempDir, Database) {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open_in_dir(dir.path(), &MemorySecretStore::new()).unwrap();
        (dir, db)
    }

    /// A real (non-demo) result built from the fake example.
    fn result(scanned_at: u64) -> ScanResult {
        let mut result = demo_result();
        result.demo = false;
        result.scanned_at = scanned_at;
        result
    }

    #[test]
    fn each_new_result_adds_one_history_entry_and_replaces_the_latest() {
        let (_dir, db) = db();
        let now = 1_800_000_000;
        save_new(&db, &result(now - 100), now).unwrap();
        save_new(&db, &result(now), now).unwrap();

        assert_eq!(load_latest(&db).unwrap().unwrap().scanned_at, now);
        let history = history(&db).unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[1].entry.score, 90);
    }

    #[test]
    fn a_result_where_nothing_was_checked_is_not_saved() {
        let (_dir, db) = db();
        let now = 1_800_000_000;
        let mut nothing = result(now);
        for email in &mut nothing.emails {
            email.provider = None;
        }
        nothing.password = None;
        nothing.profiles = None;
        assert!(nothing.nothing_checked());
        save_new(&db, &nothing, now).unwrap();
        assert!(load_latest(&db).unwrap().is_none());
        assert!(history(&db).unwrap().is_empty());
    }

    #[test]
    fn history_rows_hold_no_address_username_or_profile_address() {
        let (_dir, db) = db();
        save_new(&db, &result(1_800_000_000), 1_800_000_000).unwrap();
        let stored = db.history().unwrap();
        let json = &stored[0].entry_json;
        for forbidden in [
            "@",
            "http",
            "sample_user",
            "s•••",
            "times_seen",
            "email_ref",
        ] {
            assert!(!json.contains(forbidden), "{forbidden} in {json}");
        }
        // The full result (with profile addresses) exists once only: the latest.
        assert!(db.latest_result().unwrap().unwrap().contains("https://"));
    }

    #[test]
    fn correcting_the_latest_result_rewrites_its_history_entry() {
        let (_dir, db) = db();
        let now = 1_800_000_000;
        save_new(&db, &result(now), now).unwrap();
        let mut corrected = result(now);
        corrected.breaches.truncate(1);
        corrected.report.score = 41;
        replace(&db, &corrected).unwrap();

        let history = history(&db).unwrap();
        assert_eq!(history.len(), 1, "no new entry");
        assert_eq!(history[0].entry.score, 41);
        assert_eq!(history[0].entry.breaches.len(), 1);
        assert_eq!(load_latest(&db).unwrap().unwrap().report.score, 41);
    }

    #[test]
    fn retention_removes_old_entries_and_old_lookups_only() {
        let (_dir, db) = db();
        let now = 1_900_000_000;
        save_new(&db, &result(now - HISTORY_RETENTION_SECS - 10), now - 5).unwrap();
        save_new(&db, &result(now - 60), now - 5).unwrap();
        let lookup = |key: &str, age: u64| CacheRecord {
            key: key.into(),
            provider: "xposedornot".into(),
            value_json: "[]".into(),
            stored_at: secs(now - age),
            expires_at: secs(now - age + 86_400),
        };
        db.cache_put(&lookup("old", LOOKUP_RETENTION_SECS + 10))
            .unwrap();
        db.cache_put(&lookup("recent", 3 * 86_400)).unwrap();

        apply_retention(&db, now);

        let history = history(&db).unwrap();
        assert_eq!(history.len(), 1, "the entry older than 24 months is gone");
        assert_eq!(history[0].entry.scanned_at, now - 60);
        assert!(db.cache_get("old").unwrap().is_none(), "older than 30 days");
        assert!(db.cache_get("recent").unwrap().is_some());
        assert!(
            load_latest(&db).unwrap().is_some(),
            "the latest result is kept"
        );
    }

    #[test]
    fn old_full_results_become_history_entries_and_are_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let secrets = MemorySecretStore::new();
        let db = Database::open_in_dir(dir.path(), &secrets).unwrap();
        // What a version 3 database held: one full result per scan.
        let first = serde_json::to_string(&result(1_700_000_000)).unwrap();
        let second = serde_json::to_string(&result(1_700_000_500)).unwrap();
        let conn_sql = format!(
            "INSERT INTO scans (scanned_at, score, level, weights_version, result_json)
             VALUES (1700000000, 90, 'high', 3, '{}'), (1700000500, 90, 'high', 3, '{}'),
                    (1700000600, 0, 'low', 1, '{{\"unreadable\":true}}');",
            first.replace('\'', "''"),
            second.replace('\'', "''")
        );
        db.execute_for_tests(&conn_sql).unwrap();

        convert_legacy(&db);

        let history = history(&db).unwrap();
        assert_eq!(history.len(), 2, "readable results only");
        assert!(
            db.legacy_scans().unwrap().is_empty(),
            "old full results are gone"
        );
        convert_legacy(&db);
        assert_eq!(
            super::history(&db).unwrap().len(),
            2,
            "running it again changes nothing"
        );
    }
}
