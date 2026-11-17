//! Remediation cards: what to do on one platform, in French and English, with the official help
//! page each step was checked against. Pure data; the cards themselves are YAML files in
//! `crates/remediation/guides/`, loaded and validated by `vestige-remediation`.
//!
//! Menus change often: every step says whether it was verified against an official source, per
//! language, and the UI shows unverified steps as such.

use serde::{Deserialize, Serialize};

/// Text in both languages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Localized {
    pub en: String,
    pub fr: String,
}

impl Localized {
    /// The text for a language tag ("fr-CA", "fr", "en-CA"...): French for any `fr*`.
    #[must_use]
    pub fn get(&self, lang: &str) -> &str {
        if lang.starts_with("fr") {
            &self.fr
        } else {
            &self.en
        }
    }
}

/// A menu path in both languages, e.g. `Settings → Privacy → Profile visibility`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalizedPath {
    pub en: Vec<String>,
    pub fr: Vec<String>,
}

impl LocalizedPath {
    #[must_use]
    pub fn get(&self, lang: &str) -> &[String] {
        if lang.starts_with("fr") {
            &self.fr
        } else {
            &self.en
        }
    }
}

/// Whether a step was checked against an official source, per language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verified {
    pub en: bool,
    pub fr: bool,
}

impl Verified {
    #[must_use]
    pub fn get(&self, lang: &str) -> bool {
        if lang.starts_with("fr") {
            self.fr
        } else {
            self.en
        }
    }
}

/// An official help page a card was checked against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardSource {
    /// Short id, referenced by actions.
    pub id: String,
    /// Shown as text for the user to copy; never opened or fetched by Vestige.
    pub url: String,
    /// Language of the page: "en" or "fr".
    pub lang: String,
    pub title: String,
    /// Date the page was read (YYYY-MM-DD).
    pub checked: String,
}

/// What kind of step an action is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    /// Change the password on this service.
    Password,
    /// Turn on two-step verification.
    TwoFactor,
    /// Review sign-ins, sessions or connected apps.
    Review,
    /// Limit what others can see.
    Privacy,
    /// Delete the account.
    Delete,
}

/// One step on a platform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardAction {
    pub id: String,
    pub kind: ActionKind,
    pub title: Localized,
    pub body: Localized,
    /// Menu path, when the platform documents one.
    #[serde(default)]
    pub path: Option<LocalizedPath>,
    pub verified: Verified,
    /// Ids of the sources this step was checked against.
    pub sources: Vec<String>,
}

/// One platform's card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub id: String,
    pub name: String,
    /// Breach domains this card covers (matched on the registrable domain).
    pub domains: Vec<String>,
    /// WhatsMyName site names this card covers (exact names).
    #[serde(default)]
    pub wmn_sites: Vec<String>,
    /// Date the whole card was last checked (YYYY-MM-DD).
    pub last_verified: String,
    pub sources: Vec<CardSource>,
    pub actions: Vec<CardAction>,
}

impl Card {
    /// The actions of some kinds, in card order.
    pub fn actions_of(&self, kinds: &[ActionKind]) -> impl Iterator<Item = &CardAction> {
        self.actions.iter().filter(move |a| kinds.contains(&a.kind))
    }

    #[must_use]
    pub fn source(&self, id: &str) -> Option<&CardSource> {
        self.sources.iter().find(|s| s.id == id)
    }

    /// Whether this card covers a breach domain (`www.` and subdomains ignored).
    #[must_use]
    pub fn covers_domain(&self, domain: &str) -> bool {
        let d = registrable(domain);
        self.domains.iter().any(|c| registrable(c) == d)
    }
}

/// `sub.example.co.uk` → `example.co.uk`, `www.example.com` → `example.com` (good enough for
/// the breach domains providers report).
#[must_use]
pub fn registrable(domain: &str) -> String {
    let d = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    let parts: Vec<&str> = d.split('.').filter(|p| !p.is_empty()).collect();
    let keep = match parts.as_slice() {
        [.., second, _]
            if matches!(*second, "co" | "com" | "org" | "net" | "ac") && parts.len() >= 3 =>
        {
            3
        }
        _ => 2,
    };
    parts[parts.len().saturating_sub(keep)..].join(".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registrable_domains() {
        assert_eq!(registrable("www.LinkedIn.com"), "linkedin.com");
        assert_eq!(registrable("community.adobe.com"), "adobe.com");
        assert_eq!(registrable("shop.example.co.uk"), "example.co.uk");
        assert_eq!(registrable("example.com."), "example.com");
        assert_eq!(registrable("localhost"), "localhost");
    }

    #[test]
    fn languages() {
        let t = Localized {
            en: "Hello".into(),
            fr: "Bonjour".into(),
        };
        assert_eq!(t.get("fr-CA"), "Bonjour");
        assert_eq!(t.get("en-CA"), "Hello");
        assert_eq!(t.get("de"), "Hello");
    }
}
