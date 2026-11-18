//! Reactive translations: the active locale is a signal, so every text updates when the user
//! switches language.

use leptos::prelude::*;
use vestige_i18n::{I18n, Locale};

struct Bundles {
    fr: I18n,
    en: I18n,
}

impl Bundles {
    fn load() -> Self {
        // Both files are embedded at compile time and parsed by the i18n crate's tests.
        let load = |locale| {
            I18n::new(locale).unwrap_or_else(|err| panic!("translations are broken: {err}"))
        };
        Self {
            fr: load(Locale::FrCa),
            en: load(Locale::EnCa),
        }
    }

    fn get(&self, locale: Locale) -> &I18n {
        match locale {
            Locale::FrCa => &self.fr,
            Locale::EnCa => &self.en,
        }
    }
}

/// Translation handle, provided as context. Cheap to copy.
#[derive(Clone, Copy)]
pub(crate) struct Tr {
    pub(crate) locale: RwSignal<Locale>,
    bundles: StoredValue<Bundles, LocalStorage>,
    /// Browser preview only (`#pseudo`): show pseudo-locale text to check layouts.
    pseudo: bool,
}

impl Tr {
    pub(crate) fn new(locale: Locale) -> Self {
        Self {
            locale: RwSignal::new(locale),
            bundles: StoredValue::new_local(Bundles::load()),
            pseudo: crate::ipc::preview_flag("pseudo"),
        }
    }

    fn shown(&self, text: String) -> String {
        if self.pseudo {
            vestige_i18n::pseudo(&text)
        } else {
            text
        }
    }

    /// Text for `id` in the active language (reactive when called inside a closure).
    pub(crate) fn t(&self, id: &str) -> String {
        let locale = self.locale.get();
        self.shown(self.bundles.with_value(|b| b.get(locale).text(id, None)))
    }

    /// Runs `f` with the translations of the active language (reactive inside closures).
    pub(crate) fn with<R>(&self, f: impl FnOnce(&I18n) -> R) -> R {
        let locale = self.locale.get();
        self.bundles.with_value(|b| f(b.get(locale)))
    }

    /// Text with text arguments.
    pub(crate) fn t_strings(&self, id: &str, args: &[(&'static str, String)]) -> String {
        let locale = self.locale.get();
        self.shown(
            self.bundles
                .with_value(|b| b.get(locale).text_with_strings(id, args)),
        )
    }

    /// Text with numeric arguments.
    pub(crate) fn t_counts(&self, id: &str, counts: &[(&'static str, u64)]) -> String {
        let locale = self.locale.get();
        self.shown(
            self.bundles
                .with_value(|b| b.get(locale).text_with_counts(id, counts)),
        )
    }
}

pub(crate) fn use_tr() -> Tr {
    expect_context::<Tr>()
}

/// The system language, if it is French or English; English otherwise.
pub(crate) fn system_locale() -> Locale {
    web_sys::window()
        .and_then(|w| w.navigator().language())
        .and_then(|tag| Locale::from_tag(&tag))
        .unwrap_or(Locale::EnCa)
}
