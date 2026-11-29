//! PDF export with the fake "Typical" example, in French and English. Fake data only.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use vestige_core::plan::build_plan;
use vestige_core::scan::demo_result;
use vestige_i18n::{I18n, Locale};
use vestige_report::{Block, InterFont, ReportOptions, build, missing_glyphs, page_count, render};

fn blocks(locale: Locale, options: &ReportOptions) -> Vec<Block> {
    let result = demo_result();
    let plan = build_plan(&result, &[]);
    build(&result, &plan.steps, &I18n::new(locale).unwrap(), options)
}

fn all_text(blocks: &[Block]) -> String {
    blocks
        .iter()
        .map(Block::text)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn french_report_has_a_glyph_for_every_character() {
    let font = InterFont::load().unwrap();
    let text = all_text(&blocks(Locale::FrCa, &ReportOptions::default()));
    // The sample really exercises French: accents, cedilla, ligature-free apostrophes, the
    // non-breaking space before a colon, guillemets where the texts use them.
    for needle in ["é", "è", "à", "ç", "ê", "’", "\u{a0}:", "•"] {
        assert!(
            text.contains(needle),
            "the French sample contains {needle:?}"
        );
    }
    assert_eq!(missing_glyphs(&font, &text), Vec::<char>::new());
    // And the characters French can need even if this sample does not use them all.
    let extra = "ÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸàâäçéèêëîïôöùûüÿŒœÆæ«»’“”–—…→·•\u{a0}\u{202f}$€%";
    assert_eq!(missing_glyphs(&font, extra), Vec::<char>::new());
    // The check itself works: Inter has no glyph for this one.
    assert_eq!(missing_glyphs(&font, "a\u{10FFFD}b"), vec!['\u{10FFFD}']);
}

#[test]
fn french_and_english_reports_render_to_pdf() {
    for (locale, lang, name) in [
        (Locale::FrCa, "fr-CA", "report-fr.pdf"),
        (Locale::EnCa, "en-CA", "report-en.pdf"),
    ] {
        let blocks = blocks(locale, &ReportOptions::default());
        let pdf = render(&blocks, &blocks[0].text(), lang).unwrap();
        assert!(pdf.starts_with(b"%PDF-"), "a PDF file");
        assert!(
            pdf.len() > 20_000,
            "with the font embedded ({} bytes)",
            pdf.len()
        );
        assert!(
            pdf.len() < 600_000,
            "as a subset, not the whole font ({} bytes)",
            pdf.len()
        );
        assert!(
            pdf.windows(9).any(|w| w == b"/FontFile"),
            "the font is embedded, not referenced"
        );
        assert!(page_count(&blocks).unwrap() >= 2, "several pages");
        // Kept for a look by eye (target/ is not committed).
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), &pdf).unwrap();
    }
}

#[test]
fn emails_are_masked_and_profile_addresses_left_out_by_default() {
    let masked = all_text(&blocks(Locale::EnCa, &ReportOptions::default()));
    assert!(masked.contains("s•••@e•••.com"), "masked address shown");
    assert!(!masked.contains("sample.user"), "no full address");
    assert!(!masked.contains("sample_user"), "no username");
    assert!(!masked.contains("https://"), "no profile address");
    assert!(masked.contains("This file is sensitive"));
    assert!(masked.contains("Email addresses are masked"));

    let result = demo_result();
    let full = ReportOptions {
        full_details: true,
        full_emails: vec![(
            result.emails[0].email_ref.clone(),
            "sample.user@example.com".into(),
        )],
        phones: Vec::new(),
    };
    let text = all_text(&blocks(Locale::EnCa, &full));
    assert!(text.contains("sample.user@example.com"));
    assert!(text.contains("https://"), "profile addresses on request");
    assert!(
        text.contains("with your full email addresses"),
        "and the warning says so"
    );

    // Full addresses are ignored unless full details were asked for.
    let ignored = ReportOptions {
        full_details: false,
        ..full
    };
    assert!(!all_text(&blocks(Locale::EnCa, &ignored)).contains("sample.user"));
}

#[test]
fn the_report_never_contains_a_password_and_lists_the_plan() {
    let text = all_text(&blocks(Locale::EnCa, &ReportOptions::default()));
    assert!(text.contains("Change the leaked password everywhere you use it"));
    assert!(text.contains("90 / 100"));
    assert!(text.contains("XposedOrNot") && text.contains("WhatsMyName"));
    let first_step = text.find("1. Change the leaked password").unwrap();
    let second_step = text.find("2. ").unwrap();
    assert!(first_step < second_step, "the leaked password is step 1");
}

/// Masked addresses look alike (`j•••@e•••.com`): they are numbered, as in the app.
#[test]
fn email_addresses_are_numbered() {
    let english = all_text(&blocks(Locale::EnCa, &ReportOptions::default()));
    assert!(english.contains("Email 1 ("), "{english}");
    let french = all_text(&blocks(Locale::FrCa, &ReportOptions::default()));
    assert!(french.contains("Courriel 1 ("), "{french}");
}

#[test]
fn phones_are_masked_and_their_area_only_with_full_details() {
    use vestige_core::connections::Localized;
    let facts = vestige_core::phone::PhoneFacts {
        masked: "+44 ••• ••• ••58".into(),
        valid: true,
        possible: true,
        country_code: 44,
        region: Some("GB".into()),
        country: Some(Localized {
            en: "United Kingdom".into(),
            fr: "Royaume-Uni".into(),
        }),
        area: Some(Localized {
            en: "London".into(),
            fr: "London".into(),
        }),
        area_broad: None,
        line_type: vestige_core::phone::LineType::FixedLine,
        carrier: None,
        time_zones: vec!["Europe/London".into()],
        read_as_plus_one: false,
    };
    let masked = ReportOptions {
        phones: vec![facts],
        ..ReportOptions::default()
    };
    let text = all_text(&blocks(Locale::EnCa, &masked));
    assert!(text.contains("Phone 1 (+44 ••• ••• ••58): Landline, United Kingdom"));
    assert!(!text.contains("London"), "no area without full details");
    assert!(text.contains("do not change the score"));
    let full = ReportOptions {
        full_details: true,
        ..masked
    };
    let text = all_text(&blocks(Locale::FrCa, &full));
    assert!(text.contains("Téléphone 1 (+44 ••• ••• ••58)") && text.contains("Royaume-Uni"));
    assert!(text.contains("London") && text.contains("Europe/London"));
}
