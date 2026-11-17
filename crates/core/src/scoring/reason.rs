//! Plain-language reasons, as translation keys plus arguments. The text itself lives in the
//! `vestige-i18n` crate (fr-CA and en-CA), which renders a [`Reason`] into a sentence.

use super::BreachRef;
use crate::BreachDate;

/// One translatable reason. Each variant maps to one Fluent message id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReasonKey {
    DataPasswords,
    DataFinancial,
    DataGovernmentId,
    DataSensitive,
    DataPhone,
    DataAddress,
    DataBirthDate,
    DataName,
    DataUsername,
    DataLocation,
    PasswordExposed,
    PasswordCommon,
    RecentUnder1Year,
    Recent1To2Years,
    Recent2To4Years,
    Recent4To8Years,
    BreachListed,
    ProfilePublic,
    ProfileSensitive,
}

impl ReasonKey {
    pub const ALL: [Self; 19] = [
        Self::DataPasswords,
        Self::DataFinancial,
        Self::DataGovernmentId,
        Self::DataSensitive,
        Self::DataPhone,
        Self::DataAddress,
        Self::DataBirthDate,
        Self::DataName,
        Self::DataUsername,
        Self::DataLocation,
        Self::PasswordExposed,
        Self::PasswordCommon,
        Self::RecentUnder1Year,
        Self::Recent1To2Years,
        Self::Recent2To4Years,
        Self::Recent4To8Years,
        Self::BreachListed,
        Self::ProfilePublic,
        Self::ProfileSensitive,
    ];

    /// Fluent message id.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::DataPasswords => "reason-data-passwords",
            Self::DataFinancial => "reason-data-financial",
            Self::DataGovernmentId => "reason-data-government-id",
            Self::DataSensitive => "reason-data-sensitive",
            Self::DataPhone => "reason-data-phone",
            Self::DataAddress => "reason-data-address",
            Self::DataBirthDate => "reason-data-birth-date",
            Self::DataName => "reason-data-name",
            Self::DataUsername => "reason-data-username",
            Self::DataLocation => "reason-data-location",
            Self::PasswordExposed => "reason-password-exposed",
            Self::PasswordCommon => "reason-password-common",
            Self::RecentUnder1Year => "reason-recent-under-1-year",
            Self::Recent1To2Years => "reason-recent-1-to-2-years",
            Self::Recent2To4Years => "reason-recent-2-to-4-years",
            Self::Recent4To8Years => "reason-recent-4-to-8-years",
            Self::BreachListed => "reason-breach-listed",
            Self::ProfilePublic => "reason-profile-public",
            Self::ProfileSensitive => "reason-profile-sensitive",
        }
    }

    /// Argument names the message expects (checked by the i18n tests).
    #[must_use]
    pub fn arg_names(self) -> &'static [&'static str] {
        match self {
            Self::DataPasswords
            | Self::DataFinancial
            | Self::DataGovernmentId
            | Self::DataSensitive
            | Self::DataPhone
            | Self::DataAddress
            | Self::DataBirthDate
            | Self::DataName
            | Self::DataUsername
            | Self::DataLocation => &["count", "breaches"],
            Self::PasswordExposed | Self::PasswordCommon => &["count"],
            Self::RecentUnder1Year
            | Self::Recent1To2Years
            | Self::Recent2To4Years
            | Self::Recent4To8Years
            | Self::BreachListed => &["breach", "date"],
            Self::ProfilePublic | Self::ProfileSensitive => &["site"],
        }
    }
}

/// A value passed into a translated message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReasonArg {
    /// A number (drives plural forms; rendered with locale digit grouping).
    Count(u64),
    /// Already-final text such as a breach or site name.
    Text(String),
    /// A list of names, rendered as "A, B, C and 2 more" in the active language.
    List(Vec<String>),
    /// Breach names; unverified ones are labelled "unverified" in the active language.
    Breaches(Vec<BreachRef>),
    /// A breach date, or unknown.
    Date(Option<BreachDate>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    pub key: ReasonKey,
    pub args: Vec<(&'static str, ReasonArg)>,
    /// Extra sentences appended after the main one (e.g. the unverified note).
    pub notes: Vec<ReasonNote>,
}

/// A short extra sentence attached to a reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReasonNote {
    /// The breach is not verified: counted at reduced weight.
    UnverifiedBreach,
    /// The data was only seen in unverified breaches: counted at reduced weight.
    UnverifiedOnly,
}

impl ReasonNote {
    pub const ALL: [Self; 2] = [Self::UnverifiedBreach, Self::UnverifiedOnly];

    /// Fluent message id.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::UnverifiedBreach => "note-unverified-breach",
            Self::UnverifiedOnly => "note-unverified-only",
        }
    }
}
