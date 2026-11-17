//! Random password generator: the rules only (characters, unbiased selection, strength).
//!
//! This crate has no randomness of its own: the caller passes a source of random bytes (the
//! app passes the operating system's secure generator). Selection is unbiased: a random byte is
//! used only when it falls below the largest multiple of the alphabet size that fits in a byte,
//! so every character has exactly the same chance (no modulo bias). "At least one character of
//! each kind" is done by drawing again until the password has one, so every password that meets
//! the rule stays equally likely and the strength shown is exact.
//!
//! Nothing here keeps, prints or logs a password.

use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

/// Shortest password the generator makes.
pub const MIN_LENGTH: u8 = 8;
/// Longest password the generator makes.
pub const MAX_LENGTH: u8 = 128;
/// Length used until the user picks another.
pub const DEFAULT_LENGTH: u8 = 20;
/// Below this length the page shows a short, calm hint.
pub const SHORT_HINT_BELOW: u8 = 12;

const LOWER: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &[u8] = b"0123456789";
/// Symbols most sites accept: no quotes, backslash, spaces or angle brackets.
pub const SYMBOLS: &[u8] = b"!#$%&*+-.:=?@^_~";
/// Characters easy to mistake for one another (O/0, l/1/I).
pub const LOOK_ALIKES: &[u8] = b"O0l1I";

/// Bounds the "at least one of each kind" redraws. Even at the shortest length with every kind
/// on, more than 4 in 10 draws already qualify, so this limit is never reached in practice.
const MAX_ATTEMPTS: u32 = 10_000;

/// The user's choices. Lower-case letters are always used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneratorOptions {
    pub length: u8,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    /// Leave out O, 0, l, 1 and I.
    pub avoid_look_alikes: bool,
    /// Every kind that is turned on appears at least once.
    pub one_of_each: bool,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        Self {
            length: DEFAULT_LENGTH,
            upper: true,
            digits: true,
            symbols: true,
            avoid_look_alikes: false,
            one_of_each: true,
        }
    }
}

/// The kind of a character, used for the guarantee and for display (colour and style).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CharClass {
    Lower,
    Upper,
    Digit,
    Symbol,
}

impl CharClass {
    /// The kind of any character (anything that is not a letter or digit is a symbol).
    #[must_use]
    pub fn of(c: char) -> Self {
        if c.is_ascii_lowercase() {
            Self::Lower
        } else if c.is_ascii_uppercase() {
            Self::Upper
        } else if c.is_ascii_digit() {
            Self::Digit
        } else {
            Self::Symbol
        }
    }
}

/// How the page describes the strength. Thresholds in bits, from the real settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Strength {
    /// Under 64 bits.
    Basic,
    /// 64 to 79 bits.
    Good,
    /// 80 to 127 bits.
    Strong,
    /// 128 bits or more.
    VeryStrong,
}

impl Strength {
    #[must_use]
    pub fn from_bits(bits: u32) -> Self {
        match bits {
            0..64 => Self::Basic,
            64..80 => Self::Good,
            80..128 => Self::Strong,
            _ => Self::VeryStrong,
        }
    }
}

/// The random byte source failed (the operating system gave no random bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GenerateError {
    #[error("no random bytes available")]
    Random,
    #[error("no password met the rules")]
    Attempts,
}

impl GeneratorOptions {
    /// The same choices with the length kept between [`MIN_LENGTH`] and [`MAX_LENGTH`].
    #[must_use]
    pub fn normalized(self) -> Self {
        Self {
            length: self.length.clamp(MIN_LENGTH, MAX_LENGTH),
            ..self
        }
    }

    /// The kinds turned on, each with its characters (look-alikes removed when asked).
    #[must_use]
    pub fn classes(&self) -> Vec<(CharClass, Vec<u8>)> {
        let mut out = vec![(CharClass::Lower, LOWER)];
        if self.upper {
            out.push((CharClass::Upper, UPPER));
        }
        if self.digits {
            out.push((CharClass::Digit, DIGITS));
        }
        if self.symbols {
            out.push((CharClass::Symbol, SYMBOLS));
        }
        out.into_iter()
            .map(|(class, set)| {
                let chars = set
                    .iter()
                    .copied()
                    .filter(|c| !(self.avoid_look_alikes && LOOK_ALIKES.contains(c)))
                    .collect();
                (class, chars)
            })
            .collect()
    }

    /// Every character the generator may pick, in a fixed order.
    #[must_use]
    pub fn alphabet(&self) -> Vec<u8> {
        self.classes().into_iter().flat_map(|(_, c)| c).collect()
    }

    /// Exact guessing strength in bits for a password made with these choices:
    /// `log2` of the number of possible passwords, all equally likely.
    #[must_use]
    pub fn entropy_bits(&self) -> f64 {
        let options = self.normalized();
        let n = options.alphabet().len() as f64;
        let length = i32::from(options.length);
        let mut bits = f64::from(length) * n.log2();
        if options.one_of_each {
            // Inclusion-exclusion over the kinds a password could be missing, as fractions of
            // all passwords: share that contains every kind.
            let sizes: Vec<usize> = options.classes().iter().map(|(_, c)| c.len()).collect();
            let mut share = 0.0_f64;
            for mask in 0_u32..(1 << sizes.len()) {
                let missing: usize = sizes
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, s)| s)
                    .sum();
                let term = ((n - missing as f64) / n).powi(length);
                if mask.count_ones() % 2 == 0 {
                    share += term;
                } else {
                    share -= term;
                }
            }
            bits += share.log2();
        }
        bits
    }

    /// Whole bits, rounded down so the page never overstates.
    #[must_use]
    pub fn whole_bits(&self) -> u32 {
        // In range: at most 128 * log2(78) < 805.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let bits = self.entropy_bits().floor().max(0.0) as u32;
        bits
    }
}

