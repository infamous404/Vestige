//! The one boundary for plain-language explanations.
//!
//! Every sentence that explains a result to the user in prose (the report summary, the
//! "Key exposures" bullets, "Is this normal?" on My connections) is produced through [`Explainer`].
//! The default and only v1.0 implementation is the template-and-rules renderer in
//! `vestige-i18n` (`impl Explainer for I18n`). An optional local model could be added later as
//! another implementation without touching the callers.
//!
//! Rules for every implementation:
//! - A [`Subject`] carries structured, already-reduced data only: masked emails, counts, breach
//!   names, data kinds. Never a password, a full email address or a raw username.
//! - An explanation only explains. It never changes a score, a plan step or any decision; those
//!   are computed before the explainer is called and do not depend on its output.

use crate::connections::{Destinations, Overview};
use crate::report::{KeyExposure, ReportSummary};

/// What can be explained in plain language.
#[derive(Debug, Clone, Copy)]
pub enum Subject<'a> {
    /// The report summary paragraph.
    Summary(&'a ReportSummary),
    /// The short summary of the Simple view: at most three sentences (what was found, an
    /// incomplete check, the password line), with "Show the full summary" for the rest.
    SummaryShort(&'a ReportSummary),
    /// One "Key exposures" bullet.
    KeyExposure(&'a KeyExposure),
    /// My connections: the "Is this normal?" paragraph (counts only, no address or name).
    Connections(&'a Overview),
    /// The first part of [`Subject::Connections`]: how many programs and addresses, and the
    /// three counts. The Simple view shows this alone.
    ConnectionsBrief(&'a Overview),
    /// The rest of [`Subject::Connections`]: the calm explanations (Simple shows them under
    /// "Why?").
    ConnectionsNotes(&'a Overview),
    /// My connections in the Simple view: one status sentence ("Everything looks normal." or
    /// "1 program is worth a look. This does not mean it is bad.").
    ConnectionsStatus(&'a Overview),
    /// My connections: "Where does it go?" (country and network counts, neutral).
    Destinations(&'a Destinations),
    /// A phone result: "What someone can learn from this number" (facts of the user's own
    /// number, masked; no full number). Simple shows the first two lines.
    PhoneReveals(&'a crate::phone::PhoneFacts),
    /// Traffic on My computer: what is happening now (first line) and since watching started
    /// (counts only, no name or address).
    Traffic(&'a crate::traffic::TrafficOverview),
    /// The firewall view: its state, then what other devices may reach, then what could not be
    /// read (counts only).
    Firewall(&'a crate::firewall::Summary),
}

/// Turns a [`Subject`] into text in the implementation's language.
pub trait Explainer {
    /// The explanation, one paragraph or one bullet.
    fn explain(&self, subject: Subject<'_>) -> String;

    /// The same explanation as short lines (one sentence each), for a page that shows long
    /// explanations line by line. By default, the paragraph as one line.
    fn explain_lines(&self, subject: Subject<'_>) -> Vec<String> {
        vec![self.explain(subject)]
    }
}
