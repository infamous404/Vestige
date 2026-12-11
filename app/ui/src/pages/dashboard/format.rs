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

/// e.g. "7:00:05 a.m." / "07 h 00 min 05 s": the time of an event while watching.
pub(crate) fn time_only(unix_seconds: u64, locale: Locale) -> String {
    #[allow(clippy::cast_precision_loss)] // Unix seconds fit an f64 exactly for millennia.
    let date = Date::new(&JsValue::from_f64(unix_seconds as f64 * 1000.0));
    let options = Object::new();
    let _ = Reflect::set(&options, &"timeStyle".into(), &"medium".into());
    String::from(date.to_locale_string(locale.tag(), &options))
}

/// A saved day (`YYYY-MM-DD`, UTC), e.g. "Dec 5, 2026" / "5 déc. 2026". JavaScript reads a
/// date-only ISO string as UTC, and it is shown in UTC, so the day never shifts.
pub(crate) fn day(ymd: &str, locale: Locale) -> String {
    let date = Date::new(&JsValue::from_str(ymd));
    if date.get_time().is_nan() {
        return ymd.to_owned();
    }
    let options = Object::new();
    let _ = Reflect::set(&options, &"dateStyle".into(), &"medium".into());
    let _ = Reflect::set(&options, &"timeZone".into(), &"UTC".into());
    String::from(date.to_locale_string(locale.tag(), &options))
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
