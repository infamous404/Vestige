//! Phone numbers: what the number itself reveals, worked out offline (the facts come from
//! `vestige-phone`, which reads Google's libphonenumber data). Pure rules only: masking, the
//! "what someone can learn" parts and which plan steps fit.
//!
//! A phone number never changes the score: there is no leak data for numbers, only facts that
//! are the same for everyone with that kind of number (`docs/design/phone-lookup.md`).

use serde::{Deserialize, Serialize};

use crate::connections::Localized;

/// Kind of line, as libphonenumber's metadata says. `FixedLineOrMobile` is used where the
/// numbering plan does not tell them apart (Canada, the US and some other countries).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineType {
    FixedLine,
    Mobile,
    FixedLineOrMobile,
    TollFree,
    PremiumRate,
    SharedCost,
    Voip,
    PersonalNumber,
    Pager,
    /// Universal access number (one number for a company's offices).
    Uan,
    Voicemail,
    Unknown,
}

impl LineType {
    /// Every type, in display order (tests and texts use it).
    pub const ALL: [Self; 12] = [
        Self::FixedLine,
        Self::Mobile,
        Self::FixedLineOrMobile,
        Self::TollFree,
        Self::PremiumRate,
        Self::SharedCost,
        Self::Voip,
        Self::PersonalNumber,
        Self::Pager,
        Self::Uan,
        Self::Voicemail,
        Self::Unknown,
    ];

    /// Stable id, also the end of its text key (`phone-type-<id>`).
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::FixedLine => "fixed",
            Self::Mobile => "mobile",
            Self::FixedLineOrMobile => "fixed-or-mobile",
            Self::TollFree => "toll-free",
            Self::PremiumRate => "premium",
            Self::SharedCost => "shared-cost",
            Self::Voip => "voip",
            Self::PersonalNumber => "personal",
            Self::Pager => "pager",
            Self::Uan => "uan",
            Self::Voicemail => "voicemail",
            Self::Unknown => "unknown",
        }
    }

    /// Text id of the type's name.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::FixedLine => "phone-type-fixed",
            Self::Mobile => "phone-type-mobile",
            Self::FixedLineOrMobile => "phone-type-fixed-or-mobile",
            Self::TollFree => "phone-type-toll-free",
            Self::PremiumRate => "phone-type-premium",
            Self::SharedCost => "phone-type-shared-cost",
            Self::Voip => "phone-type-voip",
            Self::PersonalNumber => "phone-type-personal",
            Self::Pager => "phone-type-pager",
            Self::Uan => "phone-type-uan",
            Self::Voicemail => "phone-type-voicemail",
            Self::Unknown => "phone-type-unknown",
        }
    }

    /// The number may be a mobile phone (receives text messages and sign-in codes).
    #[must_use]
    pub fn may_be_mobile(self) -> bool {
        matches!(self, Self::Mobile | Self::FixedLineOrMobile)
    }
}

/// Everything the number itself reveals. Each optional field is `None` when the data has
/// nothing for that country: the window then says so, never a guess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneFacts {
    /// Masked number: country code and the last two digits (`+1 ••• •••-••23`).
    pub masked: String,
    /// The number matches a range in use, per libphonenumber's metadata.
    pub valid: bool,
    /// Its length is possible for the country.
    pub possible: bool,
    /// Country calling code (`1`, `33`, `44`...).
    pub country_code: u16,
    /// ISO region code (`CA`, `FR`...); `None` for numbers that belong to no country
    /// (country code shared by global services, or a number that is not valid).
    pub region: Option<String>,
    /// Country name in both languages, when known.
    pub country: Option<Localized>,
    /// Most precise area the data has (a city or exchange), where the number was given out.
    pub area: Option<Localized>,
    /// Broadest area under the country (a province or state). Same as `area` when the data has
    /// one level only.
    pub area_broad: Option<Localized>,
    pub line_type: LineType,
    /// The carrier the number range was first given to (the number may have moved since).
    pub carrier: Option<String>,
    /// IANA time zones of the number range.
    pub time_zones: Vec<String>,
    /// Typed without `+`, so read as a North American number (+1).
    pub read_as_plus_one: bool,
}

/// The three formats, only sent to the window when the user asks to see the full number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneFormats {
    pub international: String,
    pub national: String,
    pub e164: String,
}

/// Masks an E.164 number (`+15145550123`): the country code and the last two digits stay,
/// every other digit becomes `•`, grouped by three (`+1 ••• ••• ••23`).
#[must_use]
pub fn mask(e164: &str, country_code: u16) -> String {
    let digits: Vec<char> = e164.chars().filter(char::is_ascii_digit).collect();
    let cc = country_code.to_string();
    let national = digits.get(cc.len()..).unwrap_or_default();
    let keep = national.len().min(2);
    let hidden = national.len() - keep;
    let mut out = format!("+{cc} ");
    for i in 0..hidden {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push('•');
    }
    out.extend(&national[hidden..]);
    out
}

/// One line of "What someone can learn from this number", in order. Texts live in
/// `vestige-i18n` (through the `Explainer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reveal {
    /// The type and the place ("This is a mobile number from Quebec, Canada.").
    TypeAndPlace,
    /// Valid numbers only: the number itself shows no name or address.
    NoName,
    /// Sites and lists link numbers to names; anyone who has it can reach you.
    Lists,
    /// Mobile only: sign-in codes go to this number; protect it at the carrier.
    Codes,
    /// Not a valid number in the data: nothing more can be said.
    NotValid,
}

/// The lines that apply, most important first. The Simple view shows the first two.
#[must_use]
pub fn reveals(facts: &PhoneFacts) -> Vec<Reveal> {
    if !facts.valid {
        return vec![Reveal::NotValid];
    }
    let mut out = vec![Reveal::TypeAndPlace, Reveal::NoName, Reveal::Lists];
    if facts.line_type.may_be_mobile() {
        out.push(Reveal::Codes);
    }
    out
}

