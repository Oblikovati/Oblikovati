// SPDX-License-Identifier: GPL-2.0-only
//! The curvature at a fit point with a Flat handle, measured on the resolved curve.

use super::super::resolve;
use crate::kernel::{
    planar_curve::PlanarGeometry,
    planar_spline::{PlanarSplineDefinition, evaluate_planar_spline},
};
use crate::sketch::{
    Sketch2D, SketchEntityId as Id, SketchSpline2D, SketchSplineHandle2D, SketchSplineHandleMode,
    SketchSplineKind,
};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;

const SPLINE: Id = Id(1);
const FIT: [[f64; 2]; 4] = [[0.0, 0.0], [2.0, 2.0], [5.0, 1.0], [7.0, -2.0]];

/// A spline through FIT with a handle at this fit point.
fn shape(mode: SketchSplineHandleMode, fit: usize, closed: bool) -> PlanarSplineDefinition {
    let mut sketch = Sketch2D::default();
    let points: Vec<_> = (10..).map(Id).take(FIT.len()).collect();
    for (id, at) in points.iter().zip(FIT) {
        sketch.add_defining_point(*id, at).unwrap();
    }
    let kind = SketchSplineKind::Fit {
        method: SPLINE_FIT_SMOOTH,
    };
    let spline = SketchSpline2D::new(SPLINE, points, closed, kind).unwrap();
    sketch.add_spline(spline).unwrap();
    let end = [FIT[fit][0] + 1.0, FIT[fit][1] + 0.4];
    sketch.add_defining_point(Id(20), end).unwrap();
    let handle = SketchSplineHandle2D::new(SPLINE, fit, Id(20)).unwrap();
    sketch.add_spline_handle(handle).unwrap();
    sketch.set_spline_handle_mode(SPLINE, fit, mode).unwrap();
    let curve = resolve(&sketch.read_index(), sketch.spline(SPLINE).unwrap(), 1e-8).unwrap();
    let PlanarGeometry::Spline(shape) = curve.definition.geometry else {
        panic!("expected a spline")
    };
    shape
}

/// The turn of the tangent for each unit of length, near `at` on the side of `step`.
fn curvature(shape: &PlanarSplineDefinition, at: f64, step: f64) -> f64 {
    let [a, b] = [at, at + step].map(|t| evaluate_planar_spline(shape, t, 0.0).unwrap());
    let cross = a.tangent[0] * b.tangent[1] - a.tangent[1] * b.tangent[0];
    let dot = a.tangent[0] * b.tangent[0] + a.tangent[1] * b.tangent[1];
    let chord = (b.position[0] - a.position[0]).hypot(b.position[1] - a.position[1]);
    (cross.atan2(dot) / chord).abs()
}

fn direction(shape: &PlanarSplineDefinition, at: f64) -> f64 {
    let [x, y] = evaluate_planar_spline(shape, at, 0.0).unwrap().tangent;
    y.atan2(x)
}

#[test]
fn a_flat_handle_keeps_the_tangent_and_has_no_curvature_at_its_point() {
    let flat = shape(SketchSplineHandleMode::Flat, 1, false);
    let round = shape(SketchSplineHandleMode::Curvature, 1, false);
    let at = flat.knots[1];
    for step in [-1e-5, 1e-5] {
        assert!(curvature(&flat, at, step) < 1e-3, "side {step}");
        assert!(curvature(&round, at, step) > 0.05, "side {step}");
        // A corner would turn the tangent between the two sides.
        let turn = direction(&flat, at + step) - direction(&round, at);
        assert!(turn.abs() < 1e-4, "side {step}: {turn}");
    }
    let place = evaluate_planar_spline(&flat, at, 0.0).unwrap().position;
    assert!((place[0] - FIT[1][0]).hypot(place[1] - FIT[1][1]) < 1e-12);
}

#[test]
fn a_span_without_a_flat_end_keeps_its_shape() {
    let flat = shape(SketchSplineHandleMode::Flat, 1, false);
    let round = shape(SketchSplineHandleMode::Curvature, 1, false);
    let [start, end] = [flat.knots[2], flat.knots[3]];
    for part in [0.0, 0.2, 0.5, 0.9, 1.0] {
        let at = start + (end - start) * part;
        let [a, b] = [&flat, &round].map(|it| evaluate_planar_spline(it, at, 0.0).unwrap());
        let away = (a.position[0] - b.position[0]).hypot(a.position[1] - b.position[1]);
        assert!(away < 1e-12, "{part}: {away}");
    }
}

/// The first fit point of a closed spline is an end of the first span and of the last one.
#[test]
fn a_flat_seam_has_no_curvature_on_both_sides() {
    let flat = shape(SketchSplineHandleMode::Flat, 0, true);
    assert!(curvature(&flat, 0.0, 1e-5) < 1e-3);
    assert!(curvature(&flat, 1.0, -1e-5) < 1e-3);
}
