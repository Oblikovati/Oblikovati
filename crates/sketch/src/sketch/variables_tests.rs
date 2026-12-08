// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn candidate_shape_domain_and_missing_variable_references_are_named_errors() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let circle = SketchEntityId(2);
    sketch.add_point(center, [0.0, 0.0]).unwrap();
    sketch.add_circle(circle, center, 1.0).unwrap();
    assert!(
        sketch
            .candidate_values(&[])
            .unwrap_err()
            .to_string()
            .contains("expected 3")
    );
    assert!(
        sketch
            .candidate_values(&[0.0, 0.0, -1.0])
            .unwrap_err()
            .to_string()
            .contains("radius -1.0")
    );
    assert!(
        sketch
            .variable_column(SketchVariable::Radius(SketchEntityId(999)))
            .unwrap_err()
            .to_string()
            .contains("999")
    );
    assert!(
        sketch
            .variable_column(SketchVariable::Coordinate {
                point: SketchEntityId(999),
                axis: 0
            })
            .is_err()
    );
    assert_eq!(sketch.circles[0].radius, 1.0);
}
