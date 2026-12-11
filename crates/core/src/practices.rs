//! Best-practices page: the model of one entry and the rules every entry must follow.
//!
//! Entries live in a data file the owner edits by hand (`crates/practices/best-practices.yaml`,
//! see `docs/best-practices-editing.md`). This module has no I/O: [`validate`] checks entries
//! that the loader has already read, so the test, the `cargo xtask check-practices` command and
//! the app apply the same rules.

use serde::{Deserialize, Serialize};

use crate::connections::Localized;

/// Sections of the page, in the order they are shown. A section with no entries is hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PracticeCategory {
    /// Password managers, two-step verification apps.
    Accounts,
    Browser,
    MessagingEmail,
    /// File sync, cloud storage, photos, file sharing.
    CloudFiles,
    /// Office suites, notes, image, video and sound editing.
    OfficeCreative,
    /// Players, media servers, video front-ends.
    MusicMedia,
    /// Android, phone operating systems, app stores, parental controls.
    PhoneFamily,
    Tv,
    /// VPN, DNS, network-wide blocking.
    Network,
    /// Disk encryption, cleaning, backups.
    Devices,
    /// Debloat and OS privacy (Windows, Android, TV). Shown with warnings first.
    Debloat,
    CheckingTools,
    /// Official privacy regulators and rights pages, each labelled with its region.
    Rights,
    Learning,
}

impl PracticeCategory {
    pub const ALL: [Self; 14] = [
        Self::Accounts,
        Self::Browser,
        Self::MessagingEmail,
        Self::CloudFiles,
        Self::OfficeCreative,
        Self::MusicMedia,
        Self::PhoneFamily,
        Self::Tv,
        Self::Network,
        Self::Devices,
        Self::Debloat,
        Self::CheckingTools,
        Self::Rights,
        Self::Learning,
    ];

    /// Fluent message id of the section title.
    #[must_use]
    pub fn title_id(self) -> &'static str {
        match self {
            Self::Accounts => "bp-cat-accounts",
            Self::Browser => "bp-cat-browser",
            Self::MessagingEmail => "bp-cat-messaging-email",
            Self::CloudFiles => "bp-cat-cloud-files",
            Self::OfficeCreative => "bp-cat-office-creative",
            Self::MusicMedia => "bp-cat-music-media",
            Self::PhoneFamily => "bp-cat-phone-family",
            Self::Tv => "bp-cat-tv",
            Self::Network => "bp-cat-network",
            Self::Devices => "bp-cat-devices",
            Self::Debloat => "bp-cat-debloat",
            Self::CheckingTools => "bp-cat-checking-tools",
            Self::Rights => "bp-cat-rights",
            Self::Learning => "bp-cat-learning",
        }
    }
}

/// Where a tool runs. `Web`: in a web browser (a site or a browser extension).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Platform {
    Windows,
    Macos,
    Linux,
    Android,
    Ios,
    Tv,
    Web,
}

impl Platform {
    pub const ALL: [Self; 7] = [
        Self::Windows,
        Self::Macos,
        Self::Linux,
        Self::Android,
        Self::Ios,
        Self::Tv,
        Self::Web,
    ];

    /// Fluent message id of the platform's name.
    #[must_use]
    pub fn title_id(self) -> &'static str {
        match self {
            Self::Windows => "bp-platform-windows",
            Self::Macos => "bp-platform-macos",
            Self::Linux => "bp-platform-linux",
            Self::Android => "bp-platform-android",
            Self::Ios => "bp-platform-ios",
            Self::Tv => "bp-platform-tv",
            Self::Web => "bp-platform-web",
        }
    }
}

/// Whether the thing an entry points to is open source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OpenSource {
    Yes,
    /// Some parts are, some are not (the licence field says which).
    Partly,
    No,
    /// An official site, a guide or a service where the question does not apply.
    NotApplicable,
}

