// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::{SketchSpline2D, SketchSplineKind};
fn offset_owner() -> Sketch2D {
    use SketchSplineKind::Control;
    let [a, b, parent, offset] = [1, 2, 3, 4].map(SketchEntityId);
    let mut sketch = Sketch2D::default();
    sketch.add_point(a, [0.0, 0.0]).unwrap();
    sketch.add_point(b, [1.0, 0.0]).unwrap();
    let spline = SketchSpline2D::new(parent, vec![a, b], false, Control).unwrap();
    sketch.add_spline(spline).unwrap();
    sketch
        .add_offset_spline(SketchOffsetSpline2D::new(offset, parent, -1.0).unwrap())
        .unwrap();
    sketch
}
#[test]
fn offset_candidate_writeback_validates_finite_signed_distance_atomically() {
    let sketch = offset_owner();
    let mut values = sketch.variable_values();
    assert_eq!(sketch.offset_spline_column(SketchEntityId(4)).unwrap(), 4);
    values[4] = -3.0;
    let candidate = sketch.candidate_values(&values).unwrap();
    assert_eq!(
        candidate
            .offset_spline(SketchEntityId(4))
            .unwrap()
            .distance(),
        -3.0
    );
    assert_bad_offset_candidate(&sketch, values);
}
fn assert_bad_offset_candidate(sketch: &Sketch2D, mut values: Vec<f64>) {
    values[4] = f64::INFINITY;
    assert!(sketch.candidate_values(&values).is_err());
    assert_eq!(
        sketch.offset_spline(SketchEntityId(4)).unwrap().distance(),
        -1.0
    );
    let error = sketch
        .offset_spline_column(SketchEntityId(99))
        .unwrap_err()
        .to_string();
    assert!(error.contains("99"));
    assert!(error.contains("expected"));
}
