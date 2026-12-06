//! Traffic opt-ins (both off by default): a daily summary per program, kept a chosen number
//! of days, and the names of programs seen on the internet. Encrypted in the database, never
//! in exports, history, the PDF or logs; removed by "Delete all my data".

use std::collections::BTreeSet;

use vestige_core::traffic::{DayProgram, SavedDay};
use vestige_storage::{Database, SettingKey, StorageError};

/// The choices offered for keeping daily summaries; anything else reads as off.
pub const KEEP_CHOICES: [u32; 3] = [7, 30, 90];

/// Days daily summaries are kept; 0 = off.
pub fn keep_days(db: &Database) -> u32 {
    db.setting(SettingKey::TrafficKeepDays)
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok())
        .filter(|d| KEEP_CHOICES.contains(d))
        .unwrap_or(0)
}

/// Whether program names are remembered.
pub fn remembers(db: &Database) -> bool {
    crate::profile::flag(db, SettingKey::TrafficRemember)
}

/// Turns daily summaries on (7, 30 or 90 days) or off (0). Off deletes every saved day; a
/// shorter choice deletes the days it no longer keeps.
pub fn set_keep_days(db: &Database, days: u32, today: &str) -> Result<(), StorageError> {
    let days = if KEEP_CHOICES.contains(&days) {
        days
    } else {
        0
    };
    db.set_setting(SettingKey::TrafficKeepDays, &days.to_string())?;
    if days == 0 {
        db.clear_traffic_days()?;
    } else {
        prune(db, today)?;
    }
    Ok(())
}

/// Turns the program-name memory on or off. Off deletes the names.
pub fn set_remember(db: &Database, on: bool) -> Result<(), StorageError> {
    db.set_setting(SettingKey::TrafficRemember, &on.to_string())?;
    if !on {
        db.clear_traffic_known()?;
    }
    Ok(())
}

/// Deletes the days older than the kept window (`today` is `YYYY-MM-DD`); all of them when off.
pub fn prune(db: &Database, today: &str) -> Result<usize, StorageError> {
    match keep_days(db) {
        0 => db.clear_traffic_days(),
        days => db.prune_traffic_days(&crate::clock::day_before(today, days - 1)),
    }
}

/// Adds one watch to today's summary (only while the opt-in is on).
pub fn save_day(db: &Database, today: &str, programs: &[DayProgram]) -> Result<(), StorageError> {
    if keep_days(db) == 0 {
        return Ok(());
    }
    for program in programs {
        let merged = match db.traffic_day(today, &program.program)? {
            Some(json) => match serde_json::from_str::<DayProgram>(&json) {
                Ok(saved) => saved.merged(program),
                Err(_) => program.clone(),
            },
            None => program.clone(),
        };
        let json = serde_json::to_string(&merged).map_err(|e| StorageError::Sql(e.to_string()))?;
        db.put_traffic_day(today, &program.program, &json)?;
    }
    prune(db, today).map(|_| ())
}

/// Every saved day, newest first.
pub fn saved_days(db: &Database) -> Result<Vec<SavedDay>, StorageError> {
    let mut days: Vec<SavedDay> = Vec::new();
    for (day, json) in db.traffic_days()? {
        let Ok(program) = serde_json::from_str::<DayProgram>(&json) else {
            continue;
        };
        match days.last_mut() {
            Some(last) if last.day == day => last.programs.push(program),
            _ => days.push(SavedDay {
                day,
                programs: vec![program],
            }),
        }
    }
    Ok(days)
}

/// Remembered program names (empty when the opt-in is off).
pub fn known(db: &Database) -> Result<Option<BTreeSet<String>>, StorageError> {
    if !remembers(db) {
        return Ok(None);
    }
    Ok(Some(db.traffic_known()?.into_iter().collect()))
}

/// Remembers these program names (only while the opt-in is on).
pub fn remember(db: &Database, names: &BTreeSet<String>) -> Result<(), StorageError> {
    if !remembers(db) {
        return Ok(());
    }
    for name in names {
        db.add_traffic_known(name)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use vestige_storage::secrets::MemorySecretStore;

    use super::*;

    fn program(name: &str, connections: u64) -> DayProgram {
        DayProgram {
            program: name.into(),
            sent: Some(10),
            received: None,
            new_connections: connections,
            servers: 2,
            countries: Vec::new(),
        }
    }

    #[test]
    fn off_by_default_saves_nothing_and_turning_off_deletes() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open_in_dir(dir.path(), &MemorySecretStore::new()).unwrap();
        assert_eq!((keep_days(&db), remembers(&db)), (0, false));
        save_day(&db, "2026-12-06", &[program("demo", 1)]).unwrap();
        remember(&db, &BTreeSet::from(["demo".to_owned()])).unwrap();
        assert!(saved_days(&db).unwrap().is_empty());
        assert_eq!(known(&db).unwrap(), None);

        set_keep_days(&db, 7, "2026-12-06").unwrap();
        set_remember(&db, true).unwrap();
        save_day(&db, "2026-11-29", &[program("demo", 1)]).unwrap();
        save_day(&db, "2026-11-30", &[program("demo", 1)]).unwrap();
        save_day(
            &db,
            "2026-12-06",
            &[program("demo", 1), program("other", 4)],
        )
        .unwrap();
        save_day(&db, "2026-12-06", &[program("demo", 2)]).unwrap();
        remember(&db, &BTreeSet::from(["demo".to_owned()])).unwrap();
        let days = saved_days(&db).unwrap();
        // Seven days kept: 2026-11-30 to 2026-12-06; 2026-11-29 deleted.
        assert_eq!(
            days.iter().map(|d| d.day.as_str()).collect::<Vec<_>>(),
            ["2026-12-06", "2026-11-30"]
        );
        let demo = days[0]
            .programs
            .iter()
            .find(|p| p.program == "demo")
            .unwrap();
        assert_eq!((demo.new_connections, demo.sent), (3, Some(20)));
        assert_eq!(known(&db).unwrap().unwrap().len(), 1);

        set_keep_days(&db, 0, "2026-12-06").unwrap();
        set_remember(&db, false).unwrap();
        assert!(db.traffic_days().unwrap().is_empty());
        assert!(db.traffic_known().unwrap().is_empty());
    }
}
