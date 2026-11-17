//! Lenient deserializers for provider JSON, which is not always consistently typed.

use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// Accepts `true`/`false`, `"Yes"`/`"No"`, `"true"`/`"false"`, `1`/`0`, or null (→ false).
pub(crate) fn lenient_bool<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(match Option::<Value>::deserialize(d)? {
        Some(Value::Bool(b)) => b,
        Some(Value::Number(n)) => n.as_u64().is_some_and(|n| n != 0),
        Some(Value::String(s)) => {
            matches!(
                s.trim().to_ascii_lowercase().as_str(),
                "yes" | "y" | "true" | "1"
            )
        }
        _ => false,
    })
}

/// Accepts a number, a numeric string (commas allowed), or null/garbage (→ None).
pub(crate) fn lenient_u64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
    Ok(match Option::<Value>::deserialize(d)? {
        Some(Value::Number(n)) => n.as_u64(),
        Some(Value::String(s)) => s.trim().replace(',', "").parse().ok(),
        _ => None,
    })
}

/// Treats empty or whitespace-only strings as None.
pub(crate) fn non_empty(s: Option<String>) -> Option<String> {
    s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct T {
        #[serde(default, deserialize_with = "lenient_bool")]
        b: bool,
        #[serde(default, deserialize_with = "lenient_u64")]
        n: Option<u64>,
    }

    fn parse(json: &str) -> T {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn bools() {
        assert!(parse(r#"{"b": "Yes"}"#).b);
        assert!(parse(r#"{"b": true}"#).b);
        assert!(parse(r#"{"b": 1}"#).b);
        assert!(!parse(r#"{"b": "No"}"#).b);
        assert!(!parse(r#"{"b": null}"#).b);
        assert!(!parse("{}").b);
    }

    #[test]
    fn numbers() {
        assert_eq!(parse(r#"{"n": 254967}"#).n, Some(254_967));
        assert_eq!(parse(r#"{"n": "1,234"}"#).n, Some(1234));
        assert_eq!(parse(r#"{"n": "n/a"}"#).n, None);
        assert_eq!(parse(r#"{"n": -5}"#).n, None);
        assert_eq!(parse("{}").n, None);
    }
}
