// SPDX-License-Identifier: GPL-2.0-only
//! The label of a dimension before its placement (#4430).

use crate::document_sketch::{DocumentSketchId, DocumentSketches};
use crate::sketch::SketchPlane;
use crate::tests::shape_fixture::*;
use oblikovati_api::wire::AddDimensionArgs;

const SKETCH: DocumentSketchId = DocumentSketchId(500);

fn sketches() -> DocumentSketches {
    let mut sketches = DocumentSketches::default();
    let added = sketches.add(SKETCH, "Sketch1", SketchPlane::xy(), sketch_of_each_shape());
    added.expect("sketch");
    sketches
}

fn size(kind: &str, entity: u64, expression: &str) -> AddDimensionArgs {
    AddDimensionArgs {
        kind: kind.into(),
        entities: Some(vec![entity]),
        expression: expression.into(),
        text_point: Some(vec![15.0, 3.0]),
        ..Default::default()
    }
}

#[test]
fn a_preview_shows_the_size_at_the_pointer_and_changes_nothing() {
    let (before, sheet) = (sketches(), no_parameters());
    let sketches = before.clone();
    let radius = size("radius", CIRCLE, "10 mm");
    let label = sketches.dimension_preview(SKETCH, (&radius, "d0"), &sheet);
    let label = label.expect("radius");
    assert_eq!(
        (label.text.as_str(), label.parameter.as_str()),
        ("10", "d0")
    );
    assert_eq!(label.at, [15.0, 3.0, 0.0]);
    assert!(label.line.is_some(), "the leader follows the pointer");
    assert_eq!(sketches, before);
}

#[test]
fn a_size_that_the_entity_does_not_have_gives_no_preview() {
    let length = size("arcLength", CIRCLE, "10 mm");
    let refused = sketches().dimension_preview(SKETCH, (&length, "d0"), &no_parameters());
    assert!(refused.is_err(), "{refused:?}");
}
