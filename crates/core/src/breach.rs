//! Data breach models, normalised across providers.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::ProviderId;

/// One data breach the user's email appears in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Breach {
    /// Provider-stable identifier (usually the breach name), used for de-duplication.
    pub id: String,
    /// Human-readable name of the breached service.
    pub title: String,
    pub domain: Option<String>,
    /// When the breach happened (not when it was published).
    pub date: Option<BreachDate>,
    /// Number of accounts in the breach, if known.
    pub records: Option<u64>,
    /// Kinds of data exposed, normalised.
    pub data_classes: Vec<DataClass>,
    /// Provider's description. May contain simple HTML; render as escaped text.
    pub description: Option<String>,
    pub password_risk: PasswordRisk,
    pub verified: bool,
    /// The breach itself reveals something sensitive (e.g. membership of an adult site).
    pub sensitive: bool,
    pub industry: Option<String>,
    /// Which provider reported it.
    pub source: ProviderId,
}

impl Breach {
    /// True if any exposed data class falls in the given category.
    #[must_use]
    pub fn exposes(&self, category: DataCategory) -> bool {
        self.data_classes.iter().any(|c| c.category() == category)
    }
}

/// How the breached service stored passwords, as reported by the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PasswordRisk {
    PlainText,
    EasyToCrack,
    StrongHash,
    Unknown,
}

impl PasswordRisk {
    /// Lenient parse of provider strings such as `"plaintext"`, `"easytocrack"`, `"hardtocrack"`.
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match normalise(raw).as_str() {
            "plaintext" => Self::PlainText,
            "easytocrack" | "weakhash" => Self::EasyToCrack,
            "hardtocrack" | "stronghash" => Self::StrongHash,
            _ => Self::Unknown,
        }
    }
}

/// Year, optionally month and day. Providers report dates at different precisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BreachDate {
    pub year: u16,
    pub month: Option<u8>,
    pub day: Option<u8>,
}

impl BreachDate {
    /// Parses `"2015"`, `"2015-03"`, `"2015-03-01"` and ISO-8601 timestamps
    /// like `"2015-03-01T00:00:00+00:00"`. Returns `None` for anything else.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let date_part = raw.trim().split(['T', ' ']).next()?;
        let mut it = date_part.split('-');
        let year: u16 = it.next()?.parse().ok()?;
        if !(1970..=2200).contains(&year) {
            return None;
        }
        let month = match it.next() {
            Some(m) => Some(m.parse::<u8>().ok().filter(|m| (1..=12).contains(m))?),
            None => None,
        };
        let day = match it.next() {
            Some(d) => Some(d.parse::<u8>().ok().filter(|d| (1..=31).contains(d))?),
            None => None,
        };
        if it.next().is_some() {
            return None;
        }
        Some(Self { year, month, day })
    }
}

impl fmt::Display for BreachDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.month, self.day) {
            (Some(m), Some(d)) => write!(f, "{:04}-{m:02}-{d:02}", self.year),
            (Some(m), None) => write!(f, "{:04}-{m:02}", self.year),
            _ => write!(f, "{:04}", self.year),
        }
    }
}

/// Broad grouping of exposed data, used by scoring and the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataCategory {
    /// Passwords, hints, security answers, tokens.
    Credentials,
    /// Card or bank data, credit information.
    Financial,
    /// Government identifiers (SIN/SSN, passport, driver's licence).
    GovernmentId,
    /// Health, sexual orientation, religion, ethnicity, private messages, biometrics.
    SensitivePersonal,
    /// Email, phone, postal address.
    Contact,
    /// Name, date of birth, gender, photos.
    Identity,
    /// IP address, geographic location.
    Location,
    /// Employer, job title, education, social profiles, purchases, device info, etc.
    Other,
}

