// SPDX-License-Identifier: GPL-2.0-only
//! The name of a work feature in the view, which older files keep as an attribute (#4430).
//!
//! The feature has its own field now. A file with the attribute gives its value to the field when
//! the part opens, and the part has no such attribute after that.

use crate::feature::{FeatureId, FeatureSequence, part::PartFeatureDefinition};
use oblikovati_api::types::VariantValue;
use oblikovati_foundation::{AttributeTarget, DocumentBase, ReferenceEnvelope};

const SET: &str = "oblikovati.display";
const NAME: &str = "showName";
/// The kind of an attribute target that is a text.
const TEXT_TARGET: u32 = 21;

/// Give the old attributes to the features, and take them out of the metadata.
///
/// # Example
/// `move_to_features(&mut base, &mut features);`
pub(super) fn move_to_features(
    base: &mut DocumentBase,
    features: &mut FeatureSequence<PartFeatureDefinition>,
) {
    let marks = read_marks(base);
    if marks.is_empty() {
        return;
    }
    for (target, named) in marks {
        if let Some(feature) = named {
            // A mark of a deleted feature, or of an object without a name, has no effect.
            let _ = features.set_shows_name(feature, true);
        }
        base.metadata_mut().attributes.remove(&target, SET, NAME);
    }
    // The user changed nothing, thus the part has nothing to save.
    base.mark_clean();
}

fn read_marks(base: &DocumentBase) -> Vec<(AttributeTarget, Option<FeatureId>)> {
    let marks = base.metadata().attributes.find(SET, NAME);
    let marks = marks.iter();
    marks
        .map(|mark| read_mark(mark.target, &mark.attribute.value))
        .collect()
}

/// The target, and the feature whose name was in the view.
fn read_mark(
    target: &AttributeTarget,
    value: &VariantValue,
) -> (AttributeTarget, Option<FeatureId>) {
    let is_on = *value == VariantValue::Boolean(true);
    (target.clone(), feature_of(target).filter(|_| is_on))
}

/// The feature in a reference such as `plane/4`.
fn feature_of(target: &AttributeTarget) -> Option<FeatureId> {
    let envelope = ReferenceEnvelope::decode(target.encoded()).ok()?;
    let text = std::str::from_utf8(envelope.payload).ok()?;
    let (kind, number) = text.split_once('/')?;
    let is_datum = envelope.kind == TEXT_TARGET && matches!(kind, "plane" | "axis" | "point");
    number.parse().ok().map(FeatureId).filter(|_| is_datum)
}

#[cfg(test)]
#[path = "shown_names_tests.rs"]
mod tests;
