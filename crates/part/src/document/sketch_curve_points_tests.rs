// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    eval::PartEvaluationService,
    feature::work_point::WorkPointConstruction,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::DocumentSketchId;

/// A line from (0, 0) to (4, 0) and a free line, with a point at the quarter of the first one.
fn part() -> (PartDocument, DocumentSketchId, FeatureId) {
    let mut sketch = Sketch2D::default();
    for (id, at) in (1..).zip([[0.0, 0.0], [4.0, 0.0], [0.0, 1.0], [4.0, 1.0]]) {
        sketch.add_point(SketchEntityId(id), at).unwrap();
    }
    for (id, [start, end]) in (5..).zip([[1, 2], [3, 4]]) {
        let ends = [SketchEntityId(start), SketchEntityId(end)];
        sketch.add_line(SketchEntityId(id), ends).unwrap();
    }
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Points");
    let sketch = doc
        .add_sketch("Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    let curve = SketchCurveRef {
        sketch,
        curve: SketchEntityId(5),
    };
    let attachment = PointAttachment::SketchCurve { curve, param: 0.25 };
    let point = WorkPointDefinition::new(WorkPointConstruction::Attached(attachment)).unwrap();
    let point = PartFeatureDefinition::WorkPoint(Box::new(point));
    let point = doc.append_feature("Work Point1", point).unwrap();
    (doc, sketch, point)
}

fn place(doc: &mut PartDocument, point: FeatureId) -> ([f64; 3], String) {
    let evaluated = PartEvaluationService::new().evaluate(doc).unwrap();
    let text = evaluated.feature_defect_text(point);
    (evaluated.datum_point(point).unwrap(), text)
}

#[test]
fn a_curve_of_a_panel_has_the_numbers_of_the_api() {
    let (doc, sketch, _) = part();
    let number =
        |curve: u64| doc.sketch_curve_number(&format!("sketch:{}/entity/{curve}", sketch.0));
    assert_eq!(
        [number(5), number(6), number(1)],
        [Some((0, 0)), Some((0, 1)), None]
    );
}

#[test]
fn a_deleted_curve_leaves_a_free_point_at_its_last_place() {
    let (mut doc, sketch, point) = part();
    assert_eq!(place(&mut doc, point), ([1.0, 0.0, 0.0], String::new()));
    doc.delete_sketch_items(sketch, &[SketchEntityId(6)], &[])
        .unwrap();
    assert_eq!(place(&mut doc, point).1, "");
    doc.delete_sketch_items(sketch, &[SketchEntityId(5)], &[])
        .unwrap();
    let (at, text) = place(&mut doc, point);
    assert_eq!(at, [1.0, 0.0, 0.0]);
    assert!(text.contains("Sketch1"), "{text}");
}

#[test]
fn a_deleted_sketch_leaves_a_free_point_at_its_last_place() {
    let (mut doc, sketch, point) = part();
    let mut other = doc.clone();
    let remove = doc.edit_sketches(|sketches, _, _| {
        let removed = sketches.remove(sketch);
        removed.map_err(|cause| validation_err("remove", cause))
    });
    remove.unwrap();
    other.delete_sketch(sketch).unwrap();
    for doc in [&mut doc, &mut other] {
        assert_eq!(place(doc, point).0, [1.0, 0.0, 0.0]);
    }
}
