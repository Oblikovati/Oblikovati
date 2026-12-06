// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::{PlanarConstraint, SketchConstraintId};
use crate::units::UnitsOfMeasure;

#[test]
fn constrained_rectangle_emits_corner_and_midpoint_translations_only() {
    let mut sketch = Sketch2D::default();
    let corners = [
        SketchEntityId(1),
        SketchEntityId(2),
        SketchEntityId(3),
        SketchEntityId(4),
    ];
    let coords = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]];
    for (id, pos) in corners.into_iter().zip(coords) {
        sketch.add_point(id, pos).unwrap();
    }
    let lines = [
        (SketchEntityId(5), [corners[0], corners[1]], true),
        (SketchEntityId(6), [corners[1], corners[2]], false),
        (SketchEntityId(7), [corners[2], corners[3]], true),
        (SketchEntityId(8), [corners[3], corners[0]], false),
    ];
    for (idx, (id, endpoints, horizontal)) in lines.into_iter().enumerate() {
        sketch.add_line(id, endpoints).unwrap();
        let relation = if horizontal {
            PlanarConstraint::Horizontal { points: endpoints }
        } else {
            PlanarConstraint::Vertical { points: endpoints }
        };
        sketch
            .add_constraint(SketchConstraintId((idx + 1) as u64), relation)
            .unwrap();
    }
    let params = ParameterCollection::new(UnitsOfMeasure::default());
    let indicators = sketch
        .freedom_indicators(&params, &[], Default::default())
        .unwrap();
    let translations = indicators
        .iter()
        .filter(|i| i.kind == FreedomIndicatorKind::Translation)
        .count();
    let rotations = indicators
        .iter()
        .filter(|i| i.kind == FreedomIndicatorKind::Rotation)
        .count();
    assert_eq!(translations, 8);
    assert_eq!(rotations, 0);
}

#[test]
fn oblique_line_emits_rotation_and_translation_indicators() {
    let mut sketch = Sketch2D::default();
    let p0 = SketchEntityId(1);
    let p1 = SketchEntityId(2);
    let line = SketchEntityId(3);
    sketch.add_point(p0, [3.0, 0.0]).unwrap();
    sketch.add_point(p1, [4.0, 0.3]).unwrap();
    sketch.add_line(line, [p0, p1]).unwrap();
    let params = ParameterCollection::new(UnitsOfMeasure::default());
    let indicators = sketch
        .freedom_indicators(&params, &[], Default::default())
        .unwrap();
    assert!(
        indicators
            .iter()
            .any(|i| i.kind == FreedomIndicatorKind::Translation)
    );
    assert!(
        indicators
            .iter()
            .any(|i| i.kind == FreedomIndicatorKind::Rotation)
    );
}
