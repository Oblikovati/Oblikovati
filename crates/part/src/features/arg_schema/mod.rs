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
}

pub(crate) const NO_ARGS: ArgTable = ArgTable {
    integer: &[],
    number: &[],
    text: &[],
    boolean: &[],
    list: &[],
    object: &[],
    choice: &[],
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
            None => Ok(()),
            Some(key) => Err(wire_err(
                format!("{kind} argument {key:?}"),
                format!("one of {}", names.join(", ")),
            )),
        }
    }
}
