//! Vestige translations: fr-CA and en-CA, using Project Fluent.
//!
//! Translation files live in `locales/<tag>/main.ftl` and are embedded at compile time.
//! French is first-class: every message must exist in both languages (enforced by tests).
//!
//! Besides plain messages, this crate renders core types (score reasons, factors, levels)
//! into sentences, so the app and the CLI explain the score with the same words.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentError, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;
use vestige_core::BreachDate;
use vestige_core::scoring::{BreachRef, Factor, Level, Points, Reason, ReasonArg};

mod phone;
mod plan;
mod summary;

/// How many names a list shows before "and N more".
const LIST_MAX: usize = 3;

/// Supported languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    FrCa,
    EnCa,
}

impl Locale {
    pub const ALL: [Self; 2] = [Self::FrCa, Self::EnCa];

    /// BCP 47 tag.
    #[must_use]
    pub fn tag(self) -> &'static str {
        match self {
            Self::FrCa => "fr-CA",
            Self::EnCa => "en-CA",
        }
    }

    /// Picks a locale from an OS/user language tag such as `fr`, `fr-CA`, `fr_FR`, `en-US`.
    /// Any French variant maps to fr-CA, any English variant to en-CA.
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        let lang = tag.trim().split(['-', '_']).next()?.to_ascii_lowercase();
        match lang.as_str() {
            "fr" => Some(Self::FrCa),
            "en" => Some(Self::EnCa),
            _ => None,
        }
    }

    /// The raw Fluent source for this locale.
    #[must_use]
    pub fn source(self) -> &'static str {
        match self {
            Self::FrCa => include_str!("../locales/fr-CA/main.ftl"),
            Self::EnCa => include_str!("../locales/en-CA/main.ftl"),
        }
    }

    fn thousands_separator(self) -> char {
        match self {
            // OQLF: non-breaking space between groups of three digits.
            Self::FrCa => '\u{a0}',
            Self::EnCa => ',',
        }
    }
}

/// A message that could not be rendered cleanly.
#[derive(Debug, thiserror::Error)]
pub enum TranslateError {
    #[error("message {0} does not exist")]
    Missing(String),
    #[error("message {0} failed to format: {1:?}")]
    Format(String, Vec<FluentError>),
}

