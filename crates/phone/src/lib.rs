//! Phone number facts, worked out offline.
//!
//! Validity, possible length, line type, region and the three formats come from
//! `rlibphonenumber` (libphonenumber metadata built into that crate). Area, original carrier
//! and time zones come from Google's text files bundled in `vestige-phone-data`, read here with
//! the same rules as libphonenumber's own geocoder, carrier mapper and time-zone mapper.
//! Country names come from the DB-IP table in `vestige-dbip-data`; Canada's provinces and
//! territories get their official French names from a small table below.
//!
//! Nothing here touches the network, a file or a log: the number stays in memory.

use rlibphonenumber::{PhoneNumber, PhoneNumberFormat, PhoneNumberType, Region};
use vestige_core::connections::Localized;
use vestige_core::phone::{LineType, PhoneFacts, PhoneFormats, mask};

/// Longest text accepted as a phone number (a number has at most 15 digits; room for spaces
/// and punctuation).
pub const MAX_INPUT_LEN: usize = 40;

/// A number the user typed, read and normalized. `Debug` shows the masked form only.
#[derive(Clone, PartialEq, Eq)]
pub struct Parsed {
    /// E.164 form (`+15145550123`), the only form that is stored.
    pub e164: String,
    /// Typed without `+`, so read as +1.
    pub read_as_plus_one: bool,
}

impl std::fmt::Debug for Parsed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Parsed")
            .field("e164", &"<redacted>")
            .field("read_as_plus_one", &self.read_as_plus_one)
            .finish()
    }
}

/// The text is not a phone number Vestige can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a phone number")]
pub struct NotANumber;

/// Reads what the user typed. Only digits, spaces, `+ - ( ) .` are accepted. Without a leading
/// `+`, the number is read as North American (+1): the window says so in the field hint and
/// always shows the detected country.
///
/// # Errors
/// [`NotANumber`] for anything else, or text libphonenumber cannot read as a number.
pub fn parse(raw: &str) -> Result<Parsed, NotANumber> {
    let raw = raw.trim();
    if raw.is_empty()
        || raw.len() > MAX_INPUT_LEN
        || !raw
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '-' | '(' | ')' | '.'))
        || raw.chars().filter(|c| *c == '+').count() > 1
        || (raw.contains('+') && !raw.starts_with('+'))
    {
        return Err(NotANumber);
    }
    let read_as_plus_one = !raw.starts_with('+');
    let default = read_as_plus_one.then_some(Region::CA);
    let number = PhoneNumber::parse(raw, default).map_err(|_| NotANumber)?;
    let e164 = number.format_as(PhoneNumberFormat::E164).into_owned();
    Ok(Parsed {
        e164,
        read_as_plus_one,
    })
}

fn number(e164: &str) -> Option<PhoneNumber> {
    PhoneNumber::parse(e164, None).ok()
}

/// The masked form of a stored number (`+1 ••• ••• ••23`), without the other lookups.
#[must_use]
pub fn masked(e164: &str) -> Option<String> {
    let n = number(e164)?;
    Some(mask(e164, u16::try_from(n.country_code).ok()?))
}

/// The three formats of a stored number (shown only after "Show the full number").
#[must_use]
pub fn formats(e164: &str) -> Option<PhoneFormats> {
    let n = number(e164)?;
    Some(PhoneFormats {
        international: n.format_as(PhoneNumberFormat::International).into_owned(),
        national: n.format_as(PhoneNumberFormat::National).into_owned(),
        e164: n.format_as(PhoneNumberFormat::E164).into_owned(),
    })
}

