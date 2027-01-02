// SPDX-License-Identifier: GPL-2.0-only
//! Give the settings of an old freeform body to the present body (#4405).
//!
//! The name that the user gave to a body, its visibility, and its color have the key of the body.
//! A form has one body, thus these settings stay correct. The features of the part are not here:
//! they read the geometry, which is different.
use super::super::{Mapping, Value};
use crate::{
    feature::surfacing_feature::FORM_TAG,
    identity::{ReferenceEnvelope, SemanticReferenceName},
    kernel::body_queries::{decode_hex_key, hex_key},
};
use std::collections::BTreeSet;

/// The names of an old body: before and after the first change of its cage.
const OLD_TAGS: [&str; 4] = ["freeform", "freeform-surface", "base-solid", "base-surface"];
const BODY_KIND: u32 = 4;
/// The section with the features.
const FEATURES: &str = "workPlanes";
/// The start of each key as text.
const KEY_START: &str = "4f4b524b";

/// Rename the bodies of `forms` in each section of the file but the one with the features.
pub(super) fn rename_bodies(root: &mut Mapping, forms: &BTreeSet<u64>) {
    let sections = std::mem::take(root);
    *root = sections
        .into_iter()
        .map(|(name, section)| (renamed(name, forms), renamed(section, forms)))
        .collect();
}

fn renamed(value: Value, forms: &BTreeSet<u64>) -> Value {
    match value {
        Value::String(text) => Value::String(present_key(&text, forms).unwrap_or(text)),
        Value::Sequence(items) => items.into_iter().map(|it| renamed(it, forms)).collect(),
        Value::Mapping(items) => {
            let items = items.into_iter().map(|(name, item)| {
                let is_features = name.as_str() == Some(FEATURES);
                let item = if is_features {
                    item
                } else {
                    renamed(item, forms)
                };
                (renamed(name, forms), item)
            });
            Value::Mapping(items.collect())
        }
        other => other,
    }
}

/// The present key for the key of an old body.
fn present_key(text: &str, forms: &BTreeSet<u64>) -> Option<String> {
    if !text.starts_with(KEY_START) {
        return None;
    }
    let key = decode_hex_key(text).ok()?;
    let envelope = ReferenceEnvelope::decode(&key).ok()?;
    let (form, kind) = (envelope.context, envelope.kind);
    if kind != BODY_KIND || !forms.contains(&form) {
        return None;
    }
    let document = SemanticReferenceName::decode(&key).ok()?.document();
    let named = |tag| {
        let name = SemanticReferenceName::new(document, form, BODY_KIND, tag, "body", &[1]);
        name.ok()?.encode().ok()
    };
    let is_old = OLD_TAGS.iter().any(|tag| named(tag).as_ref() == Some(&key));
    is_old
        .then(|| named(FORM_TAG))
        .flatten()
        .map(|key| hex_key(&key))
}

#[cfg(test)]
#[path = "body_keys_tests.rs"]
mod tests;
