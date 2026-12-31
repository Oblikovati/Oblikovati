// SPDX-License-Identifier: GPL-2.0-only
//! Curves on a bent surface: their distance, their points, and their seam.
use super::{SurfaceCurvePoints, SurfaceCurveShape};
use crate::{
    surfacing::{NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
    vec3,
};

const POINTS: [[f64; 2]; 5] = [[0.2, 0.2], [0.7, 0.1], [0.9, 0.6], [0.5, 0.9], [0.1, 0.7]];

fn arch() -> NurbsSurfacePatch {
    let row =
        |x: f64, lift: f64| [0.0, 3.0, 6.0, 9.0].map(|y: f64| [x, y, lift + y * (9.0 - y) * 0.1]);
    let rows = [row(0.0, 0.0), row(3.0, 2.0), row(6.0, 2.0), row(9.0, 0.0)];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch {
        u_degree: 3,
        v_degree: 3,
        cv_grid: rows.map(|row| row.to_vec()).to_vec(),
        weights: None,
        u_knots: knots.clone(),
        v_knots: knots,
    }
}

fn shape(degree: usize, closed: bool, mode: SurfaceCurvePoints) -> SurfaceCurveShape {
    SurfaceCurveShape {
        uv_points: POINTS.to_vec(),
        mode,
        degree,
        closed,
        visual: false,
    }
}

fn distance_to(curve: &NurbsCurve3D, point: [f64; 3]) -> f64 {
    let (start, end) = curve.domain();
    let at = |place: usize| curve.eval(start + (end - start) * place as f64 / 20_000.0);
    let distances = (0..=20_000).map(|place| vec3::dist(at(place), point));
    distances.fold(f64::MAX, f64::min)
}

#[test]
fn each_curve_goes_through_its_points_and_stays_on_the_surface() {
    let patch = arch();
    for (degree, closed) in [(1, false), (3, false), (1, true), (2, true), (3, true)] {
        let made = shape(degree, closed, SurfaceCurvePoints::EditPoints).on(&patch);
        let (curve, distance) = made.unwrap();
        assert!(distance <= 1e-5, "degree {degree}: {distance}");
        for [u, v] in POINTS {
            let gap = distance_to(&curve, patch.eval(u, v));
            assert!(gap < 1e-2, "degree {degree}, closed {closed}: {gap}");
        }
    }
}

#[test]
fn a_closed_curve_has_a_smooth_seam() {
    let made = shape(3, true, SurfaceCurvePoints::EditPoints).on(&arch());
    let (curve, _) = made.unwrap();
    let poles = &curve.control_points;
    let last = poles.len() - 1;
    assert!(vec3::dist(poles[0], poles[last]) < 1e-9);
    let direction = |from, to| vec3::normalize(vec3::sub(to, from), 1e-12).unwrap();
    let leave = direction(poles[0], poles[1]);
    let arrive = direction(poles[last - 1], poles[last]);
    assert!(vec3::dist(leave, arrive) < 1e-6, "{leave:?} {arrive:?}");
}

#[test]
fn control_points_hold_only_the_ends_of_an_open_curve() {
    let patch = arch();
    let made = shape(3, false, SurfaceCurvePoints::ControlPoints).on(&patch);
    let (curve, _) = made.unwrap();
    let [start, middle] = [POINTS[0], POINTS[2]].map(|[u, v]| patch.eval(u, v));
    assert!(vec3::dist(curve.eval(curve.domain().0), start) < 1e-9);
    assert!(distance_to(&curve, middle) > 0.1);
}

#[test]
fn a_curve_off_the_surface_or_with_too_few_points_is_refused() {
    let mut off = shape(3, false, SurfaceCurvePoints::EditPoints);
    off.uv_points[2] = [1.4, 0.5];
    assert!(off.on(&arch()).unwrap_err().contains("leaves the surface"));
    let mut few = shape(3, true, SurfaceCurvePoints::EditPoints);
    few.uv_points.truncate(3);
    assert!(few.on(&arch()).unwrap_err().contains("4 points or more"));
}
