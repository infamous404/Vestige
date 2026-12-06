//! Renders the structured report summary (rules in `vestige-core::report`) into sentences,
//! using the templates in `locales/*/main.ftl`.

use fluent_bundle::{FluentArgs, FluentValue};
use vestige_core::connections::{Bucket, Destinations, Os, Overview};
use vestige_core::explain::{Explainer, Subject};
use vestige_core::report::{KeyExposure, PasswordLine, ProfileLine, ReportSummary};
use vestige_core::scoring::RecencyBucket;

use crate::{I18n, Locale};

/// The v1.0 explainer: templates and rules, no model.
impl Explainer for I18n {
    fn explain(&self, subject: Subject<'_>) -> String {
        match subject {
            Subject::Summary(summary) => self.summary(summary),
            Subject::SummaryShort(summary) => self.summary_short(summary),
            Subject::KeyExposure(exposure) => self.key_exposure(exposure),
            Subject::Connections(overview) => self.connections_overview(overview),
            Subject::ConnectionsBrief(overview) => self.connections_brief(overview),
            Subject::ConnectionsNotes(overview) => self.connections_notes(overview),
            Subject::ConnectionsStatus(overview) => self.connections_status(overview),
            Subject::Destinations(d) => self.destinations(d),
            Subject::PhoneReveals(facts) => self.phone_reveal_lines(facts).join(" "),
            Subject::Traffic(o) => self.traffic_lines(o).join(" "),
            Subject::Firewall(s) => self.firewall_lines(s).join(" "),
        }
    }

    fn explain_lines(&self, subject: Subject<'_>) -> Vec<String> {
        match subject {
            Subject::Summary(summary) => self.summary_lines(summary),
            Subject::SummaryShort(summary) => self.summary_short_lines(summary),
            Subject::ConnectionsNotes(overview) => self.connections_notes_lines(overview),
            Subject::PhoneReveals(facts) => self.phone_reveal_lines(facts),
            Subject::Traffic(o) => self.traffic_lines(o),
            Subject::Firewall(s) => self.firewall_lines(s),
            other => vec![self.explain(other)],
        }
    }
}

impl I18n {
    /// The report summary paragraph.
    #[must_use]
    pub(crate) fn summary(&self, summary: &ReportSummary) -> String {
        self.summary_lines(summary).join(" ")
    }

    /// The report summary, one sentence per line.
    pub(crate) fn summary_lines(&self, summary: &ReportSummary) -> Vec<String> {
        let mut sentences: Vec<String> = Vec::new();

        if summary.emails_not_checked {
            sentences.push(self.text("summary-emails-not-checked", None));
        } else if summary.breaches == 0 {
            // Never call an address clean when its lookup gave no result.
            if summary.unchecked_emails == 0 {
                sentences.push(self.text("summary-no-breaches", None));
            }
        } else {
            sentences.push(self.with_count("summary-breaches", u64::from(summary.breaches), &[]));
            if summary.unverified > 0 {
                sentences.push(self.with_count(
                    "summary-unverified",
                    u64::from(summary.unverified),
                    &[],
                ));
            }
            if summary.kinds.is_empty() {
                sentences.push(self.text("summary-email-only", None));
            } else {
                let examples: Vec<String> = summary
                    .kinds
                    .iter()
                    .take(3)
                    .map(|k| self.text(k.label_message_id(), None))
                    .collect();
                sentences.push(self.with_count(
                    "summary-kinds",
                    summary.kinds.len() as u64,
                    &[("examples", self.join_and(&examples))],
                ));
            }
        }
        if summary.unchecked_emails > 0 {
            sentences.push(self.with_count(
                "summary-unchecked",
                u64::from(summary.unchecked_emails),
                &[],
            ));
        }

        match summary.password {
            Some(PasswordLine::Exposed { times_seen, .. }) => {
                sentences.push(self.with_count("summary-password-exposed", times_seen, &[]));
            }
            Some(PasswordLine::NotFound) => {
                sentences.push(self.text("summary-password-clean", None));
            }
            None => {}
        }

        if let Some(recent) = &summary.recent {
            let id = match recent.bucket {
                RecencyBucket::Under1Year => "summary-recent-under-1-year",
                _ => "summary-recent-1-to-2-years",
            };
            sentences.push(self.with_strings(
                id,
                &[
                    (
                        "breach",
                        self.breaches(std::slice::from_ref(&recent.breach)),
                    ),
                    ("date", self.date(recent.date)),
                ],
            ));
        }

        if let Some(profiles) = summary.profiles {
            sentences.extend(self.profile_sentences(profiles));
        }

        if !summary.risks.is_empty() {
            let names: Vec<String> = summary
                .risks
                .iter()
                .map(|r| self.text(r.message_id(), None))
                .collect();
            sentences.push(self.with_count(
                "summary-risks",
                summary.risks.len() as u64,
                &[("risks", self.join_and(&names))],
            ));
        }

        sentences
    }

