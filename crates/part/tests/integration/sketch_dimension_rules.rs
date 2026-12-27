// SPDX-License-Identifier: GPL-2.0-only
//! The values that a sketch dimension can have, and the names that new dimensions get (#4430).

use crate::support::{part_doc, xy_at_z};
use oblikovati_api::{types::MODEL_PARAM, wire::AddDimensionArgs};
use oblikovati_foundation::{Document, SketchConstraintId};
use oblikovati_part::{PartCodec, PartDocument};
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId};

const CIRCLE: SketchEntityId = SketchEntityId(41);

fn part_with_circle() -> (PartDocument, DocumentSketchId) {
    let mut geometry = Sketch2D::default();
    geometry.add_point(SketchEntityId(40), [0.0, 0.0]).unwrap();
    geometry
        .add_circle(CIRCLE, SketchEntityId(40), 2.0)
        .unwrap();
    let mut part = part_doc(71, "Sizes");
    let sketch = part.add_sketch("Sketch1", xy_at_z(0.0), geometry).unwrap();
    (part, sketch)
}

fn add_size(part: &mut PartDocument, sketch: DocumentSketchId, kind: &str) -> String {
    let request = AddDimensionArgs {
        kind: kind.into(),
        entities: Some(vec![CIRCLE.0]),
        expression: "20 mm".into(),
        ..Default::default()
    };
    let added = part.add_sketch_dimension(sketch, &request).unwrap();
    added.parameter
}

fn delete_sizes(part: &mut PartDocument, sketch: DocumentSketchId) {
    let geometry = part.sketches().get(sketch).unwrap().geometry();
    let sizes = geometry.dimension_parameters().into_iter();
    let sizes: Vec<_> = sizes.map(|(id, _)| SketchConstraintId(id)).collect();
    part.delete_sketch_items(sketch, &[], &sizes).unwrap();
}

/// Regression (#4430): the edit accepted zero, the solver refused it, and each later read of the
/// sketch failed.
#[test]
fn a_size_that_the_dimension_cannot_have_is_refused_and_changes_nothing() {
    for (kind, wrong) in [
        ("radius", "0 mm"),
        ("diameter", "0 mm"),
        ("radius", "-4 mm"),
    ] {
        let (mut part, sketch) = part_with_circle();
        let name = add_size(&mut part, sketch, kind);
        let before = part.sketches().clone();

        let refusal = part.set_parameter_expression(&name, wrong).unwrap_err();

        let refusal = refusal.to_string();
        assert!(refusal.contains("expected"), "{kind} {wrong}: {refusal}");
        assert!(part.sketches().same_evaluated_state(&before));
        let kept = part.parameters().find(&name).unwrap();
        assert_eq!(part.parameters().get(kept).unwrap().source, "20 mm");
        part.set_parameter_expression(&name, "30 mm").unwrap();
    }
}

#[test]
fn a_sheet_with_an_impossible_size_is_refused() {
    let (mut part, sketch) = part_with_circle();
    let name = add_size(&mut part, sketch, "radius");
    let mut sheet = part.parameters().clone();
    sheet
        .insert_expression(900, "width", MODEL_PARAM, "5 mm")
        .unwrap();
    part.replace_parameters(sheet.clone()).unwrap();

    let id = sheet.find(&name).unwrap();
    sheet.set_expression(id, "width - 5 mm").unwrap();
    let refusal = part.replace_parameters(sheet).unwrap_err().to_string();

    assert!(refusal.contains("value 0: expected"), "{refusal}");
}

#[test]
fn the_name_of_a_deleted_dimension_is_not_used_again_also_after_a_save() {
    let (mut part, sketch) = part_with_circle();
    assert_eq!(add_size(&mut part, sketch, "radius"), "d0");
    delete_sizes(&mut part, sketch);
    assert_eq!(add_size(&mut part, sketch, "radius"), "d1");
    delete_sizes(&mut part, sketch);

    let saved = PartCodec::save_opd(&part).unwrap();
    let mut opened = PartCodec::load_opd(&saved).unwrap();

    assert_eq!(add_size(&mut opened, sketch, "radius"), "d2");
    assert_eq!(opened.base().metadata().display_name, "Sizes");
}
