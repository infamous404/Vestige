//! Data kinds that carry points, mapped from normalised [`DataClass`]es.

use serde::{Deserialize, Serialize};

use super::ReasonKey;
use crate::DataClass;

/// A kind of exposed data that adds to the score. Declaration order is the tie-break order
/// when two kinds have the same weight, so explanations are stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposureKind {
    /// Passwords, hints, security answers, tokens.
    Passwords,
    /// Card, bank, credit and transaction data.
    Financial,
    /// SIN/SSN, passport, driver's licence, other government IDs.
    GovernmentId,
    /// Health, sexual orientation, religion, ethnicity, private messages, biometrics, and
    /// membership of a breach flagged as sensitive.
    Sensitive,
    Phone,
    Address,
    BirthDate,
    Name,
    Username,
    /// IP address or geographic location.
    Location,
}

impl ExposureKind {
    pub const ALL: [Self; 10] = [
        Self::Passwords,
        Self::Financial,
        Self::GovernmentId,
        Self::Sensitive,
        Self::Phone,
        Self::Address,
        Self::BirthDate,
        Self::Name,
        Self::Username,
        Self::Location,
    ];

    /// `None` for data that does not add points on its own (email address, gender, employer…).
    /// The email address is covered by the breach count factor.
    #[must_use]
    pub fn from_data_class(class: &DataClass) -> Option<Self> {
        use DataClass as D;
        Some(match class {
            D::Passwords | D::PasswordHints | D::SecurityQuestions | D::AuthTokens => {
                Self::Passwords
            }
            D::CreditCards
            | D::PartialCreditCards
            | D::BankAccounts
            | D::CreditStatus
            | D::FinancialRecords => Self::Financial,
            D::GovernmentIds
            | D::SocialInsuranceNumbers
            | D::PassportNumbers
            | D::DriversLicences => Self::GovernmentId,
            D::HealthInformation
            | D::SexualOrientation
            | D::Religion
            | D::Ethnicity
            | D::PrivateMessages
            | D::Biometrics => Self::Sensitive,
            D::PhoneNumbers => Self::Phone,
            D::PhysicalAddresses => Self::Address,
            D::DatesOfBirth => Self::BirthDate,
            D::Names => Self::Name,
            D::Usernames => Self::Username,
            D::IpAddresses | D::GeographicLocations => Self::Location,
            D::EmailAddresses
            | D::Genders
            | D::Photos
            | D::Employers
            | D::JobTitles
            | D::SocialMediaProfiles
            | D::DeviceInformation
            | D::Purchases
            | D::Other(_) => return None,
        })
    }

    #[must_use]
    pub fn reason_key(self) -> ReasonKey {
        match self {
            Self::Passwords => ReasonKey::DataPasswords,
            Self::Financial => ReasonKey::DataFinancial,
            Self::GovernmentId => ReasonKey::DataGovernmentId,
            Self::Sensitive => ReasonKey::DataSensitive,
            Self::Phone => ReasonKey::DataPhone,
            Self::Address => ReasonKey::DataAddress,
            Self::BirthDate => ReasonKey::DataBirthDate,
            Self::Name => ReasonKey::DataName,
            Self::Username => ReasonKey::DataUsername,
            Self::Location => ReasonKey::DataLocation,
        }
    }
}

impl ExposureKind {
    /// Fluent message id of the short lowercase label ("phone numbers").
    #[must_use]
    pub fn label_message_id(self) -> &'static str {
        match self {
            Self::Passwords => "kind-passwords",
            Self::Financial => "kind-financial",
            Self::GovernmentId => "kind-government-id",
            Self::Sensitive => "kind-sensitive",
            Self::Phone => "kind-phone",
            Self::Address => "kind-address",
            Self::BirthDate => "kind-birth-date",
            Self::Name => "kind-name",
            Self::Username => "kind-username",
            Self::Location => "kind-location",
        }
    }

    /// Fluent message id of the "Key exposures" bullet for this kind.
    #[must_use]
    pub fn key_exposure_message_id(self) -> &'static str {
        match self {
            Self::Passwords => "key-exposure-passwords",
            Self::Financial => "key-exposure-financial",
            Self::GovernmentId => "key-exposure-government-id",
            Self::Sensitive => "key-exposure-sensitive",
            Self::Phone => "key-exposure-phone",
            Self::Address => "key-exposure-address",
            Self::BirthDate => "key-exposure-birth-date",
            Self::Name => "key-exposure-name",
            Self::Username => "key-exposure-username",
            Self::Location => "key-exposure-location",
        }
    }
}