#[derive(Debug, thiserror::Error)]
pub enum I18nError {
    #[error("the {0} translation file has syntax errors: {1}")]
    Syntax(&'static str, String),
    #[error("the {0} translation file defines a message twice")]
    Duplicate(&'static str),
    #[error("invalid language tag {0}")]
    LanguageTag(&'static str),
}

/// Translations for one locale.
pub struct I18n {
    locale: Locale,
    bundle: FluentBundle<FluentResource>,
}

impl std::fmt::Debug for I18n {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("I18n")
            .field("locale", &self.locale)
            .finish_non_exhaustive()
    }
}

impl I18n {
    pub fn new(locale: Locale) -> Result<Self, I18nError> {
        let tag = locale.tag();
        let langid: LanguageIdentifier = tag.parse().map_err(|_| I18nError::LanguageTag(tag))?;
        let resource = FluentResource::try_new(locale.source().to_owned())
            .map_err(|(_, errors)| I18nError::Syntax(tag, format!("{errors:?}")))?;
        let mut bundle = FluentBundle::new_concurrent(vec![langid]);
        // Plain text output: no Unicode bidi isolation marks around placeables.
        bundle.set_use_isolating(false);
        bundle
            .add_resource(resource)
            .map_err(|_| I18nError::Duplicate(tag))?;
        Ok(Self { locale, bundle })
    }

    #[must_use]
    pub fn locale(&self) -> Locale {
        self.locale
    }

    #[must_use]
    pub fn has(&self, id: &str) -> bool {
        self.bundle.has_message(id)
    }

    /// Formats a message. Never panics: a missing message renders as `[id]` so gaps are
    /// visible instead of crashing the UI.
    #[must_use]
    pub fn text(&self, id: &str, args: Option<&FluentArgs<'_>>) -> String {
        self.try_text(id, args)
            .unwrap_or_else(|_| format!("[{id}]"))
    }

    /// Formats a message, reporting missing messages and formatting errors (used by tests).
    pub fn try_text(
        &self,
        id: &str,
        args: Option<&FluentArgs<'_>>,
    ) -> Result<String, TranslateError> {
        let pattern = self
            .bundle
            .get_message(id)
            .and_then(|m| m.value())
            .ok_or_else(|| TranslateError::Missing(id.to_owned()))?;
        let mut errors = Vec::new();
        let text = self
            .bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned();
        if errors.is_empty() {
            Ok(text)
        } else {
            Err(TranslateError::Format(id.to_owned(), errors))
        }
    }

    /// Formats a message whose arguments are all numbers (e.g. "Step { $current } of { $total }").
    #[must_use]
    pub fn text_with_counts(&self, id: &str, counts: &[(&'static str, u64)]) -> String {
        let mut args = FluentArgs::new();
        for (name, value) in counts {
            args.set(*name, FluentValue::from(*value));
        }
        self.text(id, Some(&args))
    }

    /// Formats a message whose arguments are all text (e.g. a version or a name).
    #[must_use]
    pub fn text_with_strings(&self, id: &str, args: &[(&'static str, String)]) -> String {
        let mut fluent = FluentArgs::new();
        for (name, value) in args {
            fluent.set(*name, value.clone());
        }
        self.text(id, Some(&fluent))
    }

    /// Renders a score reason into a sentence.
    #[must_use]
    pub fn reason(&self, reason: &Reason) -> String {
        let mut text = self.text(reason.key.message_id(), Some(&self.reason_args(reason)));
        for note in &reason.notes {
            text.push(' ');
            text.push_str(&self.text(note.message_id(), None));
        }
        text
    }

    /// Like [`I18n::reason`], reporting errors (used by tests).
    pub fn try_reason(&self, reason: &Reason) -> Result<String, TranslateError> {
        let mut text = self.try_text(reason.key.message_id(), Some(&self.reason_args(reason)))?;
        for note in &reason.notes {
            text.push(' ');
            text.push_str(&self.try_text(note.message_id(), None)?);
        }
        Ok(text)
    }

    fn reason_args(&self, reason: &Reason) -> FluentArgs<'static> {
        let mut args = FluentArgs::new();
        for (name, value) in &reason.args {
            match value {
                ReasonArg::Count(n) => {
                    args.set(*name, FluentValue::from(*n));
                    args.set(format!("{name}Text"), self.number(*n));
                }
                ReasonArg::Text(s) => args.set(*name, s.clone()),
                ReasonArg::List(items) => args.set(*name, self.list(items)),
                ReasonArg::Breaches(breaches) => args.set(*name, self.breaches(breaches)),
                ReasonArg::Date(d) => args.set(*name, self.date(*d)),
            }
        }
        args
    }

    #[must_use]
    pub fn factor(&self, factor: Factor) -> String {
        self.text(factor.message_id(), None)
    }

    #[must_use]
    pub fn level(&self, level: Level) -> String {
        self.text(level.message_id(), None)
    }

    /// Score points with the locale decimal separator: `5.25` / `5,25`.
    #[must_use]
    pub fn points(&self, points: Points) -> String {
        let text = points.to_string();
        match self.locale {
            Locale::FrCa => text.replace('.', ","),
            Locale::EnCa => text,
        }
    }

    /// Integer with locale digit grouping: `52,373,976` / `52 373 976`.
    #[must_use]
    pub fn number(&self, n: u64) -> String {
        let digits = n.to_string();
        let sep = self.locale.thousands_separator();
        let mut out = String::with_capacity(digits.len() + digits.len() / 3);
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push(sep);
            }
            out.push(ch);
        }
        out
    }

    /// File or transfer size in decimal units, one decimal from 1 kB up:
    /// `512 B`, `1.4 kB`, `2.0 MB` / `512 o`, `1,4 ko`, `2,0 Mo` (non-breaking space).
    #[must_use]
    pub fn size(&self, bytes: u64) -> String {
        let mut args = FluentArgs::new();
        if bytes < 1000 {
            args.set("n", bytes.to_string());
            return self.text("size-b", Some(&args));
        }
        // 999,950 bytes rounds to "1.0 MB", never "1000.0 kB".
        let (id, unit) = if bytes < 999_950 {
            ("size-kb", 1_000)
        } else if bytes < 999_950_000 {
            ("size-mb", 1_000_000)
        } else {
            ("size-gb", 1_000_000_000)
        };
        let tenths = (u128::from(bytes) * 10 + unit / 2) / unit;
        let sep = match self.locale {
            Locale::FrCa => ',',
            Locale::EnCa => '.',
        };
        let whole = self.number(u64::try_from(tenths / 10).unwrap_or(u64::MAX));
        args.set("n", format!("{whole}{sep}{}", tenths % 10));
        self.text(id, Some(&args))
    }

    /// The sizes Clean a file writes into a value ("XMP, 1234 bytes") in local units
    /// ("XMP, 1,2 ko").
    /// shortcut: a value read from the file that itself says "N bytes" changes too; it is
    /// display only (Advanced table).
    #[must_use]
    pub fn sizes_in(&self, value: &str) -> String {
        const WORD: &str = " bytes";
        let mut out = String::new();
        let mut rest = value;
        while let Some(i) = rest.find(WORD) {
            let head = &rest[..i];
            let start = head
                .rfind(|c: char| !c.is_ascii_digit())
                .map_or(0, |j| j + 1);
            match head[start..].parse::<u64>() {
                Ok(n) => {
                    out.push_str(&head[..start]);
                    out.push_str(&self.size(n));
                }
                Err(_) => out.push_str(&rest[..i + WORD.len()]),
            }
            rest = &rest[i + WORD.len()..];
        }
        out.push_str(rest);
        out
    }

    /// A field name, value or place that Clean a file wrote in English ("GPS position",
    /// "thumbnail Exif", "12 parts dated"), in the current language. Raw names read from the
    /// file (`GPSLatitude`, `dc:creator`) and other values come back unchanged, sizes in
    /// local units.
    /// shortcut: matches whole phrases, so a value read from a file that is exactly one of
    /// these phrases is translated too; display only (Advanced table).
    #[must_use]
    pub fn clean_text(&self, text: &str) -> String {
        const EXACT: [(&str, &str); 31] = [
            ("GPS position", "clean-t-gps"),
            ("Data after the image", "clean-t-after-image"),
            ("ZIP entry dates", "clean-t-zip-dates"),
            ("ZIP comment", "clean-t-zip-comment"),
            ("ZIP extra fields", "clean-t-zip-extras"),
            ("comment author", "clean-t-comment-author"),
            ("comments", "clean-t-comments"),
            ("comment data", "clean-t-comment-data"),
            ("editing session ids (rsid)", "clean-t-rsid"),
            ("attached template", "clean-t-template"),
            ("comments with their authors", "clean-t-notes"),
            ("tracked changes", "clean-t-changes"),
            ("comment markers", "clean-t-markers"),
            ("shared workbook revisions", "clean-t-revisions"),
            ("tracked change author", "clean-t-change-author"),
            ("tracked change dates", "clean-t-change-dates"),
            ("annotations", "clean-t-annotations"),
            ("annotation author", "clean-t-annotation-author"),
            ("attached files", "clean-t-attachments"),
            ("form", "clean-t-form"),
            ("incremental updates", "clean-t-updates"),
            ("timed metadata track", "clean-t-timed-track"),
            ("unknown block (uuid)", "clean-t-unknown-block"),
            ("extra block (uuid)", "clean-t-extra-block"),
            ("other images stored after this one", "clean-t-other-images"),
            ("file identifiers (new ones are made)", "clean-t-file-ids"),
            ("editing program data", "clean-t-program-data"),
            ("present", "clean-t-present"),
            ("end of file", "clean-t-end-of-file"),
            ("document information", "clean-t-doc-info"),
            ("comment", "clean-t-comment"),
        ];
        const PLACES: [(&str, &str); 6] = [
            ("trailer", "clean-t-trailer"),
            ("pages", "clean-t-pages"),
            ("document", "clean-t-document"),
            ("file", "clean-t-file"),
            ("created", "clean-t-created"),
            ("modified", "clean-t-modified"),
        ];
        // (prefix, suffix, message): the part in between becomes `$x`.
        const AROUND: [(&str, &str, &str); 9] = [
            ("", ": end of file", "clean-t-end-of-file-in"),
            ("thumbnail ", "", "clean-t-thumbnail"),
            ("custom property ", "", "clean-t-custom-property"),
            ("object ", "", "clean-t-object"),
            ("content credentials, ", "", "clean-t-credentials"),
            ("colour profile, ", "", "clean-t-colour"),
            ("colour profile (", ")", "clean-t-colour-class"),
            ("", " stored elsewhere", "clean-t-elsewhere"),
            (
                "",
                ": compressed text Vestige could not read",
                "clean-t-compressed",
            ),
        ];
        if let Some((_, id)) = EXACT.iter().chain(&PLACES).find(|(en, _)| *en == text) {
            return self.text(id, None);
        }
        for (prefix, suffix, id) in AROUND {
            if let Some(x) = text
                .strip_prefix(prefix)
                .and_then(|r| r.strip_suffix(suffix))
                .filter(|x| !x.is_empty())
            {
                let x = match (id, x.split_once(", class ")) {
                    ("clean-t-colour-class", Some((size, class))) => {
                        let class_word = self.text("clean-t-class", None);
                        format!("{}, {class_word} {class}", self.sizes_in(size))
                    }
                    ("clean-t-thumbnail", _) => self.clean_text(x),
                    // Names read from the file stay as they are.
                    _ => self.sizes_in(x),
                };
                let mut args = FluentArgs::new();
                args.set("x", x);
                return self.text(id, Some(&args));
            }
        }
        // "12 parts dated", "3 parts": a count of ZIP parts.
        for (suffix, id) in [
            (" parts dated", "clean-t-parts-dated"),
            (" parts", "clean-t-parts"),
        ] {
            if let Some(n) = text
                .strip_suffix(suffix)
                .and_then(|n| n.parse::<u64>().ok())
            {
                let mut args = FluentArgs::new();
                args.set("count", n);
                args.set("countText", self.number(n));
                return self.text(id, Some(&args));
            }
        }
        self.sizes_in(text)
    }

    /// ISO-style breach date (`2025-03-14`, `2025-03`, `2025`) or "date unknown".
    #[must_use]
    pub fn date(&self, date: Option<BreachDate>) -> String {
        date.map_or_else(|| self.text("date-unknown", None), |d| d.to_string())
    }

    /// Breach names as a list; unverified ones are labelled (never hidden).
    #[must_use]
    pub fn breaches(&self, breaches: &[BreachRef]) -> String {
        let names: Vec<String> = breaches
            .iter()
            .map(|b| {
                if b.verified {
                    b.title.clone()
                } else {
                    let mut args = FluentArgs::new();
                    args.set("name", b.title.clone());
                    self.text("breach-unverified", Some(&args))
                }
            })
            .collect();
        self.list(&names)
    }

    /// `A, B, C` or `A, B, C and 2 more`.
    #[must_use]
    pub fn list(&self, items: &[String]) -> String {
        let shown = items
            .iter()
            .take(LIST_MAX)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let rest = items.len().saturating_sub(LIST_MAX);
        if rest == 0 {
            return shown;
        }
        let mut args = FluentArgs::new();
        args.set("items", shown);
        args.set("count", FluentValue::from(rest as u64));
        self.text("list-and-more", Some(&args))
    }
}

/// Pseudo-locale text for layout checks: every ASCII letter gets an accented look-alike, the text
/// grows by about 40 % and is wrapped in `[` `]`, so cut-off or overflowing text shows at a
/// glance. Placeables (`{ ... }`) are kept as they are. Used by the browser preview's `#pseudo`
/// shortcut; never shown in the app.
#[must_use]
pub fn pseudo(text: &str) -> String {
    const FROM: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const TO: [char; 52] = [
        'á', 'ƀ', 'ç', 'ď', 'é', 'ƒ', 'ĝ', 'ĥ', 'í', 'ĵ', 'ķ', 'ĺ', 'ɱ', 'ñ', 'ó', 'þ', 'ǫ', 'ŕ',
        'š', 'ţ', 'ú', 'ṽ', 'ŵ', 'ẋ', 'ý', 'ž', 'Á', 'Ɓ', 'Ç', 'Ď', 'É', 'Ƒ', 'Ĝ', 'Ĥ', 'Í', 'Ĵ',
        'Ķ', 'Ĺ', 'Ṁ', 'Ñ', 'Ó', 'Þ', 'Ǫ', 'Ŕ', 'Š', 'Ţ', 'Ú', 'Ṽ', 'Ŵ', 'Ẋ', 'Ý', 'Ž',
    ];
    let mut out = String::with_capacity(text.len() * 2 + 2);
    out.push('[');
    let mut depth = 0_u32;
    let mut letters = 0_usize;
    for c in text.chars() {
        match c {
            '{' => {
                depth += 1;
                out.push(c);
            }
            '}' => {
                depth = depth.saturating_sub(1);
                out.push(c);
            }
            _ if depth == 0 => {
                if let Some(i) = FROM.find(c) {
                    out.push(TO[i]);
                    letters += 1;
                } else {
                    out.push(c);
                }
            }
            _ => out.push(c),
        }
    }
    // About 40 % longer: one padding mark for every 2.5 letters, at least 3.
    let pad = (letters * 2 / 5).max(3);
    out.push(' ');
    out.extend(std::iter::repeat_n('·', pad));
    out.push(']');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_from_tag() {
        assert_eq!(Locale::from_tag("fr"), Some(Locale::FrCa));
        assert_eq!(Locale::from_tag("fr_FR"), Some(Locale::FrCa));
        assert_eq!(Locale::from_tag("FR-ca"), Some(Locale::FrCa));
        assert_eq!(Locale::from_tag("en-US"), Some(Locale::EnCa));
        assert_eq!(Locale::from_tag("de-DE"), None);
        assert_eq!(Locale::from_tag(""), None);
    }

    #[test]
    fn numbers_are_grouped_per_locale() {
        let en = I18n::new(Locale::EnCa).unwrap();
        let fr = I18n::new(Locale::FrCa).unwrap();
        assert_eq!(en.number(52_373_976), "52,373,976");
        assert_eq!(fr.number(52_373_976), "52\u{a0}373\u{a0}976");
        assert_eq!(en.number(999), "999");
        assert_eq!(en.number(0), "0");
    }

    #[test]
    fn lists_are_shortened() {
        let en = I18n::new(Locale::EnCa).unwrap();
        let fr = I18n::new(Locale::FrCa).unwrap();
        let names: Vec<String> = ["A", "B", "C", "D", "E"].map(String::from).to_vec();
        assert_eq!(en.list(&names[..2]), "A, B");
        assert_eq!(en.list(&names), "A, B, C and 2 more");
        assert_eq!(fr.list(&names), "A, B, C et 2 autres");
        assert_eq!(fr.list(&names[..4]), "A, B, C et 1 autre");
    }

    #[test]
    fn missing_message_is_visible_not_a_crash() {
        let en = I18n::new(Locale::EnCa).unwrap();
        assert_eq!(en.text("does-not-exist", None), "[does-not-exist]");
        assert!(en.try_text("does-not-exist", None).is_err());
    }
}
