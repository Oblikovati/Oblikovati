// SPDX-License-Identifier: GPL-2.0-only
//! The check of a contract value for which the host does not have a function yet (#4405).
use serde_json::Value;

/// The sentence of a refusal and of the published schema.
pub(super) fn supported_text(values: &[&str]) -> String {
    match values {
        [] => "no value, because this version has no function for it".into(),
        _ => format!("one of the supported values {values:?}"),
    }
}

/// The value at `path` in `args`, when it is not one of the supported values.
///
/// Example: with `"startSnap.constraint"` it reads the field of that object.
pub(super) fn refused_value<'a>(
    args: &'a Value,
    path: &str,
    supported: &[&str],
) -> Option<&'a Value> {
    let value = path.split('.').fold(args, |value, field| &value[field]);
    (!is_supported(value, supported)).then_some(value)
}

/// An absent value is the default. Each part of a list or an object must be a supported value.
fn is_supported(value: &Value, supported: &[&str]) -> bool {
    let is_listed = |text: &str| supported.iter().any(|it| it.eq_ignore_ascii_case(text));
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty() || is_listed(text.trim()),
        Value::Bool(flag) => is_listed(&flag.to_string()),
        Value::Number(number) => is_listed_number(number.as_f64(), supported),
        Value::Array(items) => items.iter().all(|item| is_supported(item, supported)),
        Value::Object(fields) => fields.values().all(|field| is_supported(field, supported)),
    }
}

/// `1` and `1.0` are the same number.
fn is_listed_number(number: Option<f64>, supported: &[&str]) -> bool {
    supported.iter().any(|it| it.parse().ok() == number)
}
