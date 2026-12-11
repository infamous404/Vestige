//! fr-CA and en-CA must stay complete and in sync, and every score reason must render cleanly.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::fmt::Write as _;

use fluent_bundle::FluentResource;
use fluent_syntax::ast::Entry;
use vestige_core::BreachDate;
use vestige_core::explain::{Explainer as _, Subject};
use vestige_core::report::{KeyExposure as Exposure, ReportSummary};
use vestige_core::scoring::{
    BreachRef, Factor, Level, Reason, ReasonArg, ReasonKey, ReasonNote, ScoringWeights, examples,
    score,
};
use vestige_i18n::{I18n, Locale};

/// The tests go through the same boundary as the app.
trait ExplainExt {
    fn explain_summary(&self, summary: &ReportSummary) -> String;
    fn explain_key_exposure(&self, exposure: &Exposure) -> String;
}

impl ExplainExt for I18n {
    fn explain_summary(&self, summary: &ReportSummary) -> String {
        self.explain(Subject::Summary(summary))
    }
    fn explain_key_exposure(&self, exposure: &Exposure) -> String {
        self.explain(Subject::KeyExposure(exposure))
    }
}

const DOCS: &str = include_str!("../../../docs/scoring.md");

fn message_ids(locale: Locale) -> BTreeSet<String> {
    let resource = FluentResource::try_new(locale.source().to_owned()).unwrap();
    resource
        .entries()
        .filter_map(|e| match e {
            Entry::Message(m) => Some(m.id.name.to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn every_locale_parses() {
    for locale in Locale::ALL {
        I18n::new(locale).unwrap_or_else(|e| panic!("{e}"));
    }
}

#[test]
fn both_languages_define_the_same_messages() {
    let fr = message_ids(Locale::FrCa);
    let en = message_ids(Locale::EnCa);
    let only_fr: Vec<_> = fr.difference(&en).collect();
    let only_en: Vec<_> = en.difference(&fr).collect();
    assert!(
        only_fr.is_empty() && only_en.is_empty(),
        "only in fr: {only_fr:?}; only in en: {only_en:?}"
    );
}

/// Sample arguments for a reason key, with `count` chosen to exercise plural forms.
fn sample_reason(key: ReasonKey, count: u64) -> Reason {
    let args = key
        .arg_names()
        .iter()
        .map(|name| {
            let value = match *name {
                "count" => ReasonArg::Count(count),
                "breaches" => ReasonArg::Breaches(
                    (1..=count)
                        .map(|i| BreachRef {
                            title: format!("FakeBreach{i}"),
                            verified: true,
                        })
                        .collect(),
                ),
                "breach" => ReasonArg::Breaches(vec![BreachRef {
                    title: "FakeBreach1".into(),
                    verified: true,
                }]),
                "date" => ReasonArg::Date(BreachDate::parse("2025-03")),
                _ => ReasonArg::Text("ExampleSite".into()),
            };
            (*name, value)
        })
        .collect();
    Reason {
        key,
        args,
        notes: Vec::new(),
    }
}

#[test]
fn every_reason_renders_in_both_languages() {
    for locale in Locale::ALL {
        let i18n = I18n::new(locale).unwrap();
        for key in ReasonKey::ALL {
            for count in [1, 2, 5, 3_120] {
                let text = i18n
                    .try_reason(&sample_reason(key, count))
                    .unwrap_or_else(|e| panic!("{} {key:?}: {e}", locale.tag()));
                assert!(!text.contains('{') && !text.contains('$'), "{text}");
                assert!(text.len() > 20, "suspiciously short: {text}");
            }
        }
    }
}

#[test]
fn factors_levels_and_fragments_exist() {
    for locale in Locale::ALL {
        let i18n = I18n::new(locale).unwrap();
        for f in Factor::ALL {
            i18n.try_text(f.message_id(), None).unwrap();
            i18n.try_text(f.help_message_id(), None).unwrap();
        }
        for l in Level::ALL {
            i18n.try_text(l.message_id(), None).unwrap();
        }
        assert!(i18n.has("date-unknown") && i18n.has("list-and-more"));
    }
}

#[test]
fn plurals_follow_each_language() {
    let en = I18n::new(Locale::EnCa).unwrap();
    let fr = I18n::new(Locale::FrCa).unwrap();
    let one = sample_reason(ReasonKey::DataPhone, 1);
    let two = sample_reason(ReasonKey::DataPhone, 2);
    assert!(en.reason(&one).contains("in one leak (FakeBreach1)"));
    assert!(
        en.reason(&two)
            .contains("in 2 leaks (FakeBreach1, FakeBreach2)")
    );
    assert!(fr.reason(&one).contains("dans une fuite (FakeBreach1)"));
    assert!(
        fr.reason(&two)
            .contains("dans 2 fuites (FakeBreach1, FakeBreach2)")
    );

    let seen = |n| Reason {
        key: ReasonKey::PasswordExposed,
        args: vec![("count", ReasonArg::Count(n))],
        notes: Vec::new(),
    };
    assert!(en.reason(&seen(1)).contains("appears once"));
    assert!(en.reason(&seen(42)).contains("appears 42 times"));
    assert!(fr.reason(&seen(1)).contains("figure une fois"));
    assert!(fr.reason(&seen(42)).contains("figure 42 fois"));
}

/// The plain-language explanation of the "typical" worked example, as the dashboard will
/// show it, must match `docs/scoring.md` in both languages.
#[test]
fn docs_show_the_typical_example_in_both_languages() {
    let ex = examples::typical();
    let report = score(&ex.input(), &ScoringWeights::DEFAULT);
    let mut expected_all = String::new();
    let mut mismatched = Vec::new();
    for locale in Locale::ALL {
        let i18n = I18n::new(locale).unwrap();
        let mut s = String::new();
        writeln!(
            s,
            "{} {}/100 ({})",
            score_label(locale),
            report.score,
            i18n.level(report.level)
        )
        .unwrap();
        writeln!(s).unwrap();
        for f in report
            .factors
            .iter()
            .filter(|f| !f.contributions.is_empty())
        {
            writeln!(
                s,
                "- **{}** (+{})",
                i18n.factor(f.factor),
                i18n.points(f.points)
            )
            .unwrap();
            for c in &f.contributions {
                writeln!(
                    s,
                    "  - +{} – {}",
                    i18n.points(c.points),
                    i18n.reason(&c.finding.reason())
                )
                .unwrap();
            }
        }
        let name = format!("reasons:typical:{}", locale.tag());
        if docs_block(&name).map(|b| b.replace("\r\n", "\n")) != Some(s.clone()) {
            mismatched.push(name.clone());
        }
        writeln!(
            expected_all,
            "<!-- BEGIN {name} -->\n{s}<!-- END {name} -->\n"
        )
        .unwrap();
    }
    if !mismatched.is_empty() {
        let path =
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("scoring_reasons_expected.md");
        std::fs::write(&path, &expected_all).unwrap();
        panic!(
            "docs/scoring.md is out of date for {mismatched:?}. Expected blocks written to {}",
            path.display()
        );
    }
}

fn score_label(locale: Locale) -> &'static str {
    match locale {
        Locale::FrCa => "Score de risque\u{a0}:",
        Locale::EnCa => "Risk score:",
    }
}

fn docs_block(name: &str) -> Option<&'static str> {
    let begin = format!("<!-- BEGIN {name} -->\n");
    let end = format!("<!-- END {name} -->");
    let start = DOCS.find(&begin)? + begin.len();
    let len = DOCS[start..].find(&end)?;
    Some(&DOCS[start..start + len])
}

/// fr-CA typography: non-breaking space before ':' (never a plain space), typographic
/// apostrophes. Comments are ignored.
#[test]
fn french_typography() {
    for (n, line) in Locale::FrCa.source().lines().enumerate() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        assert!(
            !line.contains(" :"),
            "line {}: use a non-breaking space before ':'",
            n + 1
        );
        assert!(!line.contains('\''), "line {}: use ’ instead of '", n + 1);
    }
}

/// Unverified breaches are labelled in both languages and their note says "half weight".
#[test]
fn unverified_breaches_are_labelled_in_both_languages() {
    // The note text says "half": keep it in sync with the weights.
    assert_eq!(ScoringWeights::DEFAULT.unverified_percent, 50);

    let reason = Reason {
        key: ReasonKey::DataPhone,
        args: vec![
            ("count", ReasonArg::Count(2)),
            (
                "breaches",
                ReasonArg::Breaches(vec![
                    BreachRef {
                        title: "FakeShop".into(),
                        verified: true,
                    },
                    BreachRef {
                        title: "FakeForum".into(),
                        verified: false,
                    },
                ]),
            ),
        ],
        notes: vec![ReasonNote::UnverifiedOnly],
    };
    let en = I18n::new(Locale::EnCa)
        .unwrap()
        .try_reason(&reason)
        .unwrap();
    let fr = I18n::new(Locale::FrCa)
        .unwrap()
        .try_reason(&reason)
        .unwrap();
    assert!(en.contains("(FakeShop, FakeForum (unverified))"), "{en}");
    assert!(en.ends_with("so it counts at half weight."), "{en}");
    assert!(fr.contains("(FakeShop, FakeForum (non vérifiée))"), "{fr}");
    assert!(fr.ends_with("compte pour la moitié des points."), "{fr}");

    for locale in Locale::ALL {
        let i18n = I18n::new(locale).unwrap();
        for note in ReasonNote::ALL {
            i18n.try_text(note.message_id(), None).unwrap();
        }
    }
}

#[test]
fn numeric_messages() {
    let en = I18n::new(Locale::EnCa).unwrap();
    let fr = I18n::new(Locale::FrCa).unwrap();
    let args = [("points", 2), ("cap", 4)];
    assert_eq!(
        en.text_with_counts("why-factor-points", &args),
        "2 of 4 points"
    );
    assert_eq!(
        fr.text_with_counts("why-factor-points", &args),
        "2 sur 4 points"
    );
}

mod summaries {
    use super::ExplainExt as _;
    use vestige_core::report::{KeyExposure, Risk};
    use vestige_core::scan::{PasswordOutcome, demo_result};
    use vestige_core::scoring::{ExposureKind, ScoringWeights, examples, score};
    use vestige_i18n::{I18n, Locale};

    fn clean(text: &str) {
        assert!(
            !text.contains('{') && !text.contains('[') && !text.contains('$'),
            "{text}"
        );
    }

    #[test]
    fn typical_summary_reads_well_in_both_languages() {
        let demo = demo_result();
        let en = I18n::new(Locale::EnCa)
            .unwrap()
            .explain_summary(&demo.summary);
        let fr = I18n::new(Locale::FrCa)
            .unwrap()
            .explain_summary(&demo.summary);
        clean(&en);
        clean(&fr);
        assert!(
            en.starts_with("Your email addresses appear in 3 known leaks."),
            "{en}"
        );
        assert!(en.contains("One of them is unverified"), "{en}");
        assert!(en.contains("7 kinds of personal data were exposed, including passwords, phone numbers and home addresses."), "{en}");
        assert!(en.contains("appears 3,120 times"), "{en}");
        assert!(
            en.contains("SampleTravel (2026-08-02), is less than a year old"),
            "{en}"
        );
        assert!(
            en.contains(
                "Your usernames match 3 public profiles, one of them on a sensitive site. \
                 2 sites could not be checked reliably: they count neither as found nor as clean."
            ),
            "{en}"
        );
        assert!(
            en.ends_with(
                "This combination makes account takeover, identity theft, blackmail and phishing \
                 more likely."
            ),
            "{en}"
        );
        assert!(
            fr.contains(
                "Vos noms d’utilisateur correspondent à 3 profils publics, dont un sur un site \
                 sensible. 2 sites n’ont pas pu être vérifiés de façon fiable."
            ),
            "{fr}"
        );
        assert!(
            fr.starts_with("Vos adresses courriel figurent dans 3 fuites connues."),
            "{fr}"
        );
        assert!(
            fr.contains(
                "dont des mots de passe, des numéros de téléphone et des adresses postales"
            ),
            "{fr}"
        );
        assert!(fr.contains("3\u{a0}120 fois"), "{fr}");
        assert!(fr.contains("plus probables."), "{fr}");
    }

    #[test]
    fn nothing_found_summary() {
        let report = score(&examples::clean().input(), &ScoringWeights::DEFAULT);
        let summary = vestige_core::report::summarize(
            &report,
            Some(PasswordOutcome::Checked { times_seen: 0 }),
        );
        let en = I18n::new(Locale::EnCa).unwrap().explain_summary(&summary);
        assert_eq!(
            en,
            "None of the email addresses you checked appear in known leaks. \
             The password you checked was not found in known leak lists."
        );
    }

    #[test]
    fn unchecked_addresses_are_never_called_clean() {
        let report = score(&examples::clean().input(), &ScoringWeights::DEFAULT);
        let mut summary = vestige_core::report::summarize(&report, None);
        summary.unchecked_emails = 1;
        let en = I18n::new(Locale::EnCa).unwrap().explain_summary(&summary);
        assert_eq!(
            en,
            "One email address could not be checked yet, so this summary is incomplete."
        );
        let fr = I18n::new(Locale::FrCa).unwrap().explain_summary(&summary);
        assert!(!fr.contains("Aucune"), "{fr}");
        assert!(fr.contains("incomplet"), "{fr}");

        // With breaches found for another address, the gap is still stated.
        let mut typical = demo_result().summary;
        typical.unchecked_emails = 2;
        let en = I18n::new(Locale::EnCa).unwrap().explain_summary(&typical);
        assert!(
            en.contains("2 email addresses could not be checked yet"),
            "{en}"
        );
    }

    #[test]
    fn username_check_sentences_never_call_uncertain_sites_clean() {
        use vestige_core::report::ProfileLine;
        let report = score(&examples::clean().input(), &ScoringWeights::DEFAULT);
        let mut summary = vestige_core::report::summarize(&report, None);
        let en = I18n::new(Locale::EnCa).unwrap();
        let fr = I18n::new(Locale::FrCa).unwrap();
        let line = |found, sensitive, uncertain, complete| ProfileLine {
            found,
            sensitive,
            uncertain,
            complete,
        };

        summary.profiles = Some(line(0, 0, 0, true));
        assert!(
            en.explain_summary(&summary)
                .contains("No public profile was found for your usernames on the sites checked."),
            "{}",
            en.explain_summary(&summary)
        );

        // Nothing confirmed, but some sites gave no clear answer: not "clean".
        summary.profiles = Some(line(0, 0, 3, true));
        let text = en.explain_summary(&summary);
        assert!(!text.contains("was found"), "{text}");
        assert!(
            text.contains("No public profile was confirmed for your usernames. 3 sites could not be checked reliably"),
            "{text}"
        );
        clean(&fr.explain_summary(&summary));

        // Stopped early.
        summary.profiles = Some(line(1, 0, 0, false));
        let text = en.explain_summary(&summary);
        assert!(
            text.contains("Your usernames match one public profile. The username check was stopped before the end"),
            "{text}"
        );
        assert!(
            fr.explain_summary(&summary)
                .contains("arrêtée avant la fin"),
            "{}",
            fr.explain_summary(&summary)
        );

        summary.profiles = Some(line(4, 2, 0, true));
        assert!(
            en.explain_summary(&summary)
                .contains("match 4 public profiles, 2 of them on sensitive sites."),
            "{}",
            en.explain_summary(&summary)
        );
        assert!(
            fr.explain_summary(&summary)
                .contains("4 profils publics, dont 2 sur des sites sensibles."),
            "{}",
            fr.explain_summary(&summary)
        );

        // Only usernames checked so far.
        summary.emails_not_checked = true;
        let text = en.explain_summary(&summary);
        assert!(
            text.starts_with("Your email addresses have not been checked yet"),
            "{text}"
        );
        assert!(!text.contains("None of the email addresses"), "{text}");
    }

    #[test]
    fn every_key_exposure_and_risk_renders() {
        for locale in Locale::ALL {
            let i18n = I18n::new(locale).unwrap();
            for kind in ExposureKind::ALL {
                i18n.try_text(kind.label_message_id(), None).unwrap();
                let text = i18n.explain_key_exposure(&KeyExposure::Data {
                    kind,
                    breaches: vec![vestige_core::scoring::BreachRef {
                        title: "FakeShop".into(),
                        verified: false,
                    }],
                });
                clean(&text);
                assert!(text.contains("FakeShop"), "{text}");
            }
            for risk in Risk::ALL {
                i18n.try_text(risk.message_id(), None).unwrap();
            }
            for exposure in demo_result().summary.key_exposures {
                clean(&i18n.explain_key_exposure(&exposure));
            }
            clean(&i18n.explain_summary(&demo_result().summary));
        }
    }

    #[test]
    fn join_and_in_both_languages() {
        let en = I18n::new(Locale::EnCa).unwrap();
        let fr = I18n::new(Locale::FrCa).unwrap();
        let items: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
        assert_eq!(en.join_and(&items[..1]), "a");
        assert_eq!(en.join_and(&items[..2]), "a and b");
        assert_eq!(en.join_and(&items), "a, b and c");
        assert_eq!(fr.join_and(&items), "a, b et c");
        assert_eq!(en.join_and(&[]), "");
    }

    /// English times end with "a.m." or "p.m.", so a date placed right before a period would
    /// print "a.m..". Status messages keep dates inside the sentence.
    #[test]
    fn dates_never_end_a_sentence() {
        let ids = [
            "outcome-offline",
            "outcome-limited",
            "outcome-limited-none",
            "outcome-down",
            "password-outcome-limited",
            "scan-checked-at",
        ];
        for locale in [Locale::EnCa, Locale::FrCa] {
            let i18n = I18n::new(locale).unwrap();
            for id in ids {
                let text = i18n.text_with_strings(
                    id,
                    &[
                        ("email", "j•••@e•••.com".to_owned()),
                        ("when", "Nov 15, 2026, 7:00 a.m.".to_owned()),
                        ("retry", "Nov 15, 2026, 8:00 a.m.".to_owned()),
                    ],
                );
                clean(&text);
                assert!(!text.contains(".."), "{locale:?} {id}: {text}");
            }
        }
    }
}

/// Texts must describe the app as it is: nothing may still announce a feature that exists
/// ("arrives in a later version"), and the notice about WebView2 says its French menu names
/// are unverified.
#[test]
fn no_text_announces_a_feature_that_already_exists() {
    for locale in [Locale::EnCa, Locale::FrCa] {
        let source = locale.source().to_lowercase();
        for stale in [
            "later version",
            "version ultérieure",
            "next time vestige starts",
            "au prochain démarrage de vestige",
        ] {
            assert!(!source.contains(stale), "{locale:?} still says `{stale}`");
        }
    }
    let fr = I18n::new(Locale::FrCa).unwrap();
    assert!(fr.text("webview-notice-tip", None).contains("non vérifiés"));
    // The Profiles page was merged into the Dashboard (owner, 2026-11-18): no text points to it.
    for locale in [Locale::EnCa, Locale::FrCa] {
        let i18n = I18n::new(locale).unwrap();
        let help = i18n.text("profile-usernames-help", None);
        assert!(
            !help.contains("Profiles page") && !help.contains("page Profils"),
            "{help}"
        );
        assert!(
            !locale.source().contains("“Check usernames”")
                && !locale
                    .source()
                    .contains("« Vérifier les noms d’utilisateur »"),
            "{locale:?} still names the old button"
        );
    }
}

mod connections {
    use vestige_core::connections::{Os, Overview};
    use vestige_core::explain::{Explainer as _, Subject};
    use vestige_i18n::{I18n, Locale};

    #[test]
    fn is_this_normal_reads_well_in_both_languages() {
        let en = I18n::new(Locale::EnCa).unwrap();
        let fr = I18n::new(Locale::FrCa).unwrap();
        let busy = Overview {
            os: Some(Os::Windows),
            programs_online: 4,
            servers: 1,
            to_check: 1,
            known: 4,
            not_on_list: 3,
            open_to_network: 2,
            unidentified: 1,
            recently_closed: 3,
        };
        let text = en.explain(Subject::Connections(&busy));
        assert_eq!(
            text,
            "4 programs are connected to the internet, to one address. Known: 4 · Not on \
             Vestige’s list yet: 3 · To look at: 1. Not being on Vestige’s list is normal: the \
             list is short and growing, and most programs are fine. It says nothing bad about a \
             program. One program shows something unusual. It may be a known name in an odd \
             folder, or a name that copies a system program. It may also run from a temporary or \
             Downloads folder. Take a look below. That alone does not mean anything is wrong. 2 \
             programs accept connections from other devices on your network. Many programs do \
             this for normal reasons. Examples: sharing files or a printer, casting to a TV, \
             games, or syncing your own devices. Windows did not say which program owns one \
             connection. That needs administrator rights. Vestige does not ask for them."
        );
        assert!(
            !text.to_lowercase().contains("danger"),
            "never called dangerous"
        );
        let quiet = Overview {
            os: Some(Os::Linux),
            programs_online: 1,
            servers: 3,
            known: 1,
            ..Overview::default()
        };
        assert_eq!(
            en.explain(Subject::Connections(&quiet)),
            "One program is connected to the internet, to 3 addresses. Known: 1 · Not on \
             Vestige’s list yet: 0 · To look at: 0."
        );
        assert_eq!(
            fr.explain(Subject::Connections(&quiet)),
            "Un programme est connecté à Internet, vers 3 adresses. Connus\u{a0}: 1 · Pas encore \
             sur la liste de Vestige\u{a0}: 0 · À examiner\u{a0}: 0."
        );
        let fr_busy = fr.explain(Subject::Connections(&busy));
        assert!(
            fr_busy.contains("C’est normal de ne pas être sur la liste de Vestige"),
            "{fr_busy}"
        );
        assert!(fr_busy.contains("droits d’administrateur"), "{fr_busy}");
        assert!(!fr_busy.to_lowercase().contains("dangereu"), "{fr_busy}");
        assert_eq!(
            en.explain(Subject::Connections(&Overview::default())),
            "No program is connected to the internet right now."
        );
    }

    /// My computer in Simple: one calm status sentence (Explainer), from the "take a look" count.
    #[test]
    fn the_simple_status_sentence_reads_well_in_both_languages() {
        let en = I18n::new(Locale::EnCa).unwrap();
        let fr = I18n::new(Locale::FrCa).unwrap();
        let fine = Overview::default();
        assert_eq!(
            en.explain(Subject::ConnectionsStatus(&fine)),
            "Everything looks normal."
        );
        assert_eq!(
            fr.explain(Subject::ConnectionsStatus(&fine)),
            "Tout semble normal."
        );
        let one = Overview {
            to_check: 1,
            ..Overview::default()
        };
        assert_eq!(
            en.explain(Subject::ConnectionsStatus(&one)),
            "1 program is worth a look. This does not mean it is bad."
        );
        let two = Overview {
            to_check: 2,
            ..Overview::default()
        };
        let text = fr.explain(Subject::ConnectionsStatus(&two));
        assert!(text.starts_with("2 programmes méritent"), "{text}");
        assert!(!text.to_lowercase().contains("dangereux") || text.contains("ne veut pas dire"));
    }

    /// Every My connections message the page renders with a count works for 1 and for many
    /// (catches a message that needs an argument the page does not pass).
    #[test]
    fn page_messages_render_with_a_count() {
        for locale in Locale::ALL {
            let i18n = I18n::new(locale).unwrap();
            for id in [
                "conn-row-internet",
                "conn-row-local",
                "conn-recently-closed",
                "simple-trust-requests",
                "sites-every",
            ] {
                for n in [1, 4] {
                    let text = i18n.text_with_counts(id, &[("count", n)]);
                    assert!(!text.contains('['), "{id} {n} {locale:?}: {text}");
                    assert!(!text.is_empty());
                }
            }
        }
    }

    #[test]
    fn where_does_it_go_is_neutral_in_both_languages() {
        use vestige_core::connections::{
            KnownProgram, Os, analyze_with, demo_place, demo_snapshot,
        };
        let list: Vec<KnownProgram> = Vec::new();
        let report = analyze_with(&demo_snapshot(Os::Windows, 0), &list, true, &demo_place);
        let en = I18n::new(Locale::EnCa).unwrap();
        let fr = I18n::new(Locale::FrCa).unwrap();
        assert_eq!(
            en.explain(Subject::Destinations(&report.destinations)),
            "5 of 6 internet addresses were placed in a country. Countries with the most \
             connections: Canada (3), United States (2) and Netherlands (1). Network \
             operator with the most connections: Example Cloud Inc."
        );
        assert_eq!(
            fr.explain(Subject::Destinations(&report.destinations)),
            "5 adresses Internet sur 6 ont été situées dans un pays. Pays qui reçoivent le plus \
             de connexions\u{a0}: Canada (3), États-Unis (2) et Pays-Bas (1). Opérateur de \
             réseau qui reçoit le plus de connexions\u{a0}: Example Cloud Inc."
        );
        let empty = vestige_core::connections::Destinations::default();
        assert_eq!(
            en.explain(Subject::Destinations(&empty)),
            "No connection to the internet right now, so nothing to place."
        );
        for locale in Locale::ALL {
            let i18n = I18n::new(locale).unwrap();
            let text =
                i18n.text_with_counts("conn-where-row", &[("connections", 1), ("addresses", 3)]);
            assert!(!text.contains('['), "{text}");
        }
    }
}

#[test]
fn sizes_use_the_local_units() {
    let en = I18n::new(Locale::EnCa).unwrap();
    let fr = I18n::new(Locale::FrCa).unwrap();
    let nb = '\u{a0}';
    for (bytes, e, f) in [
        (0, "0 B", "0 o"),
        (999, "999 B", "999 o"),
        (1_449, "1.4 kB", "1,4 ko"),
        (999_949, "999.9 kB", "999,9 ko"),
        (999_950, "1.0 MB", "1,0 Mo"),
        (25_300_000, "25.3 MB", "25,3 Mo"),
        (32 * (1 << 30), "34.4 GB", "34,4 Go"),
        (12_345_000_000_000, "12,345.0 GB", "12 345,0 Go"),
    ] {
        assert_eq!(en.size(bytes), e.replace(' ', &nb.to_string()), "{bytes}");
        let fr_sep = fr.size(bytes);
        assert_eq!(fr_sep.replace(['\u{202f}', nb], " "), f, "{bytes}");
        assert!(fr_sep.ends_with(&format!("{nb}{}", f.rsplit(' ').next().unwrap())));
    }
}

#[test]
fn clean_values_show_sizes_in_local_units() {
    let fr = I18n::new(Locale::FrCa).unwrap();
    let plain = |s: String| s.replace(['\u{a0}', '\u{202f}'], " ");
    assert_eq!(plain(fr.sizes_in("XMP, 1449 bytes")), "XMP, 1,4 ko");
    assert_eq!(
        plain(fr.sizes_in("colour profile (3144 bytes, class mntr)")),
        "colour profile (3,1 ko, class mntr)"
    );
    assert_eq!(plain(fr.sizes_in("12 bytes")), "12 o");
    assert_eq!(fr.sizes_in("Canon EOS"), "Canon EOS");
    assert_eq!(fr.sizes_in("many bytes"), "many bytes");
    assert_eq!(fr.sizes_in(""), "");
}

/// French puts 0 in the "one" form: a "one" text that prints a fixed 1 is wrong for 0.
#[test]
fn french_one_forms_never_print_a_fixed_1() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/locales/fr-CA/main.ftl"
    ))
    .unwrap();
    let fixed: Vec<&str> = text
        .lines()
        .filter(|l| {
            l.trim_start().starts_with("[one]")
                && l.split(|c: char| !c.is_ascii_digit()).any(|w| w == "1")
        })
        .collect();
    assert!(fixed.is_empty(), "{fixed:#?}");
    let fr = I18n::new(Locale::FrCa).unwrap();
    assert_eq!(
        fr.text_with_counts("clean-button", &[("count", 0)]),
        "Rien à nettoyer"
    );
    assert_eq!(
        fr.text_with_counts("simple-requests-count", &[("count", 0)]),
        "0 demande"
    );
}

