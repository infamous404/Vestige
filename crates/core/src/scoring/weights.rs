//! Every number that influences the score lives here, and only here.
//!
//! Documented in `docs/scoring.md`; a test fails if the two drift apart. When changing any value,
//! bump [`ScoringWeights::version`] so stored scores record which weights produced them.

use super::ExposureKind;

/// Hard ceiling of the score.
pub const MAX_SCORE: u8 = 100;

/// Diminishing returns: percent applied to the 1st, 2nd, 3rd… item of a factor (items sorted
/// by base points, highest first). The last value repeats for further items.
///
/// Must be non-empty, non-increasing, and at most 100; this keeps the score monotonic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decay(pub &'static [u8]);

impl Decay {
    #[must_use]
    pub fn percent(self, rank: usize) -> u8 {
        self.0.get(rank).or(self.0.last()).copied().unwrap_or(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoringWeights {
    /// Bump on any change. Stored with every score.
    pub version: u16,
    pub exposed_data: ExposedDataWeights,
    pub exposed_password: ExposedPasswordWeights,
    pub recency: RecencyWeights,
    pub breach_count: BreachCountWeights,
    /// Confirmed public profiles from the username check (step 4). Sensitive categories:
    /// [`crate::profile::SENSITIVE_CATEGORIES`].
    pub public_profiles: PublicProfileWeights,
    /// One rule for unverified breaches: every item that comes *only* from unverified breaches
    /// counts at this percentage of its base points (per-breach items in breach count and
    /// recency; data kinds no verified breach confirms). Unverified breaches are never hidden.
    pub unverified_percent: u8,
    pub levels: LevelThresholds,
}

/// Points per kind of exposed data (counted once per kind, across all breaches).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposedDataWeights {
    pub passwords: u16,
    pub financial: u16,
    pub government_id: u16,
    pub sensitive: u16,
    pub phone: u16,
    pub address: u16,
    pub birth_date: u16,
    pub name: u16,
    pub username: u16,
    pub location: u16,
    pub decay: Decay,
    pub cap: u16,
}

impl ExposedDataWeights {
    #[must_use]
    pub fn weight(&self, kind: ExposureKind) -> u16 {
        match kind {
            ExposureKind::Passwords => self.passwords,
            ExposureKind::Financial => self.financial,
            ExposureKind::GovernmentId => self.government_id,
            ExposureKind::Sensitive => self.sensitive,
            ExposureKind::Phone => self.phone,
            ExposureKind::Address => self.address,
            ExposureKind::BirthDate => self.birth_date,
            ExposureKind::Name => self.name,
            ExposureKind::Username => self.username,
            ExposureKind::Location => self.location,
        }
    }
}

/// Points per password found in Pwned Passwords.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposedPasswordWeights {
    /// Seen at least once.
    pub exposed: u16,
    /// Seen at least `common_threshold` times (on attackers' first-try lists).
    pub common: u16,
    pub common_threshold: u64,
    pub decay: Decay,
    pub cap: u16,
}

/// Points per breach by age at scan time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecencyWeights {
    pub under_1_year: u16,
    pub from_1_to_2_years: u16,
    pub from_2_to_4_years: u16,
    pub from_4_to_8_years: u16,
    pub older: u16,
    pub unknown_date: u16,
    pub decay: Decay,
    pub cap: u16,
}

/// Points per breach the email appears in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreachCountWeights {
    pub per_breach: u16,
    pub decay: Decay,
    pub cap: u16,
}

/// Points per confirmed public profile. Uncertain results never add points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicProfileWeights {
    pub per_profile: u16,
    pub sensitive_profile: u16,
    pub decay: Decay,
    pub cap: u16,
}

/// Score → level. Low below `medium_from`, High from `high_from`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelThresholds {
    pub medium_from: u8,
    pub high_from: u8,
}

impl ScoringWeights {
    /// The weights Vestige ships with. See `docs/scoring.md` for the rationale.
    pub const DEFAULT: Self = Self {
        version: 3,
        exposed_data: ExposedDataWeights {
            passwords: 14,
            financial: 14,
            government_id: 14,
            sensitive: 14,
            phone: 7,
            address: 7,
            birth_date: 7,
            name: 3,
            username: 3,
            location: 2,
            decay: Decay(&[100, 75, 50, 40, 30, 20, 10]),
            cap: 40,
        },
        exposed_password: ExposedPasswordWeights {
            exposed: 25,
            common: 30,
            common_threshold: 1_000,
            decay: Decay(&[100, 50, 25]),
            cap: 30,
        },
        recency: RecencyWeights {
            under_1_year: 10,
            from_1_to_2_years: 6,
            from_2_to_4_years: 3,
            from_4_to_8_years: 1,
            older: 0,
            unknown_date: 0,
            decay: Decay(&[100, 50, 25, 10]),
            cap: 15,
        },
        breach_count: BreachCountWeights {
            per_breach: 6,
            decay: Decay(&[100, 70, 50, 35, 25, 15, 10]),
            cap: 20,
        },
        public_profiles: PublicProfileWeights {
            per_profile: 2,
            sensitive_profile: 6,
            decay: Decay(&[100, 80, 60, 40, 20]),
            cap: 15,
        },
        unverified_percent: 50,
        levels: LevelThresholds {
            medium_from: 30,
            high_from: 60,
        },
    };
}

impl Default for ScoringWeights {
    fn default() -> Self {
        Self::DEFAULT
    }
}