/// One entry of the best-practices page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Practice {
    /// Stable id, lower case with dashes (`keepassxc`).
    pub id: String,
    pub category: PracticeCategory,
    pub name: String,
    /// What it is for, one or two sentences.
    pub purpose: Localized,
    /// Licence as written by the project (`GPL-3.0`), or what applies to a service or site.
    pub licence: String,
    pub open_source: OpenSource,
    /// Who maintains it and the latest release or update seen, with its date.
    pub maintenance: Localized,
    /// Public audits or certifications, or plainly "none found".
    pub audit: Localized,
    /// Shown before anything else when present (risks, what is shared).
    #[serde(default)]
    pub warning: Option<Localized>,
    /// `changes_device: true`: it changes the system (needs ADB, root or administrator rights,
    /// or replaces the operating system). The page then shows "This changes your device; make
    /// a backup first." Required for every debloat entry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub changes_device: bool,
    /// Where it runs. Empty for guides and official sites.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub platforms: Vec<Platform>,
    /// Well-known products it can replace, as their makers write them ("Google Photos").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaces: Vec<String>,
    /// `YYYY-MM-DD`: the latest release or change seen when the entry was checked.
    #[serde(default)]
    pub last_activity: Option<String>,
    /// For official sources: the country or region they cover ("European Union"). Required for
    /// the rights section.
    #[serde(default)]
    pub region: Option<Localized>,
    /// The page the link opens (English, or the only language).
    pub url: String,
    /// The French page, when there is one.
    #[serde(default)]
    pub url_fr: Option<String>,
    /// The official page(s) read to check the facts above.
    pub source: Vec<String>,
    /// `YYYY-MM-DD`: the day the source was read.
    pub last_verified: String,
    /// `draft: true`: written for the owner's review and **not shown in the app** until the line
    /// is removed. Drafts follow every rule like other entries.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub draft: bool,
}

/// Query parameters that track people; links must not carry them.
const TRACKING: [&str; 9] = [
    "utm_", "fbclid", "gclid", "mc_eid", "mc_cid", "msclkid", "igshid", "ref_src", "_hsenc",
];

/// A link Vestige may open: `https://`, a host, no user name, no tracking parameter, only
/// characters allowed in a URL.
#[must_use]
pub fn is_safe_link(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let lower = url.to_ascii_lowercase();
    !host.is_empty()
        && !host.contains('@')
        && host.contains('.')
        && url.len() <= 300
        && url
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._~:/?#[]!$&'()*+,;=%".contains(c))
        && !TRACKING.iter().any(|t| lower.contains(t))
}

/// The host of a link, for the "this leaves Vestige" notice.
#[must_use]
pub fn link_host(url: &str) -> &str {
    url.strip_prefix("https://")
        .and_then(|r| r.split(['/', '?', '#']).next())
        .unwrap_or_default()
}

