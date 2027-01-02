// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::kernel::{
    planar_curve::{PlanarGeometry, sketch::resolve_sketch_curve},
    planar_spline::evaluate_planar_spline,
};
use crate::sketch::{SketchSpline2D, SketchSplineKind};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;

const SPLINE: SketchEntityId = SketchEntityId(9);
const END: SketchEntityId = SketchEntityId(20);
const FIT: SketchSplineKind = SketchSplineKind::Fit {
    method: SPLINE_FIT_SMOOTH,
};

fn sketch(closed: bool) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let points = [[5.0, 5.0], [7.0, 6.0], [9.0, 5.0], [7.0, 3.0]];
    let ids: Vec<_> = (1..=4).map(SketchEntityId).collect();
    for (id, at) in ids.iter().zip(points) {
        sketch.add_defining_point(*id, at).unwrap();
    }
    let spline = SketchSpline2D::new(SPLINE, ids, closed, FIT).unwrap();
    sketch.add_spline(spline).unwrap();
    sketch
}

fn samples(sketch: &Sketch2D) -> Vec<[f64; 2]> {
    let curve = resolve_sketch_curve(sketch, SPLINE).unwrap();
    let PlanarGeometry::Spline(definition) = curve.geometry else {
        panic!("expected a B-spline")
    };
    (0..=20)
        .map(|step| evaluate_planar_spline(&definition, f64::from(step) / 20.0, 0.0))
        .map(|sample| sample.unwrap().position)
        .collect()
}

fn assert_same_curve(before: &[[f64; 2]], after: &[[f64; 2]]) {
    for (a, b) in before.iter().zip(after) {
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1.0e-6, "{a:?} {b:?}");
    }
}

/// The end was at a fixed position of the sketch, thus the curve bent to it.
#[test]
fn an_activated_handle_keeps_the_curve() {
    for closed in [false, true] {
        for index in 0..4 {
            let mut sketch = sketch(closed);
            let before = samples(&sketch);
            sketch
                .activate_spline_handle_at(SPLINE, index, END)
                .unwrap();
            assert_same_curve(&before, &samples(&sketch));
        }
    }
}

#[test]
fn a_reset_handle_returns_to_the_free_curve() {
    let mut sketch = sketch(false);
    let before = samples(&sketch);
    sketch.activate_spline_handle_at(SPLINE, 1, END).unwrap();
    sketch.set_position(END, [7.0, 9.0]).unwrap();
    sketch
        .set_spline_handle_mode(SPLINE, 1, SketchSplineHandleMode::Flat)
        .unwrap();
    sketch.reset_spline_handle(SPLINE, 1).unwrap();
    let handle = sketch.spline_handle(SPLINE, 1).unwrap();
    assert_eq!(handle.mode(), SketchSplineHandleMode::Curvature);
    assert_same_curve(&before, &samples(&sketch));
}

#[test]
fn a_refused_handle_leaves_no_point() {
    let mut sketch = sketch(false);
    let before = sketch.clone();
    assert!(sketch.activate_spline_handle_at(SPLINE, 7, END).is_err());
    assert!(sketch.reset_spline_handle(SPLINE, 1).is_err());
    assert_eq!(sketch, before);
}

#[test]
fn a_curve_without_a_direction_keeps_the_end_at_the_point() {
    assert_eq!(end_along([1.0, 2.0], [0.0, 0.0], 3.0), [1.0, 2.0]);
    assert_eq!(end_along([1.0, 2.0], [0.0, 4.0], 0.0), [1.0, 6.0]);
}
