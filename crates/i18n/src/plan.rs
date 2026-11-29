//! Action plan step titles and one-line summaries (shared by the app's plan page and the PDF).

use vestige_core::plan::{PlanStep, StepKind};

use crate::I18n;

impl I18n {
    /// Title and summary of a plan step.
    #[must_use]
    pub fn plan_step(&self, step: &PlanStep) -> (String, String) {
        match &step.kind {
            StepKind::LeakedPassword { times_seen } => (
                self.text("step-leaked-password-title", None),
                self.text_with_strings(
                    "step-leaked-password-body",
                    &[("countText", self.number(*times_seen))],
                ),
            ),
            StepKind::PasswordManager => (
                self.text("step-password-manager-title", None),
                self.text("step-password-manager-body", None),
            ),
            StepKind::TwoFactor => (
                self.text("step-two-factor-title", None),
                self.text("step-two-factor-body", None),
            ),
            StepKind::BreachedAccount {
                title,
                date,
                passwords_exposed,
                ..
            } => {
                let date = date
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| self.text("step-breach-date-unknown", None));
                let body = if *passwords_exposed {
                    "step-breach-body-passwords"
                } else {
                    "step-breach-body"
                };
                (
                    self.text_with_strings("step-breach-title", &[("service", title.clone())]),
                    self.text_with_strings(body, &[("service", title.clone()), ("date", date)]),
                )
            }
            StepKind::Phone { step } => (
                self.text(step.message_ids().0, None),
                self.text(step.message_ids().1, None),
            ),
            StepKind::PublicProfile {
                site,
                username,
                sensitive,
                ..
            } => (
                self.text_with_strings("step-profile-title", &[("site", site.clone())]),
                self.text_with_strings(
                    if *sensitive {
                        "step-profile-body-sensitive"
                    } else {
                        "step-profile-body"
                    },
                    &[("site", site.clone()), ("username", username.clone())],
                ),
            ),
        }
    }
}
