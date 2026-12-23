// SPDX-License-Identifier: GPL-2.0-only
use super::super::SpatialSketchPoint;
use super::*;
use crate::document_sketch::DocumentSketchId;

#[test]
fn evaluates_cartesian_and_rejects_degenerate_zero_curve() {
    assert!(
        sample_equation_curve(
            SpatialEquationCoordinateSystem::Cartesian,
            "0",
            "0",
            "0",
            0.0,
            1.0,
            16,
            0.1
        )
        .is_err()
    );
    let pts = sample_equation_curve(
        SpatialEquationCoordinateSystem::Cartesian,
        "t",
        "t^2",
        "0",
        -1.0,
        1.0,
        16,
        0.1,
    )
    .expect("parabola");
    assert_eq!(pts.len(), 17);
    assert!((pts[0][0] + 0.1).abs() < 1e-9);
    assert!((pts[0][1] - 0.1).abs() < 1e-9);
    assert!((pts[8][0]).abs() < 1e-9);
    assert!((pts[8][1]).abs() < 1e-9);
}

#[test]
fn equation_curve_recipe_round_trips() {
    let p0 = SpatialSketchPoint {
        id: SketchEntityId(1),
        position: [0.0, 0.0, 0.0],
    };
    let p1 = SpatialSketchPoint {
        id: SketchEntityId(2),
        position: [2.0, 0.0, 2.0],
    };
    let curve = SpatialSketchEquationCurve {
        id: SketchEntityId(3),
        coordinate_system: SpatialEquationCoordinateSystem::Cartesian,
        expr_1: "20*t".into(),
        expr_2: "0".into(),
        expr_3: "20*t".into(),
        t_min: 0.0,
        t_max: 1.0,
        start_point: p0.id,
        end_point: p1.id,
        construction: false,
    };
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        vec![p0, p1],
        Vec::new(),
    )
    .expect("sketch")
    .with_equation_curves(vec![curve.clone()])
    .expect("equation curve");
    let restored = SpatialSketch::from_recipe(&sketch.recipe()).expect("restore");
    assert!(sketch.same_recipe(&restored));
    assert_eq!(restored.equation_curves(), &[curve]);
}