/// Everything the data says about a stored (E.164) number. `None` only if the stored text is
/// not a number any more (prevented: only parsed numbers are stored).
#[must_use]
pub fn facts(e164: &str, read_as_plus_one: bool) -> Option<PhoneFacts> {
    let n = number(e164)?;
    let country_code = u16::try_from(n.country_code).ok()?;
    let digits: String = e164.chars().filter(char::is_ascii_digit).collect();
    let valid = n.is_valid();
    let line_type = line_type(n.get_type());
    // A number that is not valid still shows the country of its calling code (the main
    // region of that code, e.g. GB for +44).
    let region = n
        .get_region_code()
        .or_else(|| rlibphonenumber::PHONE_NUMBER_UTIL.get_region_for_country_code(n.country_code))
        .filter(|r| *r != Region::World)
        .map(|r| format!("{r:?}"));
    let geographical = valid && n.is_geographical();

    let (area, area_broad) = if geographical {
        areas(country_code, &digits, region.as_deref())
    } else {
        (None, None)
    };
    // libphonenumber names a carrier for mobile-capable types only (its carrier mapper).
    let carrier = (valid
        && matches!(
            line_type,
            LineType::Mobile | LineType::FixedLineOrMobile | LineType::Pager
        ))
    .then(|| table(vestige_phone_data::CARRIER_EN, country_code))
    .flatten()
    .and_then(|text| pick(text, &digits, true))
    .map(str::to_owned);
    let time_zones = if !valid || line_type == LineType::Unknown {
        Vec::new()
    } else {
        // Non-geographical numbers (most mobiles, toll-free) only get the country's zones.
        let key = if geographical {
            digits.clone()
        } else {
            country_code.to_string()
        };
        pick(vestige_phone_data::TIMEZONES, &key, true)
            .map(|z| z.split('&').map(str::to_owned).collect())
            .unwrap_or_default()
    };

    Some(PhoneFacts {
        masked: mask(e164, country_code),
        valid,
        possible: n.is_possible_with_reason().is_ok(),
        country_code,
        country: region.as_deref().and_then(country_name),
        region,
        area,
        area_broad,
        line_type,
        carrier,
        time_zones,
        read_as_plus_one,
    })
}

fn line_type(t: PhoneNumberType) -> LineType {
    match t {
        PhoneNumberType::FixedLine => LineType::FixedLine,
        PhoneNumberType::Mobile => LineType::Mobile,
        PhoneNumberType::FixedLineOrMobile => LineType::FixedLineOrMobile,
        PhoneNumberType::TollFree => LineType::TollFree,
        PhoneNumberType::PremiumRate => LineType::PremiumRate,
        PhoneNumberType::SharedCost => LineType::SharedCost,
        PhoneNumberType::VoIP => LineType::Voip,
        PhoneNumberType::PersonalNumber => LineType::PersonalNumber,
        PhoneNumberType::Pager => LineType::Pager,
        PhoneNumberType::UAN => LineType::Uan,
        PhoneNumberType::VoiceMail => LineType::Voicemail,
        PhoneNumberType::Unknown => LineType::Unknown,
    }
}

/// The file of a country calling code in one of the bundled folders.
fn table(files: &'static [(u16, &'static str)], code: u16) -> Option<&'static str> {
    files
        .binary_search_by_key(&code, |(c, _)| *c)
        .ok()
        .map(|i| files[i].1)
}

/// Value of the longest (or shortest) prefix of a `prefix|value` file that starts `digits`.
/// Longest is libphonenumber's lookup rule; shortest gives the broadest area (a province).
fn pick<'a>(text: &'a str, digits: &str, longest: bool) -> Option<&'a str> {
    let found = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('|'))
        .filter(|(prefix, value)| !value.is_empty() && digits.starts_with(prefix));
    let best = if longest {
        found.max_by_key(|(p, _)| p.len())
    } else {
        found.min_by_key(|(p, _)| p.len())
    };
    best.map(|(_, v)| v)
}

/// Most precise and broadest area, in English and French. French comes from Google's French
/// file when it has one for the country, else from the official names of Canada's provinces
/// and territories, else the English name as the data writes it.
fn areas(code: u16, digits: &str, region: Option<&str>) -> (Option<Localized>, Option<Localized>) {
    let Some(en) = table(vestige_phone_data::GEOCODING_EN, code) else {
        return (None, None);
    };
    let fr = table(vestige_phone_data::GEOCODING_FR, code);
    let localize = |longest: bool| {
        let en_name = pick(en, digits, longest)?;
        let fr_name = fr
            .and_then(|f| pick(f, digits, longest))
            .map(str::to_owned)
            .or_else(|| (region == Some("CA")).then(|| canada_fr(en_name)).flatten())
            .unwrap_or_else(|| en_name.to_owned());
        Some(Localized {
            en: en_name.to_owned(),
            fr: fr_name,
        })
    };
    (localize(true), localize(false))
}

