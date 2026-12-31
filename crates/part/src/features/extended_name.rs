// SPDX-License-Identifier: GPL-2.0-only
//! What the browser adds to the name of a feature while Show Extended Names is on.
use super::{PartFeatureKind, PartFeatureSlice, extrude, spec_for, surfacing_slices::linked_sizes};
use crate::{
    document::PartDocument,
    feature::{FeatureId, part::PartFeatureDefinition, sketch_prism::PrismBoolean},
};
use oblikovati_api::wire::FeatureScalar;
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure};

const NEW_SOLID: &str = "New Solid";

impl PartFeatureSlice {
    /// The operation and the first size of a feature, such as "New Solid, 20 mm".
    ///
    /// The result is `None` for a feature that has neither of them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartFeatureSlice};
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(PartFeatureSlice::extended_name(&doc, DatumFeatureId(7)), None);
    /// ```
    pub fn extended_name(doc: &PartDocument, id: FeatureId) -> Option<String> {
        let feature = doc.features().get(id).ok()?;
        let definition = feature.definition();
        let words = [operation(definition), size(doc, definition)];
        let words: Vec<_> = words.into_iter().flatten().collect();
        (!words.is_empty()).then(|| words.join(", "))
    }
}

/// Only a feature that sweeps a profile makes a body or changes one.
fn operation(definition: &PartFeatureDefinition) -> Option<String> {
    let changes = match definition {
        PartFeatureDefinition::SketchPrism(it) => it.boolean_operation(),
        PartFeatureDefinition::SketchRevolve(it) => it.boolean_target().map(|it| it.0),
        PartFeatureDefinition::SketchSweep(it) => it.boolean_target().map(|it| it.0),
        PartFeatureDefinition::SketchCoil(it) => it.boolean_target().map(|it| it.0),
        _ => return None,
    };
    Some(changes.map_or_else(|| NEW_SOLID.to_owned(), |it: PrismBoolean| it.to_string()))
}

/// An extrusion up to a face has no depth of its own, thus its text names that end.
fn size(doc: &PartDocument, definition: &PartFeatureDefinition) -> Option<String> {
    if let PartFeatureDefinition::SketchPrism(prism) = definition
        && let Some(end) = extrude::ends::end_without_depth(prism)
    {
        return Some(end.to_owned());
    }
    let kind = PartFeatureKind::from_definition(definition)?;
    let current = linked_sizes::current(definition, doc.parameters());
    let sizes = (spec_for(kind).scalars)(&current, doc.parameters());
    let units = doc.parameters().units();
    sizes.iter().find_map(|it| in_document_unit(it, units))
}

fn in_document_unit(size: &FeatureScalar, units: &UnitsOfMeasure) -> Option<String> {
    let quantity = match size.unit.as_str() {
        "cm" => Quantity::new(size.value, Dimension::Length),
        "deg" => Quantity::new(size.value.to_radians(), Dimension::Angle),
        _ => return None,
    };
    units.format_precise(quantity).ok()
}