/// A normalised kind of exposed data. Unknown provider labels are kept verbatim in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataClass {
    Passwords,
    PasswordHints,
    SecurityQuestions,
    AuthTokens,
    CreditCards,
    PartialCreditCards,
    BankAccounts,
    CreditStatus,
    /// Transactions, balances, income.
    FinancialRecords,
    GovernmentIds,
    SocialInsuranceNumbers,
    PassportNumbers,
    DriversLicences,
    HealthInformation,
    SexualOrientation,
    Religion,
    Ethnicity,
    PrivateMessages,
    Biometrics,
    EmailAddresses,
    PhoneNumbers,
    PhysicalAddresses,
    Names,
    Usernames,
    DatesOfBirth,
    Genders,
    Photos,
    IpAddresses,
    GeographicLocations,
    Employers,
    JobTitles,
    SocialMediaProfiles,
    DeviceInformation,
    Purchases,
    Other(String),
}

impl DataClass {
    /// Maps a provider label (e.g. `"Email addresses"`, `"Phone numbers"`) to a class.
    /// Matching is case- and punctuation-insensitive.
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        // Some providers prefix labels with emoji; `normalise` keeps only ASCII alphanumerics.
        match normalise(raw).as_str() {
            "passwords" | "password" | "historicalpasswords" => Self::Passwords,
            "passwordhints" => Self::PasswordHints,
            "securityquestionsandanswers" | "securityquestions" => Self::SecurityQuestions,
            "authtokens" | "sessiontokens" => Self::AuthTokens,
            "creditcards" | "creditcardnumbers" | "creditcardcvv" | "creditcarddetails" => {
                Self::CreditCards
            }
            "partialcreditcarddata" => Self::PartialCreditCards,
            "bankaccountnumbers" | "bankaccounts" => Self::BankAccounts,
            "creditstatusinformation" => Self::CreditStatus,
            "financialtransactions" | "accountbalances" | "incomelevels" => Self::FinancialRecords,
            "governmentissuedids"
            | "governmentids"
            | "partialgovernmentissuedids"
            | "nationalids" => Self::GovernmentIds,
            "socialsecuritynumbers" | "socialinsurancenumbers" => Self::SocialInsuranceNumbers,
            "passportnumbers" => Self::PassportNumbers,
            "driverslicenses" | "driverslicences" => Self::DriversLicences,
            "healthinsuranceinformation" | "medicalrecords" | "healthinformation" => {
                Self::HealthInformation
            }
            "sexualorientations" | "sexualpreferences" => Self::SexualOrientation,
            "religions" => Self::Religion,
            "ethnicities" | "races" => Self::Ethnicity,
            "privatemessages" | "chatlogs" | "emailmessages" => Self::PrivateMessages,
            "biometricdata" => Self::Biometrics,
            "emailaddresses" | "emails" | "email" => Self::EmailAddresses,
            "phonenumbers" | "phone" => Self::PhoneNumbers,
            "physicaladdresses" | "addresses" => Self::PhysicalAddresses,
            "names" | "name" | "fullnames" => Self::Names,
            "usernames" | "username" | "instantmessengeridentities" => Self::Usernames,
            "datesofbirth" | "dob" => Self::DatesOfBirth,
            "genders" | "gender" => Self::Genders,
            "profilephotos" | "photos" | "avatars" => Self::Photos,
            "ipaddresses" | "ip" => Self::IpAddresses,
            "geographiclocations" | "locations" => Self::GeographicLocations,
            "employers" => Self::Employers,
            "jobtitles" => Self::JobTitles,
            "socialmediaprofiles" => Self::SocialMediaProfiles,
            "deviceinformation" | "browseruseragentdetails" | "browseruseragents" => {
                Self::DeviceInformation
            }
            "purchases" | "purchasinghabits" => Self::Purchases,
            _ => Self::Other(raw.trim().to_owned()),
        }
    }

    #[must_use]
    pub fn category(&self) -> DataCategory {
        use DataCategory as C;
        match self {
            Self::Passwords | Self::PasswordHints | Self::SecurityQuestions | Self::AuthTokens => {
                C::Credentials
            }
            Self::CreditCards
            | Self::PartialCreditCards
            | Self::BankAccounts
            | Self::CreditStatus
            | Self::FinancialRecords => C::Financial,
            Self::GovernmentIds
            | Self::SocialInsuranceNumbers
            | Self::PassportNumbers
            | Self::DriversLicences => C::GovernmentId,
            Self::HealthInformation
            | Self::SexualOrientation
            | Self::Religion
            | Self::Ethnicity
            | Self::PrivateMessages
            | Self::Biometrics => C::SensitivePersonal,
            Self::EmailAddresses | Self::PhoneNumbers | Self::PhysicalAddresses => C::Contact,
            Self::Names | Self::Usernames | Self::DatesOfBirth | Self::Genders | Self::Photos => {
                C::Identity
            }
            Self::IpAddresses | Self::GeographicLocations => C::Location,
            Self::Employers
            | Self::JobTitles
            | Self::SocialMediaProfiles
            | Self::DeviceInformation
            | Self::Purchases
            | Self::Other(_) => C::Other,
        }
    }
}

