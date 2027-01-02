// SPDX-License-Identifier: GPL-2.0-only
//! The JSON schema of the arguments of each `features.add` kind.
//!
//! `features.list` publishes it, and `features.add` refuses a key that is not in it. Without the
//! refusal, a wrong key has no effect and no message (#4213, #4215, #4308).
pub(crate) mod contract;
#[cfg(test)]
mod contract_tests;
pub(crate) mod solids;
pub(crate) mod surfaces;

#[cfg(test)]
mod reviewed_tests;
mod supported;
#[cfg(test)]
mod supported_tests;

use super::wire_helpers::wire_err;
use contract::ContractFields;
use oblikovati_foundation::DomainError;
use serde_json::{Map, Value, json};
use supported::{refused_value, supported_text};

/// The argument names of one kind, in a list for each JSON type.
pub(crate) struct ArgTable {
    /// The arguments of the contract type; the lists below add the names that only this host has.
    pub(crate) contract: fn() -> ContractFields,
    pub(crate) integer: &'static [&'static str],
    pub(crate) number: &'static [&'static str],
    pub(crate) text: &'static [&'static str],
    pub(crate) boolean: &'static [&'static str],
    pub(crate) list: &'static [&'static str],
    pub(crate) object: &'static [&'static str],
    /// A text argument and its values.
    pub(crate) choice: &'static [(&'static str, &'static [&'static str])],
    /// A contract argument for which the host does not have each function yet, and the values that
    /// it can do. An empty list means that it can do none. `startSnap.constraint` is a field of an
    /// argument (#4405).
    pub(crate) limited: &'static [(&'static str, &'static [&'static str])],
}

pub(crate) const NO_ARGS: ArgTable = ArgTable {
    contract: Vec::new,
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
    /// The table of a kind whose arguments are those of its contract type.
    ///
    /// Example: `ArgTable::of(fields_of::<featureargs::Untrim>)`.
    pub(crate) const fn of(contract: fn() -> ContractFields) -> Self {
        Self {
            contract,
            ..NO_ARGS
        }
    }

    /// The object that `features.list` gives in `schema`.
    pub(crate) fn schema(&self) -> Value {
        let mut properties = Map::new();
        properties.insert(FEATURE_NAME.into(), json!({ "type": "string" }));
        for (name, json_type) in self.typed_names() {
            properties.insert(name.into(), json!({ "type": json_type }));
        }
        for (name, values) in self.choice {
            let choice = json!({ "type": "string", "enum": values });
            properties.insert((*name).into(), choice);
        }
        for (name, values) in self.limited {
            describe_limit(&mut properties, name, values);
        }
        json!({ "type": "object", "additionalProperties": false, "properties": properties })
    }

    fn typed_names(&self) -> ContractFields {
        let lists = [
            (self.integer, "integer"),
            (self.number, "number"),
            (self.text, "string"),
            (self.boolean, "boolean"),
            (self.list, "array"),
            (self.object, "object"),
        ];
        let mut typed = (self.contract)();
        for (names, json_type) in lists {
            typed.extend(names.iter().map(|name| (*name, json_type)));
        }
        typed
    }

    pub(crate) fn names(&self) -> Vec<&'static str> {
        let mut names: Vec<_> = self.typed_names().iter().map(|(name, _)| *name).collect();
        let choices = self.choice.iter().map(|(name, _)| *name);
        let new: Vec<_> = choices.filter(|name| !names.contains(name)).collect();
        names.extend(new);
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
        let mut limits = self.limited.iter();
        let refused = limits
            .find_map(|(name, values)| Some((name, values, refused_value(args, name, values)?)));
        match refused {
            None => Ok(()),
            Some((name, values, got)) => Err(wire_err(
                format!("{kind}.{name}"),
                format!("{}, got {got}", supported_text(values)),
            )),
        }
    }
}

/// Put the supported values into the description of the argument that has the field `name`.
fn describe_limit(properties: &mut Map<String, Value>, name: &str, values: &[&str]) {
    let (argument, field) = name.split_once('.').unwrap_or((name, ""));
    let text = match field {
        "" => supported_text(values),
        _ => format!("{field}: {}", supported_text(values)),
    };
    properties[argument]["description"] = json!(text);
}