/// Official English and French names of Canada's 13 provinces and territories, from the
/// Government of Canada's "Reference data on Canadian Provinces and Territories" (Treasury
/// Board of Canada Secretariat, open.canada.ca, read 2026-11-28). Contains information
/// licensed under the Open Government Licence – Canada.
const CANADA_FR: [(&str, &str); 13] = [
    ("Newfoundland and Labrador", "Terre-Neuve-et-Labrador"),
    ("Prince Edward Island", "Île-du-Prince-Édouard"),
    ("Nova Scotia", "Nouvelle-Écosse"),
    ("New Brunswick", "Nouveau-Brunswick"),
    ("Quebec", "Québec"),
    ("Ontario", "Ontario"),
    ("Manitoba", "Manitoba"),
    ("Saskatchewan", "Saskatchewan"),
    ("Alberta", "Alberta"),
    ("British Columbia", "Colombie-Britannique"),
    ("Yukon", "Yukon"),
    ("Northwest Territories", "Territoires du Nord-Ouest"),
    ("Nunavut", "Nunavut"),
];

/// French for a Canadian area name made only of province and territory names (the data joins
/// some with `/`, e.g. `Nova Scotia/Prince Edward Island`). Anything else (a city) stays as the
/// data writes it: `None`.
fn canada_fr(en: &str) -> Option<String> {
    let parts: Option<Vec<&str>> = en
        .split('/')
        .map(|part| CANADA_FR.iter().find(|(e, _)| *e == part).map(|(_, f)| *f))
        .collect();
    parts.map(|p| p.join("/"))
}

/// Country name in both languages from the DB-IP table (`None` if the table has no such code,
/// e.g. Ascension Island `AC`: the window then shows the code).
fn country_name(code: &str) -> Option<Localized> {
    vestige_dbip_data::COUNTRY_NAMES
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let mut cols = l.split('\t');
            (cols.next()? == code).then(|| {
                let en = cols.next().unwrap_or(code).to_owned();
                let fr = cols.next().map_or_else(|| en.clone(), str::to_owned);
                Localized { en, fr }
            })
        })
}

/// Example numbers of a region and type, from libphonenumber's metadata (tests and the demo).
#[must_use]
pub fn example(region: &str, line_type: LineType) -> Option<String> {
    let region = rlibphonenumber::PHONE_NUMBER_UTIL
        .get_supported_regions()
        .find(|r| format!("{r:?}") == region)?;
    let t = match line_type {
        LineType::FixedLine => PhoneNumberType::FixedLine,
        LineType::Mobile => PhoneNumberType::Mobile,
        LineType::FixedLineOrMobile => PhoneNumberType::FixedLineOrMobile,
        LineType::TollFree => PhoneNumberType::TollFree,
        LineType::PremiumRate => PhoneNumberType::PremiumRate,
        LineType::SharedCost => PhoneNumberType::SharedCost,
        LineType::Voip => PhoneNumberType::VoIP,
        LineType::PersonalNumber => PhoneNumberType::PersonalNumber,
        LineType::Pager => PhoneNumberType::Pager,
        LineType::Uan => PhoneNumberType::UAN,
        LineType::Voicemail => PhoneNumberType::VoiceMail,
        LineType::Unknown => PhoneNumberType::Unknown,
    };
    let n = rlibphonenumber::PHONE_NUMBER_UTIL
        .get_example_number_for_type_and_region(region, t)
        .ok()?;
    Some(n.format_as(PhoneNumberFormat::E164).into_owned())
}

/// Every region libphonenumber's metadata knows (ISO codes).
#[must_use]
pub fn regions() -> Vec<String> {
    rlibphonenumber::PHONE_NUMBER_UTIL
        .get_supported_regions()
        .map(|r| format!("{r:?}"))
        .collect()
}
