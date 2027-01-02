// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::work_point::{WorkPointConstruction, WorkPointDefinition, WorkPointRecipe},
    sketch::Sketch2D,
};

const SKETCH: DocumentSketchId = DocumentSketchId(4);

/// Two lines: entity 5 from (0, 0) to (2, 0), and entity 6 from (2, 0) to (2, 4).
fn sketches() -> DocumentSketches {
    let mut sketch = Sketch2D::default();
    for (id, at) in (1..).zip([[0.0, 0.0], [2.0, 0.0], [2.0, 4.0]]) {
        sketch.add_point(SketchEntityId(id), at).unwrap();
    }
    for (id, [start, end]) in (5..).zip([[1, 2], [2, 3]]) {
        let ends = [SketchEntityId(start), SketchEntityId(end)];
        sketch.add_line(SketchEntityId(id), ends).unwrap();
    }
    let mut sketches = DocumentSketches::default();
    sketches
        .add(SKETCH, "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    sketches
}

fn on_line(param: f64) -> PointAttachment {
    let curve = SketchCurveRef {
        sketch: SKETCH,
        curve: SketchEntityId(6),
    };
    PointAttachment::SketchCurve { curve, param }
}

#[test]
fn a_sketch_curve_has_a_number_and_a_shape() {
    let sketches = sketches();
    let curve = SketchCurveRef::numbered(&sketches, SKETCH, 1).unwrap();
    assert_eq!(curve.curve, SketchEntityId(6));
    assert_eq!(curve.number(&sketches), Some(1));
    assert!(
        curve
            .edge(&sketches, &WorkGeometryEvaluation::default())
            .is_ok()
    );
    let refused = SketchCurveRef::numbered(&sketches, SKETCH, 2).unwrap_err();
    assert!(refused.contains("curve 2"), "{refused}");
    assert!(SketchCurveRef::numbered(&sketches, DocumentSketchId(9), 0).is_err());
    let gone = SketchCurveRef {
        curve: SketchEntityId(9),
        ..curve
    };
    assert_eq!(gone.number(&sketches), None);
    let refused = gone.edge(&sketches, &WorkGeometryEvaluation::default());
    assert!(refused.is_err());
}

#[test]
fn an_attached_point_comes_back_from_its_text() {
    let point = WorkPointDefinition::new(WorkPointConstruction::Attached(on_line(0.25))).unwrap();
    let text = serde_yaml_ng::to_string(&point.recipe()).unwrap();
    let recipe: WorkPointRecipe = serde_yaml_ng::from_str(&text).unwrap();
    assert!(recipe.is_attached());
    let read = WorkPointDefinition::from_recipe(recipe).unwrap();
    assert!(read.same_recipe(&point));
    assert_eq!(read.attachment().unwrap().parameters(), [0.25]);
    let keys = read.reads();
    assert!(keys.keys().contains(&FeatureReadKey::Sketch(4)));
}

#[test]
fn a_parameter_that_is_no_number_is_refused() {
    let refused = WorkPointDefinition::new(WorkPointConstruction::Attached(on_line(f64::NAN)));
    assert!(refused.unwrap_err().to_string().contains("NaN"));
}
