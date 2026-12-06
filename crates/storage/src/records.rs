//! Profile, scan history and provider cache, all inside the encrypted database.
//!
//! Plain strings and integers only: this crate does not know the domain types. Email
//! addresses are stored here (encrypted at rest) because they are the user's own profile;
//! scan results store masked addresses only.

use rusqlite::{OptionalExtension, params};

use crate::db::{Database, StorageError};

/// One history entry: a past result reduced to its score and finding names (no personal data).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRecord {
    pub id: i64,
    pub scanned_at: i64,
    pub entry_json: String,
}

/// One provider cache entry. `key` is an opaque HMAC digest, never a raw email.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheRecord {
    pub key: String,
    pub provider: String,
    pub value_json: String,
    pub stored_at: i64,
    pub expires_at: i64,
}

impl Database {
    // ----- Profile -----

    /// Email addresses in the order they were added.
    pub fn emails(&self) -> Result<Vec<String>, StorageError> {
        self.list("SELECT email FROM profile_emails ORDER BY added_at, email")
    }

    /// Email addresses with their row ids, in the order they were added. The id is what the
    /// window uses to name an address (it only ever sees the masked form).
    pub fn email_entries(&self) -> Result<Vec<(i64, String)>, StorageError> {
        let conn = self.conn();
        let mut statement =
            conn.prepare("SELECT rowid, email FROM profile_emails ORDER BY added_at, email")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// The address with this row id, if it is still in the profile.
    pub fn email_by_id(&self, id: i64) -> Result<Option<String>, StorageError> {
        Ok(self
            .conn()
            .query_row(
                "SELECT email FROM profile_emails WHERE rowid = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Adds an address (already validated and normalised by the caller). Returns false if it
    /// was already there.
    pub fn add_email(&self, email: &str, now: i64) -> Result<bool, StorageError> {
        Ok(self.conn().execute(
            "INSERT OR IGNORE INTO profile_emails (email, added_at) VALUES (?1, ?2)",
            params![email, now],
        )? == 1)
    }

    pub fn remove_email(&self, email: &str) -> Result<bool, StorageError> {
        Ok(self.conn().execute(
            "DELETE FROM profile_emails WHERE email = ?1",
            params![email],
        )? == 1)
    }

    /// Phone numbers (E.164) with their row ids and whether they were typed without `+`, in
    /// the order they were added. The window names a number by its id (it sees the masked form).
    pub fn phone_entries(&self) -> Result<Vec<(i64, String, bool)>, StorageError> {
        let conn = self.conn();
        let mut statement = conn.prepare(
            "SELECT rowid, phone, read_as_plus_one FROM profile_phones ORDER BY added_at, phone",
        )?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Adds a number (already parsed to E.164 by the caller). Returns false if it was already
    /// there.
    pub fn add_phone(
        &self,
        e164: &str,
        read_as_plus_one: bool,
        now: i64,
    ) -> Result<bool, StorageError> {
        Ok(self.conn().execute(
            "INSERT OR IGNORE INTO profile_phones (phone, read_as_plus_one, added_at) VALUES (?1, ?2, ?3)",
            params![e164, read_as_plus_one, now],
        )? == 1)
    }

    pub fn remove_phone_by_id(&self, id: i64) -> Result<bool, StorageError> {
        Ok(self
            .conn()
            .execute("DELETE FROM profile_phones WHERE rowid = ?1", params![id])?
            == 1)
    }

    pub fn usernames(&self) -> Result<Vec<String>, StorageError> {
        self.list("SELECT username FROM profile_usernames ORDER BY added_at, username")
    }

    pub fn add_username(&self, username: &str, now: i64) -> Result<bool, StorageError> {
        Ok(self.conn().execute(
            "INSERT OR IGNORE INTO profile_usernames (username, added_at) VALUES (?1, ?2)",
            params![username, now],
        )? == 1)
    }

    pub fn remove_username(&self, username: &str) -> Result<bool, StorageError> {
        Ok(self.conn().execute(
            "DELETE FROM profile_usernames WHERE username = ?1",
            params![username],
        )? == 1)
    }

    fn list(&self, sql: &str) -> Result<Vec<String>, StorageError> {
        let conn = self.conn();
        let mut statement = conn.prepare(sql)?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    // ----- Traffic (opt-ins) -----

    /// One program's saved summary for one day (`YYYY-MM-DD`), as JSON.
    pub fn traffic_day(&self, day: &str, program: &str) -> Result<Option<String>, StorageError> {
        Ok(self
            .conn()
            .query_row(
                "SELECT summary_json FROM traffic_days WHERE day = ?1 AND program = ?2",
                params![day, program],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn put_traffic_day(
        &self,
        day: &str,
        program: &str,
        json: &str,
    ) -> Result<(), StorageError> {
        self.conn().execute(
            "INSERT OR REPLACE INTO traffic_days (day, program, summary_json) VALUES (?1, ?2, ?3)",
            params![day, program, json],
        )?;
        Ok(())
    }

    /// Every saved summary as `(day, JSON)`, newest day first.
    pub fn traffic_days(&self) -> Result<Vec<(String, String)>, StorageError> {
        let conn = self.conn();
        let mut statement =
            conn.prepare("SELECT day, summary_json FROM traffic_days ORDER BY day DESC, program")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Deletes the days before `day` (`YYYY-MM-DD`; retention). Returns how many rows.
    pub fn prune_traffic_days(&self, day: &str) -> Result<usize, StorageError> {
        Ok(self
            .conn()
            .execute("DELETE FROM traffic_days WHERE day < ?1", params![day])?)
    }

    pub fn clear_traffic_days(&self) -> Result<usize, StorageError> {
        Ok(self.conn().execute("DELETE FROM traffic_days", [])?)
    }

    /// Names of programs seen on the internet (opt-in memory).
    pub fn traffic_known(&self) -> Result<Vec<String>, StorageError> {
        self.list("SELECT program FROM traffic_known ORDER BY program")
    }

    pub fn add_traffic_known(&self, program: &str) -> Result<(), StorageError> {
        self.conn().execute(
            "INSERT OR IGNORE INTO traffic_known (program) VALUES (?1)",
            params![program],
        )?;
        Ok(())
    }

    pub fn clear_traffic_known(&self) -> Result<usize, StorageError> {
        Ok(self.conn().execute("DELETE FROM traffic_known", [])?)
    }

    // ----- Latest result and history -----

    /// Saves the latest full result (one row: the previous one is replaced). This is the only
    /// place where profile addresses of a result are kept.
    pub fn set_latest_result(&self, result_json: &str) -> Result<(), StorageError> {
        self.conn().execute(
            "INSERT INTO latest_result (id, result_json) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET result_json = excluded.result_json",
            params![result_json],
        )?;
        Ok(())
    }

    /// The latest full result, if any.
    pub fn latest_result(&self) -> Result<Option<String>, StorageError> {
        Ok(self
            .conn()
            .query_row(
                "SELECT result_json FROM latest_result WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Adds a history entry (score, level, finding names and counts; the caller builds it and
    /// guarantees it holds no personal data).
    pub fn add_history(&self, scanned_at: i64, entry_json: &str) -> Result<i64, StorageError> {
        let conn = self.conn();
        conn.execute(
            "INSERT INTO history (scanned_at, entry_json) VALUES (?1, ?2)",
            params![scanned_at, entry_json],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Rewrites the most recent history entry (when the result it came from was corrected,
    /// e.g. an email address was removed). Returns false if there is no entry.
    pub fn replace_latest_history(&self, entry_json: &str) -> Result<bool, StorageError> {
        Ok(self.conn().execute(
            "UPDATE history SET entry_json = ?1
             WHERE id = (SELECT id FROM history ORDER BY scanned_at DESC, id DESC LIMIT 1)",
            params![entry_json],
        )? == 1)
    }

    /// Every history entry, oldest first.
    pub fn history(&self) -> Result<Vec<HistoryRecord>, StorageError> {
        let conn = self.conn();
        let mut statement =
            conn.prepare("SELECT id, scanned_at, entry_json FROM history ORDER BY scanned_at, id")?;
        let rows = statement.query_map([], |row| {
            Ok(HistoryRecord {
                id: row.get(0)?,
                scanned_at: row.get(1)?,
                entry_json: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn delete_history_entry(&self, id: i64) -> Result<bool, StorageError> {
        Ok(self
            .conn()
            .execute("DELETE FROM history WHERE id = ?1", params![id])?
            == 1)
    }

    pub fn clear_history(&self) -> Result<usize, StorageError> {
        Ok(self.conn().execute("DELETE FROM history", [])?)
    }

    /// Deletes history entries older than `before` (retention). Returns how many.
    pub fn prune_history(&self, before: i64) -> Result<usize, StorageError> {
        Ok(self
            .conn()
            .execute("DELETE FROM history WHERE scanned_at < ?1", params![before])?)
    }

    /// Results saved by versions before the history existed (full results, one per scan), for
    /// the app to convert. Empty once [`Database::drop_legacy_scans`] ran.
    pub fn legacy_scans(&self) -> Result<Vec<(i64, String)>, StorageError> {
        let conn = self.conn();
        let exists: i64 = conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'scans'",
            [],
            |row| row.get(0),
        )?;
        if exists == 0 {
            return Ok(Vec::new());
        }
        let mut statement =
            conn.prepare("SELECT scanned_at, result_json FROM scans ORDER BY scanned_at, id")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Deletes the old full results for good (overwritten: `secure_delete` is on).
    pub fn drop_legacy_scans(&self) -> Result<(), StorageError> {
        self.conn().execute_batch("DROP TABLE IF EXISTS scans")?;
        Ok(())
    }

    // ----- Provider cache -----

    pub fn cache_get(&self, key: &str) -> Result<Option<CacheRecord>, StorageError> {
        Ok(self
            .conn()
            .query_row(
                "SELECT key, provider, value_json, stored_at, expires_at
                 FROM provider_cache WHERE key = ?1",
                params![key],
                |row| {
                    Ok(CacheRecord {
                        key: row.get(0)?,
                        provider: row.get(1)?,
                        value_json: row.get(2)?,
                        stored_at: row.get(3)?,
                        expires_at: row.get(4)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn cache_put(&self, record: &CacheRecord) -> Result<(), StorageError> {
        self.conn().execute(
            "INSERT INTO provider_cache (key, provider, value_json, stored_at, expires_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(key) DO UPDATE SET provider = excluded.provider,
                 value_json = excluded.value_json, stored_at = excluded.stored_at,
                 expires_at = excluded.expires_at",
            params![
                record.key,
                record.provider,
                record.value_json,
                record.stored_at,
                record.expires_at
            ],
        )?;
        Ok(())
    }

    pub fn cache_remove(&self, key: &str) -> Result<(), StorageError> {
        self.conn()
            .execute("DELETE FROM provider_cache WHERE key = ?1", params![key])?;
        Ok(())
    }

    pub fn cache_clear(&self) -> Result<(), StorageError> {
        self.conn().execute("DELETE FROM provider_cache", [])?;
        Ok(())
    }

    /// Deletes saved lookups fetched before `stored_before` (retention). Returns how many.
    pub fn cache_prune(&self, stored_before: i64) -> Result<usize, StorageError> {
        Ok(self.conn().execute(
            "DELETE FROM provider_cache WHERE stored_at < ?1",
            params![stored_before],
        )?)
    }

    // ----- Action plan -----

    /// Keys of the action plan steps marked resolved. Never used for the score.
    pub fn resolved_steps(&self) -> Result<Vec<String>, StorageError> {
        self.list("SELECT step_key FROM plan_resolved ORDER BY step_key")
    }

    /// Marks a step resolved (or not). Keys are opaque step ids, never personal data.
    pub fn set_step_resolved(
        &self,
        step_key: &str,
        resolved: bool,
        now: i64,
    ) -> Result<(), StorageError> {
        if resolved {
            self.conn().execute(
                "INSERT OR REPLACE INTO plan_resolved (step_key, resolved_at) VALUES (?1, ?2)",
                params![step_key, now],
            )?;
        } else {
            self.conn().execute(
                "DELETE FROM plan_resolved WHERE step_key = ?1",
                params![step_key],
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::db::{DB_FILE, Database};
    use crate::secrets::MemorySecretStore;

    use super::CacheRecord;

    fn db() -> (tempfile::TempDir, Database) {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open_in_dir(dir.path(), &MemorySecretStore::new()).unwrap();
        (dir, db)
    }

    #[test]
    fn profile_round_trip() {
        let (_dir, db) = db();
        assert!(db.add_email("jane@example.com", 1).unwrap());
        assert!(db.add_email("alex@example.org", 2).unwrap());
        assert!(
            !db.add_email("jane@example.com", 3).unwrap(),
            "duplicates are ignored"
        );
        assert_eq!(
            db.emails().unwrap(),
            vec!["jane@example.com", "alex@example.org"]
        );
        assert!(db.remove_email("jane@example.com").unwrap());
        assert!(!db.remove_email("jane@example.com").unwrap());
        assert_eq!(db.emails().unwrap(), vec!["alex@example.org"]);

        assert!(db.add_username("sample_user", 1).unwrap());
        assert_eq!(db.usernames().unwrap(), vec!["sample_user"]);
        assert!(db.remove_username("sample_user").unwrap());
        assert!(db.usernames().unwrap().is_empty());
    }

    #[test]
    fn latest_result_is_one_row_and_history_grows() {
        let (_dir, db) = db();
        assert_eq!(db.latest_result().unwrap(), None);
        db.set_latest_result("{\"a\":1}").unwrap();
        db.set_latest_result("{\"a\":2}").unwrap();
        assert_eq!(db.latest_result().unwrap().as_deref(), Some("{\"a\":2}"));
        let rows: i64 = db
            .conn()
            .query_row("SELECT count(*) FROM latest_result", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 1, "only the latest full result is kept");

        let first = db.add_history(100, "{\"score\":20}").unwrap();
        db.add_history(300, "{\"score\":82}").unwrap();
        db.add_history(200, "{\"score\":50}").unwrap();
        let scores: Vec<String> = db
            .history()
            .unwrap()
            .into_iter()
            .map(|h| h.entry_json)
            .collect();
        assert_eq!(
            scores,
            ["{\"score\":20}", "{\"score\":50}", "{\"score\":82}"],
            "oldest first"
        );

        assert!(db.replace_latest_history("{\"score\":70}").unwrap());
        assert_eq!(db.history().unwrap()[2].entry_json, "{\"score\":70}");
        assert!(db.delete_history_entry(first).unwrap());
        assert!(!db.delete_history_entry(first).unwrap());
        assert_eq!(db.history().unwrap().len(), 2);
        assert_eq!(db.clear_history().unwrap(), 2);
        assert!(!db.replace_latest_history("{}").unwrap());
    }

    #[test]
    fn retention_deletes_old_history_and_old_lookups() {
        let (_dir, db) = db();
        db.add_history(100, "{}").unwrap();
        db.add_history(200, "{}").unwrap();
        assert_eq!(
            db.prune_history(200).unwrap(),
            1,
            "strictly older than the cutoff"
        );
        assert_eq!(db.history().unwrap()[0].scanned_at, 200);

        let record = |key: &str, stored_at| CacheRecord {
            key: key.into(),
            provider: "xposedornot".into(),
            value_json: "[]".into(),
            stored_at,
            expires_at: stored_at + 10,
        };
        db.cache_put(&record("old", 100)).unwrap();
        db.cache_put(&record("new", 500)).unwrap();
        assert_eq!(db.cache_prune(500).unwrap(), 1);
        assert_eq!(db.cache_get("old").unwrap(), None);
        assert!(db.cache_get("new").unwrap().is_some());
    }

    #[test]
    fn old_full_results_are_handed_over_then_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DB_FILE);
        {
            // A version 3 database with two saved scans.
            let db = Database::open(&path, &[4; 32]).unwrap();
            db.conn()
                .execute_batch(
                    "DROP TABLE latest_result; DROP TABLE history; DROP TABLE profile_phones;
                     DROP TABLE traffic_days; DROP TABLE traffic_known;
                     INSERT INTO scans (scanned_at, score, level, weights_version, result_json)
                         VALUES (100, 20, 'low', 3, '{\"n\":1}'), (200, 82, 'high', 3, '{\"n\":2}');
                     PRAGMA user_version = 3;",
                )
                .unwrap();
        }
        let db = Database::open(&path, &[4; 32]).unwrap();
        assert_eq!(db.latest_result().unwrap().as_deref(), Some("{\"n\":2}"));
        assert_eq!(
            db.legacy_scans().unwrap(),
            vec![(100, "{\"n\":1}".to_owned()), (200, "{\"n\":2}".to_owned())]
        );
        db.drop_legacy_scans().unwrap();
        assert!(db.legacy_scans().unwrap().is_empty());
        db.drop_legacy_scans().unwrap();
    }
    #[test]
    fn cache_round_trip() {
        let (_dir, db) = db();
        let record = CacheRecord {
            key: "ab".repeat(32),
            provider: "xposedornot".into(),
            value_json: "[]".into(),
            stored_at: 10,
            expires_at: 20,
        };
        db.cache_put(&record).unwrap();
        assert_eq!(db.cache_get(&record.key).unwrap(), Some(record.clone()));
        let newer = CacheRecord {
            stored_at: 30,
            expires_at: 40,
            ..record.clone()
        };
        db.cache_put(&newer).unwrap();
        assert_eq!(db.cache_get(&record.key).unwrap(), Some(newer));
        db.cache_remove(&record.key).unwrap();
        assert_eq!(db.cache_get(&record.key).unwrap(), None);
        db.cache_put(&record).unwrap();
        db.cache_clear().unwrap();
        assert_eq!(db.cache_get(&record.key).unwrap(), None);
    }

    #[test]
    fn resolving_a_step_leaves_the_score_unchanged() {
        let (_dir, db) = db();
        db.set_latest_result("{\"score\":82}").unwrap();
        db.add_history(100, "{\"score\":82}").unwrap();
        let before = (db.latest_result().unwrap(), db.history().unwrap());

        db.set_step_resolved("password:leaked", true, 200).unwrap();
        db.set_step_resolved("breach:ExampleShop", true, 201)
            .unwrap();
        assert_eq!(
            db.resolved_steps().unwrap(),
            vec!["breach:ExampleShop", "password:leaked"]
        );
        let after = (db.latest_result().unwrap(), db.history().unwrap());
        assert_eq!(
            after, before,
            "the saved result, its score and the history are untouched"
        );

        db.set_step_resolved("password:leaked", false, 300).unwrap();
        assert_eq!(db.resolved_steps().unwrap(), vec!["breach:ExampleShop"]);
        db.set_step_resolved("breach:ExampleShop", true, 400)
            .unwrap();
        assert_eq!(
            db.resolved_steps().unwrap().len(),
            1,
            "marking twice is harmless"
        );
        assert_eq!((db.latest_result().unwrap(), db.history().unwrap()), before);
    }

    #[test]
    fn profile_emails_are_encrypted_on_disk() {
        let (dir, db) = db();
        db.add_email("fake.marker.person@example.com", 1).unwrap();
        drop(db);
        let bytes = std::fs::read(dir.path().join(DB_FILE)).unwrap();
        let marker = b"fake.marker.person";
        assert!(!bytes.windows(marker.len()).any(|w| w == marker));
    }

    #[test]
    fn profile_phones_are_encrypted_on_disk_and_removable() {
        let (dir, db) = db();
        assert!(db.add_phone("+15145550123", true, 1).unwrap());
        assert!(
            !db.add_phone("+15145550123", false, 2).unwrap(),
            "no duplicates"
        );
        let entries = db.phone_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            (entries[0].1.as_str(), entries[0].2),
            ("+15145550123", true)
        );
        assert!(db.add_phone("+33612345678", false, 3).unwrap());
        assert!(db.remove_phone_by_id(entries[0].0).unwrap());
        assert_eq!(db.phone_entries().unwrap().len(), 1);
        drop(db);
        let bytes = std::fs::read(dir.path().join(DB_FILE)).unwrap();
        let marker = b"33612345678";
        assert!(!bytes.windows(marker.len()).any(|w| w == marker));
    }

    #[test]
    fn version_1_databases_are_migrated() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(DB_FILE);
        {
            let db = Database::open(&path, &[4; 32]).unwrap();
            db.conn()
                .execute_batch(
                    "DROP TABLE profile_emails; DROP TABLE profile_usernames;
                     DROP TABLE scans; DROP TABLE provider_cache; DROP TABLE plan_resolved;
                     DROP TABLE latest_result; DROP TABLE history; DROP TABLE profile_phones;
                     DROP TABLE traffic_days; DROP TABLE traffic_known;
                     PRAGMA user_version = 1;",
                )
                .unwrap();
        }
        let db = Database::open(&path, &[4; 32]).unwrap();
        assert!(db.emails().unwrap().is_empty());
        let version: i64 = db
            .conn()
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, 6);
        assert!(db.phone_entries().unwrap().is_empty());
        assert!(db.traffic_days().unwrap().is_empty());
    }

    #[test]
    fn traffic_opt_ins_are_encrypted_on_disk_pruned_and_cleared() {
        let (dir, db) = db();
        db.put_traffic_day("2026-12-01", "a", "{}").unwrap();
        db.add_traffic_known("a").unwrap();
        assert_eq!(db.clear_traffic_days().unwrap(), 1);
        assert_eq!(db.clear_traffic_known().unwrap(), 1);
        db.put_traffic_day("2026-12-01", "fakemarkerprog", "{}")
            .unwrap();
        db.put_traffic_day("2026-12-05", "fakemarkerprog", "{\"n\":1}")
            .unwrap();
        db.add_traffic_known("fakemarkerknown").unwrap();
        db.add_traffic_known("fakemarkerknown").unwrap();
        assert_eq!(
            db.traffic_known().unwrap(),
            vec!["fakemarkerknown".to_owned()]
        );
        assert_eq!(
            db.traffic_day("2026-12-05", "fakemarkerprog")
                .unwrap()
                .as_deref(),
            Some("{\"n\":1}")
        );
        assert_eq!(db.prune_traffic_days("2026-12-03").unwrap(), 1);
        assert_eq!(db.traffic_days().unwrap()[0].0, "2026-12-05");
        drop(db);
        let bytes = std::fs::read(dir.path().join(DB_FILE)).unwrap();
        for marker in [&b"fakemarkerprog"[..], b"fakemarkerknown"] {
            assert!(!bytes.windows(marker.len()).any(|w| w == marker));
        }
    }
}