/// Index into an alphabet of `n` characters (1 to 256), or `None` when the byte must be thrown
/// away: bytes at or above the largest multiple of `n` that fits in a byte would favour the
/// first characters.
fn pick(byte: u8, n: usize) -> Option<usize> {
    let byte = usize::from(byte);
    let limit = 256 - (256 % n);
    (byte < limit).then_some(byte % n)
}

/// Makes one password. `random` must fill the buffer with secure random bytes.
///
/// # Errors
/// [`GenerateError::Random`] if the byte source fails; [`GenerateError::Attempts`] if the
/// "one of each" rule was never met (not reachable in practice, see [`MAX_ATTEMPTS`]).
pub fn generate(
    options: &GeneratorOptions,
    random: &mut dyn FnMut(&mut [u8]) -> Result<(), GenerateError>,
) -> Result<Zeroizing<String>, GenerateError> {
    let options = options.normalized();
    let classes = options.classes();
    let alphabet = options.alphabet();
    let n = alphabet.len();
    let length = usize::from(options.length);
    let mut buffer = Zeroizing::new([0_u8; 64]);
    let mut used = buffer.len();

    for _ in 0..MAX_ATTEMPTS {
        let mut password = Zeroizing::new(String::with_capacity(length));
        while password.len() < length {
            if used == buffer.len() {
                random(buffer.as_mut())?;
                used = 0;
            }
            let byte = buffer[used];
            buffer[used] = 0;
            used += 1;
            if let Some(index) = pick(byte, n) {
                password.push(char::from(alphabet[index]));
            }
        }
        let complete = !options.one_of_each
            || classes
                .iter()
                .all(|(_, set)| password.bytes().any(|b| set.contains(&b)));
        if complete {
            buffer.zeroize();
            return Ok(password);
        }
    }
    Err(GenerateError::Attempts)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn defaults_and_bounds() {
        let options = GeneratorOptions::default();
        assert_eq!(options.length, 20);
        assert_eq!(options.alphabet().len(), 26 + 26 + 10 + SYMBOLS.len());
        assert_eq!(
            GeneratorOptions {
                length: 3,
                ..options
            }
            .normalized()
            .length,
            MIN_LENGTH
        );
        assert_eq!(
            GeneratorOptions {
                length: 200,
                ..options
            }
            .normalized()
            .length,
            MAX_LENGTH
        );
    }

    #[test]
    fn strength_thresholds() {
        assert_eq!(Strength::from_bits(63), Strength::Basic);
        assert_eq!(Strength::from_bits(64), Strength::Good);
        assert_eq!(Strength::from_bits(80), Strength::Strong);
        assert_eq!(Strength::from_bits(128), Strength::VeryStrong);
    }

    #[test]
    fn entropy_matches_hand_computation() {
        let lower_only = GeneratorOptions {
            length: 10,
            upper: false,
            digits: false,
            symbols: false,
            avoid_look_alikes: false,
            one_of_each: true,
        };
        // 26^10: one kind only, so the guarantee changes nothing.
        assert!((lower_only.entropy_bits() - 10.0 * 26_f64.log2()).abs() < 1e-9);
        // Two kinds, length 8: 36^8 - 26^8 - 10^8 passwords contain both.
        let two = GeneratorOptions {
            length: 8,
            digits: true,
            ..lower_only
        };
        let exact = (36_f64.powi(8) - 26_f64.powi(8) - 10_f64.powi(8)).log2();
        assert!((two.entropy_bits() - exact).abs() < 1e-9);
        // Without the guarantee: plain 36^8.
        let free = GeneratorOptions {
            one_of_each: false,
            ..two
        };
        assert!((free.entropy_bits() - 8.0 * 36_f64.log2()).abs() < 1e-9);
        assert_eq!(GeneratorOptions::default().whole_bits(), 125);
    }

    #[test]
    fn every_byte_value_maps_evenly_no_modulo_bias() {
        // Over all 256 byte values, every index of every possible alphabet size is hit exactly
        // the same number of times; the rest are thrown away.
        for n in 1..=256 {
            let mut counts = vec![0_usize; n];
            for byte in 0..=255_u8 {
                if let Some(i) = pick(byte, n) {
                    counts[i] += 1;
                }
            }
            assert!(counts.iter().all(|&c| c == 256 / n), "n = {n}");
        }
    }

    #[test]
    fn source_failure_is_reported() {
        let mut failing = |_: &mut [u8]| Err(GenerateError::Random);
        assert_eq!(
            generate(&GeneratorOptions::default(), &mut failing),
            Err(GenerateError::Random)
        );
    }

    #[test]
    fn char_classes() {
        assert_eq!(CharClass::of('a'), CharClass::Lower);
        assert_eq!(CharClass::of('Z'), CharClass::Upper);
        assert_eq!(CharClass::of('7'), CharClass::Digit);
        assert_eq!(CharClass::of('#'), CharClass::Symbol);
    }
}