    /// The short summary (Simple): the lead sentence, the incomplete-check sentence when there
    /// is one (never dropped), and the password line; at most three sentences.
    pub(crate) fn summary_short(&self, summary: &ReportSummary) -> String {
        self.summary_short_lines(summary).join(" ")
    }

    /// The short summary, one sentence per line.
    pub(crate) fn summary_short_lines(&self, summary: &ReportSummary) -> Vec<String> {
        let mut sentences: Vec<String> = Vec::new();
        if summary.emails_not_checked {
            sentences.push(self.text("summary-emails-not-checked", None));
        } else if summary.breaches > 0 {
            sentences.push(self.with_count("summary-breaches", u64::from(summary.breaches), &[]));
        } else if summary.unchecked_emails == 0 {
            sentences.push(self.text("summary-no-breaches", None));
        }
        if summary.unchecked_emails > 0 {
            sentences.push(self.with_count(
                "summary-unchecked",
                u64::from(summary.unchecked_emails),
                &[],
            ));
        }
        match summary.password {
            Some(PasswordLine::Exposed { times_seen, .. }) => {
                sentences.push(self.with_count("summary-password-exposed", times_seen, &[]));
            }
            Some(PasswordLine::NotFound) => {
                sentences.push(self.text("summary-password-clean", None));
            }
            None => {}
        }
        sentences.truncate(3);
        sentences
    }

    /// One "Key exposures" bullet.
    #[must_use]
    pub(crate) fn key_exposure(&self, exposure: &KeyExposure) -> String {
        match exposure {
            KeyExposure::Password { times_seen } => {
                self.with_count("key-exposure-password", *times_seen, &[])
            }
            KeyExposure::Data { kind, breaches } => self.with_strings(
                kind.key_exposure_message_id(),
                &[("breaches", self.breaches(breaches))],
            ),
            KeyExposure::RecentBreach { breach, date } => self.with_strings(
                "key-exposure-recent",
                &[
                    ("breach", self.breaches(std::slice::from_ref(breach))),
                    ("date", self.date(*date)),
                ],
            ),
            KeyExposure::Profile { site, sensitive } => self.with_strings(
                if *sensitive {
                    "key-exposure-profile-sensitive"
                } else {
                    "key-exposure-profile"
                },
                &[("site", site.clone())],
            ),
        }
    }

    /// Username check sentences. Uncertain sites are stated as such, never as found or clean.
    fn profile_sentences(&self, p: ProfileLine) -> Vec<String> {
        let mut out = Vec::new();
        if p.found > 0 {
            if p.sensitive > 0 {
                let mut args = FluentArgs::new();
                args.set("count", FluentValue::from(u64::from(p.found)));
                args.set("countText", self.number(u64::from(p.found)));
                args.set("sensitive", FluentValue::from(u64::from(p.sensitive)));
                args.set("sensitiveText", self.number(u64::from(p.sensitive)));
                out.push(self.text("summary-profiles-found-sensitive", Some(&args)));
            } else {
                out.push(self.with_count("summary-profiles-found", u64::from(p.found), &[]));
            }
        } else if p.uncertain == 0 && p.complete {
            out.push(self.text("summary-profiles-none", None));
        } else {
            out.push(self.text("summary-profiles-none-confirmed", None));
        }
        if p.uncertain > 0 {
            out.push(self.with_count("summary-profiles-uncertain", u64::from(p.uncertain), &[]));
        }
        if !p.complete {
            out.push(self.text("summary-profiles-incomplete", None));
        }
        out
    }

