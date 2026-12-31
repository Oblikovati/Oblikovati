// SPDX-License-Identifier: GPL-2.0-only
//! The JSON schema of the arguments of each `features.add` kind.
//!
//! `features.list` publishes it, and `features.add` refuses a key that is not in it. Without the
//! refusal, a wrong key has no effect and no message (#4213, #4215, #4308).
pub(crate) mod solids;
pub(crate) mod surfaces;

use super::wire_helpers::wire_err;
use oblikovati_foundation::DomainError;
use serde_json::{Map, Value, json};

/// The argument names of one kind, in a list for each JSON type.
pub(crate) struct ArgTable {
    pub(crate) integer: &'static [&'static str],
    pub(crate) number: &'static [&'static str],
    pub(crate) text: &'static [&'static str],
    pub(crate) boolean: &'static [&'static str],
    pub(crate) list: &'static [&'static str],
    pub(crate) object: &'static [&'static str],
    /// A text argument and its values.
    pub(crate) choice: &'static [(&'static str, &'static [&'static str])],
    /// A contract argument of the lists above for which the host does not have each function yet,
    /// and the values that it can do. An empty list means that it can do none (#4405).
    pub(crate) limited: &'static [(&'static str, &'static [&'static str])],
}

pub(crate) const NO_ARGS: ArgTable = ArgTable {
    integer: &[],
    number: &[],
    text: &[],
    boolean: &[],
    list: &[],
    object: &[],
    choice: &[],
    limited: &[],
};

/// `features.add` reads the name of the new feature for all kinds.
pub(crate) const FEATURE_NAME: &str = "name";

impl ArgTable {
    /// The object that `features.list` gives in `schema`.
    pub(crate) fn schema(&self) -> Value {
        let mut properties = Map::new();
        properties.insert(FEATURE_NAME.into(), json!({ "type": "string" }));
        for (names, json_type) in self.typed_names() {
            let typed = names
                .iter()
                .map(|name| ((*name).into(), json!({ "type": json_type })));
            properties.extend(typed);
        }
        for (name, values) in self.choice {
            let choice = json!({ "type": "string", "enum": values });
            properties.insert((*name).into(), choice);
        }
        for (name, values) in self.limited {
            properties[*name]["description"] = json!(supported_text(values));
        }
        json!({ "type": "object", "additionalProperties": false, "properties": properties })
    }

    fn typed_names(&self) -> [(&'static [&'static str], &'static str); 6] {
        [
            (self.integer, "integer"),
            (self.number, "number"),
            (self.text, "string"),
            (self.boolean, "boolean"),
            (self.list, "array"),
            (self.object, "object"),
        ]
    }

    pub(crate) fn names(&self) -> Vec<&'static str> {
        let typed = self.typed_names().into_iter().flat_map(|(names, _)| names);
        let choices = self.choice.iter().map(|(name, _)| name);
        let mut names: Vec<_> = typed.chain(choices).copied().collect();
        names.push(FEATURE_NAME);
        names
    }

    /// Refuse a key that the kind does not read.
    pub(crate) fn require_known(&self, kind: &str, args: &Value) -> Result<(), DomainError> {
        let Some(given) = args.as_object() else {
            let is_absent = args.is_null();
            let refusal = || wire_err(format!("{kind} args {args}"), "an object with arguments");
            return if is_absent { Ok(()) } else { Err(refusal()) };
        };
        let names = self.names();
        match given.keys().find(|key| !names.contains(&key.as_str())) {
            None => self.require_supported(kind, args),
            Some(key) => Err(wire_err(
                format!("{kind} argument {key:?}"),
                format!("one of {}", names.join(", ")),
            )),
        }
    }

    /// Refuse a contract value without a function: an ignored value makes a wrong surface that
    /// looks correct (#4405).
    fn require_supported(&self, kind: &str, args: &Value) -> Result<(), DomainError> {
        let refused = |(name, values): &&(&str, &[&str])| !is_supported(&args[*name], values);
        match self.limited.iter().find(refused) {
            None => Ok(()),
            Some((name, values)) => Err(wire_err(
                format!("{kind}.{name}"),
                format!("{}, got {}", supported_text(values), args[*name]),
            )),
        }
    }
}

fn supported_text(values: &[&str]) -> String {
    match values {
        [] => "no value, because this version has no function for it".into(),
        _ => format!("one of the supported values {values:?}"),
    }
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
