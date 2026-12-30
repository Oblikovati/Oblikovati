// SPDX-License-Identifier: GPL-2.0-only
//! Keep Originals: the source of an edit stays in the part, or the result replaces it (#4405).
use super::{panel_parts::toggle, source_args::SourceArgs};
use crate::{
    document::PartDocument,
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingFeatureDefinition},
    features::{add_registry::AddedFeature, field::FieldBlueprint, wire_helpers::wire_err},
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// The panel field and the argument.
pub(super) const KEEP_ORIGINALS: &str = "keepOriginals";

pub(super) const fn keep_originals(default_checked: bool) -> FieldBlueprint {
    toggle(KEEP_ORIGINALS, "Keep Originals", default_checked)
}

impl SourceArgs<'_> {
    /// An argument that is true or false, or `default` when the request does not have it.
    pub(super) fn switch(self, key: &str, default: bool) -> Result<bool, DomainError> {
        match self.args.get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(Value::Bool(on)) => Ok(*on),
            Some(other) => Err(wire_err(
                format!("{} {other}", self.label(key)),
                "true or false",
            )),
        }
    }
}

/// Record on a new feature whether its source stays. A sketch and a solid always keep their curves,
/// thus only a curve of a surface tool can be replaced.
pub(super) fn with_kept_source(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    (name, made): (String, PartFeatureDefinition),
) -> AddedFeature {
    let keeps = source.switch(KEEP_ORIGINALS, true)?;
    let PartFeatureDefinition::Surfacing(definition) = made else {
        return Ok((name, made));
    };
    let definition = definition.with_kept_source(keeps);
    if !keeps && !replaces_source(&definition, doc) {
        let subject = format!("{} false", source.label(KEEP_ORIGINALS));
        let expected = "a curve that a surface tool made; a sketch or a solid keeps its curves";
        return Err(wire_err(subject, expected));
    }
    Ok((name, PartFeatureDefinition::Surfacing(Box::new(definition))))
}

/// Whether the result takes the place of the body of its source.
pub(super) fn replaces_source(definition: &SurfacingFeatureDefinition, doc: &PartDocument) -> bool {
    let source = definition.in_place_target_feature_id();
    let source = source.and_then(|id| doc.features().get(id).ok());
    source.is_some_and(|feature| definition.can_replace(feature.definition()))
}
