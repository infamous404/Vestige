//! "What someone can learn from this number" (rules in `vestige_core::phone::reveals`), and
//! the place and country names of a phone result in the current language.

use vestige_core::connections::Localized;
use vestige_core::phone::{PhoneFacts, Reveal, reveals};

use crate::{I18n, Locale};

impl I18n {
    /// A name in the current language.
    #[must_use]
    pub fn localized(&self, name: &Localized) -> String {
        match self.locale() {
            Locale::FrCa => name.fr.clone(),
            Locale::EnCa => name.en.clone(),
        }
    }

    /// Country of a number: its name, else its ISO code, else its calling code (`+247`).
    #[must_use]
    pub fn phone_country(&self, facts: &PhoneFacts) -> String {
        facts
            .country
            .as_ref()
            .map(|c| self.localized(c))
            .or_else(|| facts.region.clone())
            .unwrap_or_else(|| format!("+{}", facts.country_code))
    }

    /// One sentence per line, in the order of [`reveals`].
    pub(crate) fn phone_reveal_lines(&self, facts: &PhoneFacts) -> Vec<String> {
        reveals(facts)
            .into_iter()
            .map(|part| match part {
                Reveal::TypeAndPlace => {
                    let country = self.phone_country(facts);
                    let place = match &facts.area_broad {
                        Some(area) => format!("{}, {country}", self.localized(area)),
                        None => country,
                    };
                    self.text_with_strings(
                        "phone-learn-place",
                        &[("type", facts.line_type.id().to_owned()), ("place", place)],
                    )
                }
                Reveal::NoName => self.text("phone-learn-no-name", None),
                Reveal::Lists => self.text("phone-learn-lists", None),
                Reveal::Codes => self.text("phone-learn-codes", None),
                Reveal::NotValid => self.text("phone-learn-not-valid", None),
            })
            .collect()
    }
}