/// Clean a file's English labels are translated; names read from the file are not.
#[test]
fn clean_labels_are_translated_and_raw_names_kept() {
    let fr = I18n::new(Locale::FrCa).unwrap();
    let en = I18n::new(Locale::EnCa).unwrap();
    let plain = |s: String| s.replace(['\u{a0}', '\u{202f}'], " ");
    for (raw, want) in [
        ("GPS position", "Position GPS"),
        ("thumbnail Exif", "Exif de la miniature"),
        ("thumbnail end of file", "fin du fichier de la miniature"),
        ("end of file", "fin du fichier"),
        ("12 parts dated", "12 parties datées"),
        ("0 parts", "0 partie"),
        ("object 7", "objet 7"),
        (
            "content credentials, 2048 bytes",
            "Identifiants de contenu, 2,0 ko",
        ),
        (
            "colour profile (3144 bytes, class mntr)",
            "Profil de couleur (3,1 ko, classe mntr)",
        ),
        (
            "custom property comments",
            "Propriété personnalisée comments",
        ),
        ("Exif stored elsewhere", "Exif rangé ailleurs"),
        (
            "word/media/image1.jpeg: end of file",
            "word/media/image1.jpeg : fin du fichier",
        ),
        ("present", "Présent"),
        ("GPSLatitude", "GPSLatitude"),
        ("dc:creator", "dc:creator"),
        ("Canon EOS", "Canon EOS"),
        ("1449 bytes", "1,4 ko"),
    ] {
        assert_eq!(plain(fr.clean_text(raw)), want, "{raw}");
    }
    assert_eq!(en.clean_text("thumbnail Exif"), "thumbnail Exif");
    assert_eq!(en.clean_text("1 parts"), "1 part");
}
