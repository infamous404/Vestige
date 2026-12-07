//! Clean a file (`docs/design/metadata.md`): the findings model shared by the reader
//! (`vestige-clean`), the window and the tests. Pure data, no I/O.

use serde::{Deserialize, Serialize};

/// What kind of personal detail a finding is, in plain words (one sentence per group in Simple).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// GPS position, place names.
    Place,
    /// Dates and times.
    Dates,
    /// Camera, phone, lens, serial numbers.
    Device,
    /// Names: author, last saved by, comment authors, owner.
    People,
    /// Programs and edit history.
    Software,
    /// A small hidden copy of the image.
    Thumbnail,
    /// Comments, descriptions, keywords.
    Comments,
    /// Tracked changes (shown, not removed).
    Changes,
    /// Older versions kept inside the file (PDF incremental updates).
    Versions,
    /// Other hidden content: embedded files, scripts, forms, unknown extras.
    Extras,
    /// Windows' "downloaded from" mark.
    Download,
    /// Colour profile (kept so colours stay right).
    Colour,
}

impl Group {
    pub const ALL: [Self; 12] = [
        Self::Place,
        Self::Dates,
        Self::Device,
        Self::People,
        Self::Software,
        Self::Thumbnail,
        Self::Comments,
        Self::Changes,
        Self::Versions,
        Self::Extras,
        Self::Download,
        Self::Colour,
    ];

    /// Text id of the group's name (Advanced table).
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::Place => "clean-name-place",
            Self::Dates => "clean-name-dates",
            Self::Device => "clean-name-device",
            Self::People => "clean-name-people",
            Self::Software => "clean-name-software",
            Self::Thumbnail => "clean-name-thumbnail",
            Self::Comments => "clean-name-comments",
            Self::Changes => "clean-name-changes",
            Self::Versions => "clean-name-versions",
            Self::Extras => "clean-name-extras",
            Self::Download => "clean-name-download",
            Self::Colour => "clean-name-colour",
        }
    }
}

/// What cleaning does with a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Removed from the clean copy.
    Remove,
    /// Kept on purpose (colour profile, the "downloaded from the internet" mark).
    Keep,
    /// Shown only: removing it would change the document (tracked changes, attachments...).
    Report,
}

/// One detail found in a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub group: Group,
    /// Raw field name (`GPSLatitude`, `dc:creator`, `/Author`...), shown in Advanced.
    pub field: String,
    /// Value as text, capped and without control characters.
    pub value: String,
    /// Where it sits (`Exif`, `XMP`, `thumbnail Exif`, `docProps/core.xml`...).
    pub location: String,
    pub action: Action,
}

/// The file types Vestige reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Jpeg,
    Png,
    Webp,
    Pdf,
    Docx,
    Xlsx,
    Pptx,
    Odt,
    Ods,
    Odp,
    Heic,
    Mp4,
    Mov,
}

impl Format {
    /// Short name shown next to the file.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Jpeg => "JPEG",
            Self::Png => "PNG",
            Self::Webp => "WebP",
            Self::Pdf => "PDF",
            Self::Docx => "Word (docx)",
            Self::Xlsx => "Excel (xlsx)",
            Self::Pptx => "PowerPoint (pptx)",
            Self::Odt => "OpenDocument (odt)",
            Self::Ods => "OpenDocument (ods)",
            Self::Odp => "OpenDocument (odp)",
            Self::Heic => "HEIC",
            Self::Mp4 => "MP4",
            Self::Mov => "MOV (QuickTime)",
        }
    }

    /// Photos (the "where it was taken" wording) versus documents.
    #[must_use]
    pub fn is_image(self) -> bool {
        matches!(self, Self::Jpeg | Self::Png | Self::Webp | Self::Heic)
    }

    /// Videos (the "where it was filmed" wording).
    #[must_use]
    pub fn is_video(self) -> bool {
        matches!(self, Self::Mp4 | Self::Mov)
    }
}

/// Why a file could not be read or cleaned (codes only: the window translates them).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum CleanProblem {
    #[error("unsupported")]
    Unsupported,
    #[error("too big")]
    TooBig,
    #[error("unreadable")]
    Unreadable,
    /// The file is gone (moved or deleted since it was picked).
    #[error("not found")]
    NotFound,
    #[error("encrypted")]
    Encrypted,
    #[error("not writable")]
    NotWritable,
    /// The copy still had something removable when read again: it was deleted.
    #[error("not clean")]
    NotClean,
}

impl CleanProblem {
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::Unsupported => "clean-unsupported",
            Self::TooBig => "clean-too-big",
            Self::Unreadable => "clean-unreadable",
            Self::NotFound => "clean-not-found",
            Self::Encrypted => "clean-encrypted",
            Self::NotWritable => "clean-not-writable",
            Self::NotClean => "clean-failed",
        }
    }
}

/// The groups present, in display order, with how many findings each has.
#[must_use]
pub fn groups(findings: &[Finding]) -> Vec<(Group, usize)> {
    Group::ALL
        .into_iter()
        .filter_map(|g| {
            let n = findings.iter().filter(|f| f.group == g).count();
            (n > 0).then_some((g, n))
        })
        .collect()
}

/// True when nothing removable is left (what a clean copy must show when read again).
#[must_use]
pub fn is_clean(findings: &[Finding]) -> bool {
    findings.iter().all(|f| f.action != Action::Remove)
}

/// Makes a value safe to show: control characters removed, at most `max` characters.
#[must_use]
pub fn display_value(raw: &str, max: usize) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.chars().count() > max {
        let mut s: String = trimmed.chars().take(max).collect();
        s.push('…');
        s
    } else {
        trimmed.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(group: Group, action: Action) -> Finding {
        Finding {
            group,
            field: "x".into(),
            value: "y".into(),
            location: "z".into(),
            action,
        }
    }

    #[test]
    fn groups_and_cleanliness() {
        let list = [
            f(Group::Place, Action::Remove),
            f(Group::Place, Action::Remove),
            f(Group::Colour, Action::Keep),
        ];
        assert_eq!(groups(&list), [(Group::Place, 2), (Group::Colour, 1)]);
        assert!(!is_clean(&list));
        assert!(is_clean(&list[2..]));
    }

    #[test]
    fn values_are_capped_and_plain() {
        assert_eq!(display_value("a\u{0}b\nc", 10), "a b c");
        assert_eq!(display_value("abcdef", 3), "abc…");
    }
}
