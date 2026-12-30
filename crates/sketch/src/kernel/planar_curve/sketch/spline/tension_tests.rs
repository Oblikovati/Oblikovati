// SPDX-License-Identifier: GPL-2.0-only
//! The shape of a fit spline with tension, measured on the resolved curve.

use super::super::resolve;
use crate::kernel::{
    planar_curve::PlanarGeometry,
    planar_spline::{PlanarSplineDefinition, evaluate_planar_spline},
};
use crate::sketch::{Sketch2D, SketchEntityId as Id, SketchSpline2D, SketchSplineKind};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;

const SPLINE: Id = Id(1);
const FIT: [[f64; 2]; 4] = [[0.0, 0.0], [2.0, 2.0], [5.0, 1.0], [7.0, -2.0]];

/// The curve through FIT, and the parameters of its fit points.
fn shape(tension: u8, closed: bool) -> (PlanarSplineDefinition, Vec<f64>) {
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
    sketch.set_spline_tension(SPLINE, tension).unwrap();
    let curve = resolve(&sketch.read_index(), sketch.spline(SPLINE).unwrap(), 1e-8).unwrap();
    let PlanarGeometry::Spline(shape) = curve.definition.geometry else {
        panic!("expected a spline")
    };
    (shape, curve.spline_construction.unwrap().stations)
}

fn length(shape: &PlanarSplineDefinition, stations: &[f64]) -> f64 {
    let (from, to) = (stations[0], stations[stations.len() - 1]);
    let at = |part: usize| from + (to - from) * part as f64 / 400.0;
    let places: Vec<_> = (0..=400)
        .map(|part| {
            evaluate_planar_spline(shape, at(part), 0.0)
                .unwrap()
                .position
        })
        .collect();
    let steps = places.windows(2);
    steps
        .map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]))
        .sum()
}

#[test]
fn a_tight_spline_goes_through_its_fit_points_in_the_same_directions() {
    for closed in [false, true] {
        let (free, stations) = shape(0, closed);
        let (tight, _) = shape(100, closed);
        for (at, fit) in stations.iter().zip(FIT) {
            let [free, tight] =
                [&free, &tight].map(|shape| evaluate_planar_spline(shape, *at, 0.0).unwrap());
            let gap = (tight.position[0] - fit[0]).hypot(tight.position[1] - fit[1]);
            assert!(gap < 1e-9, "closed {closed}, fit point {fit:?}: {gap}");
            let [a, b] = [free.tangent, tight.tangent];
            let turn = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
            assert!(
                turn.abs() < 1e-9,
                "closed {closed}, fit point {fit:?}: {turn}"
            );
        }
    }
}

#[test]
fn more_tension_brings_the_curve_nearer_to_the_straight_lines() {
    for closed in [false, true] {
        let ends = FIT.iter().zip(FIT.iter().cycle().skip(1));
        let straight = ends.take(if closed { 4 } else { 3 });
        let straight: f64 = straight
            .map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1]))
            .sum();
        let lengths = [0, 50, 100].map(|tension| {
            let (curve, stations) = shape(tension, closed);
            length(&curve, &stations)
        });
        assert!(
            lengths[0] > lengths[1] && lengths[1] > lengths[2],
            "{lengths:?}"
        );
        assert!(lengths[2] > straight - 1e-9, "{lengths:?} and {straight}");
        assert!(lengths[2] < straight * 1.01, "{lengths:?} and {straight}");
    }
}
