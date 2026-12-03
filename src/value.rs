use serde_json::{Map, Value};

/// The value shown in place of a secret, and the value that leaves a secret unchanged on save.
pub const SECRET_MASK: &str = "***********";

/// The configuration types that `dbconfig:create` accepts.
pub const VALID_TYPES: [&str; 11] = [
    "textarea", "string", "file", "files", "json", "bool", "text", "number", "integer", "float",
    "int",
];

/// Whether a value counts as true, following PHP's `FILTER_VALIDATE_BOOLEAN`.
pub fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Bool(value) => *value,
        Value::Number(number) => number.as_f64() == Some(1.0),
        Value::String(text) => matches!(
            text.trim().to_lowercase().as_str(),
            "1" | "true" | "on" | "yes"
        ),
        _ => false,
    }
}

/// Convert a value into the text stored in the `value` column for an option of type `kind`.
pub fn to_stored(value: &Value, kind: &str) -> Option<String> {
    let kind = kind.to_lowercase();

    match value {
        Value::Null => None,
        Value::Array(_) | Value::Object(_) => Some(value.to_string()),
        _ if kind == "float" => Some(as_float(value).to_string()),
        _ if matches!(kind.as_str(), "number" | "integer") => Some(as_int(value).to_string()),
        Value::Bool(_) => Some(if is_truthy(value) { "1" } else { "0" }.to_owned()),
        _ if is_truthy(value) => Some("1".to_owned()),
        Value::String(text) => Some(text.clone()),
        other => Some(other.to_string()),
    }
}

/// Convert a stored `value` column into the value returned for an option of type `kind`.
///
/// File options are resolved separately, because their value comes from the fileables table.
pub fn from_stored(value: Option<&str>, kind: &str) -> Value {
    match kind.to_lowercase().as_str() {
        "bool" | "boolean" => {
            Value::Bool(value.is_some_and(|value| is_truthy(&Value::String(value.into()))))
        }
        "json" | "array" => value
            .and_then(|value| serde_json::from_str(value).ok())
            .filter(|value: &Value| !value.is_null())
            .unwrap_or_else(|| Value::Object(Map::new())),
        "number" | "integer" | "int" => {
            Value::from(value.map_or(0, |value| as_int(&Value::String(value.into()))))
        }
        "float" => Value::from(value.map_or(0.0, |value| as_float(&Value::String(value.into())))),
        _ => value.map_or(Value::Null, |value| Value::String(value.to_owned())),
    }
}

/// Read a value as a whole number, the way PHP's `(int)` cast does.
pub fn as_int(value: &Value) -> i64 {
    as_float(value).trunc() as i64
}

/// Read a value as a float, the way PHP's `(float)` cast does, taking the leading number of a
/// string.
pub fn as_float(value: &Value) -> f64 {
    match value {
        Value::Bool(value) => f64::from(u8::from(*value)),
        Value::Number(number) => number.as_f64().unwrap_or_default(),
        Value::String(text) => leading_number(text.trim()),
        _ => 0.0,
    }
}

fn leading_number(text: &str) -> f64 {
    let end = text
        .char_indices()
        .take_while(|(index, char)| {
            char.is_ascii_digit() || *char == '.' || (*index == 0 && matches!(char, '-' | '+'))
        })
        .last()
        .map_or(0, |(index, char)| index + char.len_utf8());

    text[..end].parse().unwrap_or_default()
}

/// Look up a dot-separated key, such as `mail.from`, the way PHP's `Arr::get` does.
pub fn dot_get<'a>(config: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    if let Some(value) = config.get(key) {
        return Some(value);
    }

    let mut segments = key.split('.');
    let mut current = config.get(segments.next()?)?;

    for segment in segments {
        current = match current {
            Value::Object(map) => map.get(segment)?,
            Value::Array(items) => items.get(segment.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }

    Some(current)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn values_are_stored_as_php_stores_them() {
        assert_eq!(to_stored(&json!("bar"), "string").as_deref(), Some("bar"));
        assert_eq!(to_stored(&json!(true), "bool").as_deref(), Some("1"));
        assert_eq!(to_stored(&json!("yes"), "bool").as_deref(), Some("1"));
        assert_eq!(to_stored(&json!(false), "bool").as_deref(), Some("0"));
        assert_eq!(to_stored(&json!("12.7"), "integer").as_deref(), Some("12"));
        assert_eq!(to_stored(&json!("1.5"), "float").as_deref(), Some("1.5"));
        assert_eq!(
            to_stored(&json!({"a": 1}), "json").as_deref(),
            Some(r#"{"a":1}"#)
        );
        assert_eq!(to_stored(&Value::Null, "string"), None);
    }

    #[test]
    fn values_are_read_back_by_type() {
        assert_eq!(from_stored(Some("1"), "bool"), json!(true));
        assert_eq!(from_stored(Some("0"), "boolean"), json!(false));
        assert_eq!(from_stored(Some("42abc"), "int"), json!(42));
        assert_eq!(from_stored(Some("2.5"), "float"), json!(2.5));
        assert_eq!(from_stored(Some(r#"{"a":1}"#), "json"), json!({"a": 1}));
        assert_eq!(from_stored(None, "json"), json!({}));
        assert_eq!(from_stored(Some("bar"), "string"), json!("bar"));
        assert_eq!(from_stored(None, "string"), Value::Null);
    }

    #[test]
    fn dot_keys_reach_into_json_values() {
        let config = json!({"mail": {"from": "a@b.c"}, "list": [1, 2], "a.b": 3});
        let config = config.as_object().unwrap();

        assert_eq!(dot_get(config, "mail.from"), Some(&json!("a@b.c")));
        assert_eq!(dot_get(config, "list.1"), Some(&json!(2)));
        assert_eq!(dot_get(config, "a.b"), Some(&json!(3)));
        assert_eq!(dot_get(config, "mail.to"), None);
    }
}
