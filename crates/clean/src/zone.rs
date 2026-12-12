//! Windows' "Mark of the Web": a file downloaded with a browser carries a hidden
//! `Zone.Identifier` stream (`ZoneId`, and often `HostUrl` and `ReferrerUrl`, the web addresses
//! it came from). Vestige shows the addresses; the clean copy keeps only `ZoneId`, so Windows
//! and Office still warn before opening it, without saying where it came from.
//!
//! The one platform interface for this feature: Windows reads the NTFS stream with std
//! (`file:Zone.Identifier`); other systems have no such mark in the file, so `read` is `None`.

use std::path::Path;

use vestige_core::clean::{Action, Finding, Group};

use crate::push;

/// The parts of the mark Vestige uses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Zone {
    pub(crate) zone_id: Option<String>,
    /// Every other `key=value` line (addresses included).
    pub(crate) others: Vec<(String, String)>,
}

// Windows only (the mark is an NTFS stream); tests check it everywhere.
#[cfg(any(windows, test))]
pub(crate) fn parse(text: &str) -> Zone {
    let mut zone = Zone::default();
    for line in text.lines().map(str::trim) {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.eq_ignore_ascii_case("ZoneId") {
            zone.zone_id = Some(value.trim().to_owned());
        } else if zone.others.len() < 50 {
            zone.others
                .push((key.trim().to_owned(), value.trim().to_owned()));
        }
    }
    zone
}

/// What the mark reveals: the addresses (removed in the copy) and the zone (kept).
pub(crate) fn findings(zone: &Zone, out: &mut Vec<Finding>) {
    for (key, value) in &zone.others {
        push(
            out,
            Group::Download,
            key,
            value,
            "Zone.Identifier",
            Action::Remove,
        );
    }
    if let Some(id) = &zone.zone_id {
        push(
            out,
            Group::Download,
            "ZoneId",
            id,
            "Zone.Identifier",
            Action::Keep,
        );
    }
}

/// The stream written on the copy: the zone alone.
#[cfg(any(windows, test))]
pub(crate) fn zone_only(zone: &Zone) -> Option<String> {
    let id = zone.zone_id.as_deref()?;
    // Only a number is a valid zone; anything else is not copied.
    id.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| format!("[ZoneTransfer]\r\nZoneId={id}\r\n"))
}

#[cfg(windows)]
fn stream(path: &Path) -> std::path::PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(":Zone.Identifier");
    s.into()
}

/// Reads the mark of a file, if it has one.
#[cfg(windows)]
pub(crate) fn read(path: &Path) -> Option<Zone> {
    let text = std::fs::read(stream(path)).ok()?;
    if text.len() > 64 * 1024 {
        return None;
    }
    Some(parse(&String::from_utf8_lossy(&text)))
}

#[cfg(not(windows))]
pub(crate) fn read(_path: &Path) -> Option<Zone> {
    None
}

/// Gives the copy the zone (only), so Windows still treats it as from the internet.
#[cfg(windows)]
pub(crate) fn write_zone_only(path: &Path, zone: &Zone) {
    if let Some(text) = zone_only(zone) {
        let _ = std::fs::write(stream(path), text);
    }
}

#[cfg(not(windows))]
pub(crate) fn write_zone_only(_path: &Path, _zone: &Zone) {}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://example.com/page\r\nHostUrl=https://download.example.com/file.jpg\r\n";

    #[test]
    fn keeps_the_zone_and_drops_the_addresses() {
        let zone = parse(SAMPLE);
        assert_eq!(zone.zone_id.as_deref(), Some("3"));
        let mut out = Vec::new();
        findings(&zone, &mut out);
        let removed: Vec<&str> = out
            .iter()
            .filter(|f| f.action == Action::Remove)
            .map(|f| f.field.as_str())
            .collect();
        assert_eq!(removed, ["ReferrerUrl", "HostUrl"]);
        let copy = zone_only(&zone).unwrap_or_default();
        assert_eq!(copy, "[ZoneTransfer]\r\nZoneId=3\r\n");
        assert!(!copy.contains("example.com"));
        assert_eq!(zone_only(&parse("ZoneId=3; rm")), None);
    }
}
