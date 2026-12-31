// SPDX-License-Identifier: GPL-2.0-only
//! A trim boundary with one curved side (#4405).
use super::*;
use crate::surfacing::primary_surfaces::primitive_plane;

/// A curve in the unit square from the low side to the high side, away from the middle.
fn arch() -> CurveOnSurface2D {
    CurveOnSurface2D {
        degree: 2,
        control_points: vec![[0.6, 0.0], [0.9, 0.3], [0.6, 1.0]],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        max_3d_residual: 0.0,
    }
}

fn start_and_end(side: &BrepEdgeUseModel) -> [[f64; 2]; 2] {
    let poles = &side.pcurve.as_ref().unwrap().poles;
    [&poles[0], &poles[poles.len() - 1]].map(|pole| [pole.x, pole.y])
}

/// On each side of the curve, the loop turns against the clock and each edge starts where the edge
/// before it ends.
#[test]
fn the_loop_is_closed_with_one_curved_edge() {
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap();
    for (far, start) in [(0.0, [0.6, 0.0]), (1.0, [0.6, 1.0])] {
        let body = trim_surface_along_curve(&plane, &arch(), &[[far, 1.0], [far, 0.0]]);
        let uses = &body.faces[0].loops[0].uses;
        assert_eq!(uses.len(), 4);
        assert_eq!(start_and_end(&uses[0])[0], start, "{far}");
        for (index, side) in uses.iter().enumerate() {
            let next = &uses[(index + 1) % uses.len()];
            assert_eq!(start_and_end(side)[1], start_and_end(next)[0]);
        }
    }
}

#[test]
fn a_corner_at_the_end_of_the_curve_makes_no_edge() {
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap();
    let body = trim_surface_along_curve(&plane, &arch(), &[[0.6, 1.0], [0.0, 0.0]]);
    assert_eq!(body.faces[0].loops[0].uses.len(), 3);
}

#[test]
fn a_reversed_curve_has_the_same_places() {
    let mut curve = arch();
    curve.control_points.push([0.5, 1.0]);
    curve.knots = vec![0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0];
    let model = curve_use(&curve, true).pcurve.unwrap();
    let back = CurveOnSurface2D {
        control_points: model.poles.iter().map(|pole| [pole.x, pole.y]).collect(),
        knots: model.knots,
        ..curve.clone()
    };
    for at in [0.0, 0.3, 1.0] {
        let [a, b] = [curve.eval(at), back.eval(1.0 - at)];
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-12, "{a:?} {b:?}"); // tol:numeric
    }
}