/// Lowercase ASCII alphanumerics only (drops spaces, punctuation, emoji).
fn normalise(raw: &str) -> String {
    raw.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dates_at_any_precision() {
        let y = BreachDate::parse("2015").unwrap();
        assert_eq!((y.year, y.month, y.day), (2015, None, None));
        let full = BreachDate::parse("2022-09-01T00:00:00+00:00").unwrap();
        assert_eq!((full.year, full.month, full.day), (2022, Some(9), Some(1)));
        assert_eq!(
            BreachDate::parse("2019-06-30").unwrap().to_string(),
            "2019-06-30"
        );
        assert_eq!(BreachDate::parse("2019-06").unwrap().to_string(), "2019-06");
    }

    #[test]
    fn rejects_garbage_dates() {
        for bad in [
            "",
            "unknown",
            "15",
            "2015-13-01",
            "2015-01-32",
            "1800",
            "2015-01-01-01",
        ] {
            assert_eq!(BreachDate::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn maps_provider_labels() {
        assert_eq!(
            DataClass::parse("Email addresses"),
            DataClass::EmailAddresses
        );
        assert_eq!(DataClass::parse("  PASSWORDS "), DataClass::Passwords);
        assert_eq!(DataClass::parse("Dates of birth"), DataClass::DatesOfBirth);
        assert_eq!(
            DataClass::parse("📞 Phone numbers"),
            DataClass::PhoneNumbers
        );
        assert_eq!(
            DataClass::parse("Security questions and answers"),
            DataClass::SecurityQuestions
        );
        // Labels seen in live XposedOrNot data.
        assert_eq!(
            DataClass::parse("Partial government issued IDs"),
            DataClass::GovernmentIds
        );
        assert_eq!(
            DataClass::parse("Credit card details"),
            DataClass::CreditCards
        );
        assert_eq!(
            DataClass::parse("Account balances"),
            DataClass::FinancialRecords
        );
        assert_eq!(
            DataClass::parse("Browser user agents"),
            DataClass::DeviceInformation
        );
        assert_eq!(
            DataClass::parse("Spoken languages"),
            DataClass::Other("Spoken languages".into())
        );
    }

    #[test]
    fn categories() {
        assert_eq!(DataClass::Passwords.category(), DataCategory::Credentials);
        assert_eq!(DataClass::CreditCards.category(), DataCategory::Financial);
        assert_eq!(
            DataClass::SocialInsuranceNumbers.category(),
            DataCategory::GovernmentId
        );
        assert_eq!(
            DataClass::HealthInformation.category(),
            DataCategory::SensitivePersonal
        );
        assert_eq!(DataClass::PhoneNumbers.category(), DataCategory::Contact);
        assert_eq!(DataClass::Other("x".into()).category(), DataCategory::Other);
    }

    #[test]
    fn password_risk_labels() {
        assert_eq!(PasswordRisk::parse("plaintext"), PasswordRisk::PlainText);
        assert_eq!(
            PasswordRisk::parse("easytocrack"),
            PasswordRisk::EasyToCrack
        );
        assert_eq!(PasswordRisk::parse("hardtocrack"), PasswordRisk::StrongHash);
        assert_eq!(PasswordRisk::parse("???"), PasswordRisk::Unknown);
    }
}