    /// "A", "A and B", "A, B and C" in the active language.
    #[must_use]
    pub fn join_and(&self, items: &[String]) -> String {
        match items {
            [] => String::new(),
            [one] => one.clone(),
            [rest @ .., last] => self.with_strings(
                "list-last",
                &[("first", rest.join(", ")), ("last", last.clone())],
            ),
        }
    }

    /// A message with `$count` (number, drives plurals), `$countText` (grouped digits) and
    /// extra text arguments.
    /// My connections: "Is this normal?" in plain words, from counts only.
    pub(crate) fn connections_overview(&self, o: &Overview) -> String {
        let brief = self.connections_brief(o);
        let notes = self.connections_notes(o);
        if notes.is_empty() {
            brief
        } else {
            format!("{brief} {notes}")
        }
    }

    /// "Is this normal?", first part: programs, addresses and the three counts.
    pub(crate) fn connections_brief(&self, o: &Overview) -> String {
        let mut sentences = Vec::new();
        let online = u64::from(o.programs_online);
        if online == 0 {
            sentences.push(self.text("conn-normal-none", None));
        } else {
            let mut args = FluentArgs::new();
            args.set("count", FluentValue::from(online));
            args.set("countText", self.number(online));
            args.set("serverCount", FluentValue::from(u64::from(o.servers)));
            args.set("servers", self.number(u64::from(o.servers)));
            sentences.push(self.text("conn-normal-online", Some(&args)));
        }
        // Three states, as counts: known, not on the list yet (neutral), to look at (anomaly).
        if o.known + o.not_on_list + o.to_check > 0 {
            let mut args = FluentArgs::new();
            args.set("known", FluentValue::from(u64::from(o.known)));
            args.set("notOnList", FluentValue::from(u64::from(o.not_on_list)));
            args.set("toCheck", FluentValue::from(u64::from(o.to_check)));
            sentences.push(self.text("conn-normal-counts", Some(&args)));
        }
        sentences.join(" ")
    }

    /// My computer (Simple): one status sentence, from the "take a look" count only.
    pub(crate) fn connections_status(&self, o: &Overview) -> String {
        if o.to_check == 0 {
            self.text("simple-computer-fine", None)
        } else {
            self.with_count("simple-computer-look", u64::from(o.to_check), &[])
        }
    }

    /// Traffic: the state now (always the first line), then what happened since watching
    /// started, then a calm note when a program is busy.
    pub(crate) fn traffic_lines(&self, o: &vestige_core::traffic::TrafficOverview) -> Vec<String> {
        let mut lines = vec![if o.worth_a_look > 0 {
            self.with_count("traffic-now-look", u64::from(o.worth_a_look), &[])
        } else if o.active_now == 0 {
            self.text("traffic-now-none", None)
        } else {
            self.with_count("traffic-now-active", u64::from(o.active_now), &[])
        }];
        if o.programs > 0 {
            lines.push(self.with_count("traffic-seen-programs", u64::from(o.programs), &[]));
            lines.push(self.with_count("traffic-seen-servers", u64::from(o.servers), &[]));
            if o.countries > 0 {
                lines.push(self.with_count("traffic-seen-countries", u64::from(o.countries), &[]));
            }
        }
        if o.first_time > 0 {
            let id = if o.remembers {
                "traffic-first-time-ever"
            } else {
                "traffic-first-time"
            };
            lines.push(self.with_count(id, u64::from(o.first_time), &[]));
        }
        if o.busy > 0 {
            lines.push(self.text("traffic-busy-help", None));
        }
        lines
    }

