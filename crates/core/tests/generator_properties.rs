//! Property tests for the password generator, over thousands of random settings.
//!
//! - the length is always the one asked (within 8–128)
//! - only characters of the kinds turned on, never a look-alike when they are excluded
//! - every kind turned on appears when "one of each" is on
//! - characters come out evenly (chi-square test over a large sample)
//!
//! The byte source is a seeded test generator, not the operating system's: the point is the
//! rules, and a seed makes failures reproducible.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use fastrand::Rng;
use vestige_core::generator::{
    CharClass, GenerateError, GeneratorOptions, LOOK_ALIKES, MAX_LENGTH, MIN_LENGTH, generate,
};

const ITERATIONS: usize = 3_000;

fn source(rng: &mut Rng) -> impl FnMut(&mut [u8]) -> Result<(), GenerateError> + '_ {
    |buf: &mut [u8]| {
        rng.fill(buf);
        Ok(())
    }
}

fn random_options(rng: &mut Rng) -> GeneratorOptions {
    GeneratorOptions {
        // Out-of-range lengths too: they must be clamped.
        length: rng.u8(0..=200),
        upper: rng.bool(),
        digits: rng.bool(),
        symbols: rng.bool(),
        avoid_look_alikes: rng.bool(),
        one_of_each: rng.bool(),
    }
}

#[test]
fn length_kinds_and_guarantee_hold_for_any_settings() {
    let mut settings = Rng::with_seed(7);
    let mut bytes = Rng::with_seed(11);
    for _ in 0..ITERATIONS {
        let options = random_options(&mut settings);
        let password = generate(&options, &mut source(&mut bytes)).unwrap();
        let expected = options.length.clamp(MIN_LENGTH, MAX_LENGTH);
        assert_eq!(
            password.chars().count(),
            usize::from(expected),
            "{options:?}"
        );

        let alphabet = options.alphabet();
        for c in password.bytes() {
            assert!(alphabet.contains(&c), "{options:?}");
            if options.avoid_look_alikes {
                assert!(!LOOK_ALIKES.contains(&c), "{options:?}");
            }
            let class = CharClass::of(char::from(c));
            let allowed = match class {
                CharClass::Lower => true,
                CharClass::Upper => options.upper,
                CharClass::Digit => options.digits,
                CharClass::Symbol => options.symbols,
            };
            assert!(allowed, "{options:?}");
        }
        if options.one_of_each {
            for (class, _) in options.classes() {
                assert!(
                    password.chars().any(|c| CharClass::of(c) == class),
                    "{class:?} missing for {options:?}"
                );
            }
        }
        // Strength is finite and grows with the alphabet: never below the lower-case floor.
        let bits = options.entropy_bits();
        assert!(bits.is_finite() && bits > 0.0);
    }
}

#[test]
fn longer_or_richer_is_never_weaker() {
    let mut settings = Rng::with_seed(3);
    for _ in 0..ITERATIONS {
        let options = random_options(&mut settings).normalized();
        if options.length < MAX_LENGTH {
            let longer = GeneratorOptions {
                length: options.length + 1,
                ..options
            };
            assert!(
                longer.entropy_bits() > options.entropy_bits(),
                "{options:?}"
            );
        }
        if !options.symbols {
            let richer = GeneratorOptions {
                symbols: true,
                ..options
            };
            assert!(
                richer.entropy_bits() > options.entropy_bits(),
                "{options:?}"
            );
        }
    }
}

#[test]
fn characters_come_out_evenly() {
    // Without the guarantee every character must be equally likely: chi-square over
    // 400,000 characters. The bound is far above the 0.999 quantile for these degrees of
    // freedom (about 126 for 77), so a fair generator does not fail it by chance.
    for options in [
        GeneratorOptions {
            one_of_each: false,
            ..GeneratorOptions::default()
        },
        GeneratorOptions {
            one_of_each: false,
            avoid_look_alikes: true,
            symbols: false,
            ..GeneratorOptions::default()
        },
    ] {
        let mut bytes = Rng::with_seed(42);
        let alphabet = options.alphabet();
        let mut counts = [0_u64; 256];
        let mut total = 0_u64;
        while total < 400_000 {
            let password = generate(&options, &mut source(&mut bytes)).unwrap();
            for c in password.bytes() {
                counts[usize::from(c)] += 1;
                total += 1;
            }
        }
        let expected = total as f64 / alphabet.len() as f64;
        let chi: f64 = alphabet
            .iter()
            .map(|&c| {
                let d = counts[usize::from(c)] as f64 - expected;
                d * d / expected
            })
            .sum();
        let dof = (alphabet.len() - 1) as f64;
        assert!(
            chi < dof * 1.8,
            "chi-square {chi} for {} characters",
            alphabet.len()
        );
    }
}
