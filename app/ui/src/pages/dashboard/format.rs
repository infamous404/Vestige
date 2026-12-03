//! Local date and time formatting (the user's time zone), through the browser's Intl API.

use js_sys::{Date, Object, Reflect};
use vestige_i18n::Locale;
use wasm_bindgen::JsValue;

/// e.g. "Nov 15, 2026, 7:00 a.m." / "15 nov. 2026, 07 h 00".
pub(crate) fn date_time(unix_seconds: u64, locale: Locale) -> String {
    format(unix_seconds, locale, true)
}

/// e.g. "Nov 15, 2026" / "15 nov. 2026".
pub(crate) fn date_only(unix_seconds: u64, locale: Locale) -> String {
    format(unix_seconds, locale, false)
}

fn format(unix_seconds: u64, locale: Locale, time: bool) -> String {
    #[allow(clippy::cast_precision_loss)] // Unix seconds fit an f64 exactly for millennia.
    let millis = unix_seconds as f64 * 1000.0;
    let date = Date::new(&JsValue::from_f64(millis));
    let options = Object::new();
    let _ = Reflect::set(&options, &"dateStyle".into(), &"medium".into());
    if time {
        let _ = Reflect::set(&options, &"timeStyle".into(), &"short".into());
    }
    String::from(date.to_locale_string(locale.tag(), &options))
}