    /// The firewall: its state first, then what other devices may reach, then the limits.
    pub(crate) fn firewall_lines(&self, s: &vestige_core::firewall::Summary) -> Vec<String> {
        use vestige_core::firewall::State;
        let mut lines = vec![self.text(
            match (s.state, s.off_on_public) {
                (State::On, _) => "firewall-state-on",
                (State::Partly, true) => "firewall-state-off-public",
                (State::Partly, false) => "firewall-state-partly",
                (State::Off, _) => "firewall-state-off",
                (State::Unknown, _) => "firewall-state-unknown",
            },
            None,
        )];
        if s.inbound_allowed > 0 {
            lines.push(self.with_count("firewall-inbound", u64::from(s.inbound_allowed), &[]));
            if s.os == vestige_core::connections::Os::Windows {
                lines.push(self.text("firewall-inbound-windows", None));
            }
            lines.push(self.text("firewall-inbound-help", None));
        }
        if s.rules_need_admin {
            lines.push(self.text("firewall-needs-admin", None));
        }
        lines
    }

    /// "Is this normal?", second part: the calm explanations (empty when there is nothing to
    /// explain).
    pub(crate) fn connections_notes(&self, o: &Overview) -> String {
        self.connections_notes_lines(o).join(" ")
    }

    /// The calm explanations, one sentence per line.
    pub(crate) fn connections_notes_lines(&self, o: &Overview) -> Vec<String> {
        let mut sentences = Vec::new();
        if o.not_on_list > 0 {
            sentences.push(self.text("conn-normal-not-on-list-help", None));
        }
        if o.to_check > 0 {
            sentences.push(self.with_count("conn-normal-to-check", u64::from(o.to_check), &[]));
        }
        if o.open_to_network > 0 {
            sentences.push(self.with_count("conn-normal-open", u64::from(o.open_to_network), &[]));
            sentences.push(self.text("conn-normal-open-help", None));
        }
        if o.unidentified > 0 {
            let id = match o.os {
                Some(Os::Linux) => "conn-normal-unidentified-linux",
                _ => "conn-normal-unidentified-windows",
            };
            sentences.push(self.with_count(id, u64::from(o.unidentified), &[]));
        }
        sentences
    }

    /// My connections: "Where does it go?" in plain, neutral words (counts and names only).
    pub(crate) fn destinations(&self, d: &Destinations) -> String {
        if d.addresses == 0 {
            return self.text("conn-where-none", None);
        }
        let mut sentences = Vec::new();
        let mut args = FluentArgs::new();
        args.set("placed", FluentValue::from(u64::from(d.placed)));
        args.set("count", FluentValue::from(u64::from(d.addresses)));
        args.set("countText", self.number(u64::from(d.addresses)));
        sentences.push(self.text("conn-where-placed", Some(&args)));

        let known: Vec<_> = d.by_country.iter().filter(|b| b.key.is_some()).collect();
        if !known.is_empty() {
            let mut names: Vec<String> = known
                .iter()
                .take(3)
                .filter_map(|b| {
                    let c = b.key.as_ref()?;
                    let name = match self.locale() {
                        Locale::FrCa => c.name.fr.clone(),
                        Locale::EnCa => c.name.en.clone(),
                    };
                    Some(self.with_strings(
                        "conn-where-country-count",
                        &[
                            ("country", name),
                            ("count", self.number(u64::from(b.connections))),
                        ],
                    ))
                })
                .collect();
            let more = known.len().saturating_sub(3) as u64;
            if more > 0 {
                names.push(self.with_count("conn-where-more", more, &[]));
            }
            sentences
                .push(self.with_strings("conn-where-top", &[("countries", self.join_and(&names))]));
        }
        if let Some(Bucket {
            key: Some(network), ..
        }) = d.by_network.first()
        {
            sentences.push(self.with_strings(
                "conn-where-network",
                &[
                    ("owner", network.owner.clone()),
                    ("asn", network.asn.to_string()),
                ],
            ));
        }
        sentences.join(" ")
    }

    fn with_count(&self, id: &str, count: u64, extra: &[(&'static str, String)]) -> String {
        let mut args = FluentArgs::new();
        args.set("count", FluentValue::from(count));
        args.set("countText", self.number(count));
        for (name, value) in extra {
            args.set(*name, value.clone());
        }
        self.text(id, Some(&args))
    }

    fn with_strings(&self, id: &str, values: &[(&'static str, String)]) -> String {
        self.text_with_strings(id, values)
    }
}