/// A plan step a phone number can offer ("Add to my plan"); never added by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhoneStep {
    /// Ask the carrier for a PIN, passcode or port lock (SIM swap and port-out fraud).
    CarrierPin,
    /// Use an authenticator app or a security key instead of text-message codes.
    AppCodes,
    /// Canadian numbers: register on the National Do Not Call List.
    DoNotCall,
}

impl PhoneStep {
    pub const ALL: [Self; 3] = [Self::CarrierPin, Self::AppCodes, Self::DoNotCall];

    /// Stable plan key (`phone:<id>`), also the end of its text keys.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::CarrierPin => "pin",
            Self::AppCodes => "app-codes",
            Self::DoNotCall => "dncl",
        }
    }

    #[must_use]
    pub fn key(self) -> String {
        format!("phone:{}", self.id())
    }

    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }

    /// Text ids of the step's title and body.
    #[must_use]
    pub fn message_ids(self) -> (&'static str, &'static str) {
        match self {
            Self::CarrierPin => ("step-phone-pin-title", "step-phone-pin-body"),
            Self::AppCodes => ("step-phone-app-codes-title", "step-phone-app-codes-body"),
            Self::DoNotCall => ("step-phone-dncl-title", "step-phone-dncl-body"),
        }
    }

    /// Official page (English, French) the step is based on. Each was read before the step
    /// shipped (dates in `docs/design/phone-lookup.md`).
    #[must_use]
    pub fn sources(self) -> (&'static str, &'static str) {
        match self {
            Self::CarrierPin => (
                "https://www.priv.gc.ca/en/blog/20200312/",
                "https://www.priv.gc.ca/fr/blogue/20200312/",
            ),
            Self::AppCodes => (
                "https://cyber.gc.ca/en/guidance/steps-effectively-deploying-multi-factor-authentication-mfa-itsap00105",
                "https://cyber.gc.ca/fr/orientation/etapes-suivre-deployer-efficacement-lauthentification-multifacteur-amf-itsap00105",
            ),
            Self::DoNotCall => (
                "https://lnnte-dncl.gc.ca/en/",
                "https://lnnte-dncl.gc.ca/fr",
            ),
        }
    }
}

/// The steps that fit this number, in order. Only for valid numbers; the Do Not Call List only
/// for Canadian numbers (it is a Canadian service).
#[must_use]
pub fn steps(facts: &PhoneFacts) -> Vec<PhoneStep> {
    if !facts.valid {
        return Vec::new();
    }
    let mut out = Vec::new();
    if facts.line_type.may_be_mobile() {
        out.push(PhoneStep::CarrierPin);
        out.push(PhoneStep::AppCodes);
    }
    let personal = !matches!(
        facts.line_type,
        LineType::TollFree | LineType::PremiumRate | LineType::SharedCost | LineType::Uan
    );
    if facts.region.as_deref() == Some("CA") && personal {
        out.push(PhoneStep::DoNotCall);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(line_type: LineType, region: &str, valid: bool) -> PhoneFacts {
        PhoneFacts {
            masked: String::new(),
            valid,
            possible: valid,
            country_code: 1,
            region: Some(region.into()),
            country: None,
            area: None,
            area_broad: None,
            line_type,
            carrier: None,
            time_zones: Vec::new(),
            read_as_plus_one: false,
        }
    }

    #[test]
    fn mask_keeps_the_country_code_and_two_digits() {
        assert_eq!(mask("+15145550123", 1), "+1 ••• ••• ••23");
        assert_eq!(mask("+33123456789", 33), "+33 ••• ••• •89");
        assert_eq!(mask("+447400123456", 44), "+44 ••• ••• ••56");
        assert_eq!(mask("+1", 1), "+1 ");
        // Only the country code and two digits are ever visible.
        let m = mask("+819012345678", 81);
        assert_eq!(m.chars().filter(char::is_ascii_digit).count(), 2 + 2);
    }

    #[test]
    fn reveals_depend_on_the_type() {
        assert_eq!(
            reveals(&facts(LineType::Mobile, "CA", true)),
            [
                Reveal::TypeAndPlace,
                Reveal::NoName,
                Reveal::Lists,
                Reveal::Codes
            ]
        );
        assert_eq!(
            reveals(&facts(LineType::FixedLine, "FR", true)),
            [Reveal::TypeAndPlace, Reveal::NoName, Reveal::Lists]
        );
        assert_eq!(
            reveals(&facts(LineType::Mobile, "CA", false)),
            [Reveal::NotValid]
        );
    }

    #[test]
    fn steps_fit_the_number() {
        assert_eq!(
            steps(&facts(LineType::FixedLineOrMobile, "CA", true)),
            [
                PhoneStep::CarrierPin,
                PhoneStep::AppCodes,
                PhoneStep::DoNotCall
            ]
        );
        assert_eq!(
            steps(&facts(LineType::Mobile, "FR", true)),
            [PhoneStep::CarrierPin, PhoneStep::AppCodes]
        );
        assert_eq!(
            steps(&facts(LineType::FixedLine, "CA", true)),
            [PhoneStep::DoNotCall]
        );
        assert!(steps(&facts(LineType::TollFree, "CA", true)).is_empty());
        assert!(steps(&facts(LineType::Mobile, "CA", false)).is_empty());
        for s in PhoneStep::ALL {
            assert_eq!(PhoneStep::from_key(&s.key()), Some(s));
            let (en, fr) = s.sources();
            assert!(en.starts_with("https://") && fr.starts_with("https://"));
        }
    }
}