fn valid_date(d: &str) -> bool {
    let b = d.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn text_problems(id: &str, field: &str, t: &Localized, out: &mut Vec<String>) {
    if t.en.trim().is_empty() || t.fr.trim().is_empty() {
        out.push(format!("{id}: {field} needs both en and fr"));
    }
    if t.fr.contains('\'') {
        out.push(format!(
            "{id}: {field} (fr) uses typographic apostrophes (’)"
        ));
    }
    // Never "best" without written criteria: the page has one "how we choose" box instead.
    for (lang, text) in [("en", &t.en), ("fr", &t.fr)] {
        let lower = text.to_lowercase();
        if lower.contains("best ") || lower.contains("meilleur") {
            out.push(format!(
                "{id}: {field} ({lang}) must not say best / meilleur"
            ));
        }
    }
}

/// Problems with the entries, one line each. Empty when they are fine.
#[must_use]
pub fn validate(entries: &[Practice]) -> Vec<String> {
    let mut out = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    for p in entries {
        let id = p.id.as_str();
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            out.push(format!(
                "{id:?}: id must be lower case letters, digits and dashes"
            ));
        }
        if !ids.insert(id.to_owned()) {
            out.push(format!("{id}: duplicate id"));
        }
        if p.name.trim().is_empty() {
            out.push(format!("{id}: name is empty"));
        }
        if p.licence.trim().is_empty() {
            out.push(format!("{id}: licence is empty"));
        }
        text_problems(id, "purpose", &p.purpose, &mut out);
        text_problems(id, "maintenance", &p.maintenance, &mut out);
        text_problems(id, "audit", &p.audit, &mut out);
        if let Some(w) = &p.warning {
            text_problems(id, "warning", w, &mut out);
        }
        for (field, url) in [("url", Some(&p.url)), ("url_fr", p.url_fr.as_ref())] {
            if let Some(url) = url
                && !is_safe_link(url)
            {
                out.push(format!(
                    "{id}: {field} must be an https link without tracking parameters"
                ));
            }
        }
        if p.source.is_empty() {
            out.push(format!("{id}: at least one source page is required"));
        }
        for s in &p.source {
            if !is_safe_link(s) {
                out.push(format!("{id}: source {s:?} must be an https link"));
            }
        }
        if !valid_date(&p.last_verified) {
            out.push(format!("{id}: last_verified must be YYYY-MM-DD"));
        }
        if let Some(day) = &p.last_activity
            && (!valid_date(day) || day.as_str() > p.last_verified.as_str())
        {
            out.push(format!(
                "{id}: last_activity must be YYYY-MM-DD, not after last_verified"
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        if !p.platforms.iter().all(|pl| seen.insert(*pl)) {
            out.push(format!("{id}: a platform is listed twice"));
        }
        if p.replaces.iter().any(|r| r.trim().is_empty()) {
            out.push(format!("{id}: replaces has an empty name"));
        }
        if let Some(r) = &p.region {
            text_problems(id, "region", r, &mut out);
        }
        if p.category == PracticeCategory::Rights && p.region.is_none() {
            out.push(format!("{id}: rights entries need a region (en + fr)"));
        }
        if p.category == PracticeCategory::Debloat && !p.changes_device {
            out.push(format!("{id}: debloat entries need changes_device: true"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> Practice {
        let t = |s: &str| Localized {
            en: s.to_owned(),
            fr: format!("{s} (fr)"),
        };
        Practice {
            id: "example-tool".into(),
            category: PracticeCategory::Accounts,
            name: "Example Tool".into(),
            purpose: t("Keeps passwords."),
            licence: "MIT".into(),
            open_source: OpenSource::Yes,
            maintenance: t("Release 1.0 on 2026-11-01."),
            audit: t("None found."),
            warning: None,
            changes_device: false,
            platforms: vec![Platform::Windows, Platform::Linux],
            replaces: vec!["Example Cloud".into()],
            last_activity: Some("2026-11-01".into()),
            region: None,
            url: "https://example.com/tool".into(),
            url_fr: Some("https://example.com/fr/outil".into()),
            source: vec!["https://example.com/license".into()],
            last_verified: "2026-11-17".into(),
            draft: false,
        }
    }

    #[test]
    fn a_complete_entry_passes() {
        assert!(validate(&[entry()]).is_empty());
    }

    #[test]
    fn missing_or_unsafe_fields_are_reported() {
        let mut e = entry();
        e.purpose.fr.clear();
        e.licence.clear();
        e.source.clear();
        e.last_verified = "17/11/2026".into();
        e.url = "http://example.com".into();
        e.url_fr = Some("https://example.com/?utm_source=x".into());
        let problems = validate(&[e.clone(), e]);
        for needle in [
            "purpose needs both",
            "licence is empty",
            "at least one source",
            "last_verified",
            "url must be",
            "url_fr must be",
            "duplicate id",
        ] {
            assert!(
                problems.iter().any(|p| p.contains(needle)),
                "{needle}: {problems:#?}"
            );
        }
    }

    #[test]
    fn new_fields_are_checked() {
        let mut e = entry();
        e.last_activity = Some("2026-12-01".into());
        e.platforms.push(Platform::Linux);
        e.replaces.push(" ".into());
        e.category = PracticeCategory::Debloat;
        let mut rights = entry();
        rights.id = "regulator".into();
        rights.category = PracticeCategory::Rights;
        rights.last_activity = Some("1 Nov".into());
        let problems = validate(&[e, rights.clone()]);
        for needle in [
            "example-tool: last_activity",
            "listed twice",
            "empty name",
            "changes_device",
            "need a region",
            "regulator: last_activity",
        ] {
            assert!(
                problems.iter().any(|p| p.contains(needle)),
                "{needle}: {problems:#?}"
            );
        }
        rights.last_activity = None;
        rights.region = Some(Localized {
            en: "Canada".into(),
            fr: "Canada".into(),
        });
        assert!(validate(&[rights]).is_empty());
    }

    #[test]
    fn never_best_and_typographic_french() {
        let mut e = entry();
        e.purpose.en = "The best password manager.".into();
        e.purpose.fr = "L'outil".into();
        let problems = validate(&[e]);
        assert!(problems.iter().any(|p| p.contains("best")));
        assert!(problems.iter().any(|p| p.contains("apostrophes")));
    }

    #[test]
    fn links() {
        assert!(is_safe_link(
            "https://www.example.com/fr/pour-les-individus/"
        ));
        assert!(!is_safe_link(concat!("https://", "user@example.com/")));
        assert!(!is_safe_link("javascript:alert(1)"));
        assert!(!is_safe_link("https://example.com/a b"));
        assert!(!is_safe_link("https://example.com/?fbclid=1"));
        assert!(!is_safe_link("file:///C:/x"));
        assert_eq!(
            link_host("https://guide.example.org/fr/"),
            "guide.example.org"
        );
    }
}
