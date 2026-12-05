// SPDX-License-Identifier: GPL-2.0-only
//! YAML write safety guard refusing ambiguous merge keys (`<<`, #4006).

use crate::envelope::StorageError;
use serde_yaml_ng::{Mapping, Value};

/// Reject YAML mappings carrying `<<` keys whose original merge semantics were lost on decode.
pub(crate) fn reject_ambiguous_merge_keys(root: &Mapping) -> Result<(), StorageError> {
    let mut stack = Vec::new();
    push_mapping(root, &mut stack)?;
    while let Some(node) = stack.pop() {
        match node {
            Value::Mapping(map) => push_mapping(map, &mut stack)?,
            Value::Sequence(seq) => stack.extend(seq),
            Value::Tagged(tagged) => stack.push(&tagged.value),
            _ => {}
        }
    }
    Ok(())
}

fn push_mapping<'a>(map: &'a Mapping, stack: &mut Vec<&'a Value>) -> Result<(), StorageError> {
    for (key, value) in map {
        if is_merge_key(key) {
            return Err(StorageError::codec(
                "yaml",
                "YAML mapping key <<: expected a key with unambiguous meaning (#4006)",
            ));
        }
        stack.push(key);
        stack.push(value);
    }
    Ok(())
}

fn is_merge_key(key: &Value) -> bool {
    match key {
        Value::String(text) => text == "<<",
        Value::Tagged(tagged) => is_merge_key(&tagged.value),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_key_guard_rejects_nested_merge_keys() {
        let ok: Value = serde_yaml_ng::from_str("schemaVersion: 3\npart:\n  width: 10\n").unwrap();
        assert!(reject_ambiguous_merge_keys(ok.as_mapping().unwrap()).is_ok());

        let bad: Value = serde_yaml_ng::from_str("part:\n  <<: {a: 1}\n").unwrap();
        let err = reject_ambiguous_merge_keys(bad.as_mapping().unwrap()).unwrap_err();
        assert!(err.to_string().contains("<<"));
    }
}
