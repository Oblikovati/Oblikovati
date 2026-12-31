// SPDX-License-Identifier: GPL-2.0-only
//! A trim boundary that follows one curve between straight sides (#4405).
use super::{
    CurveOnSurface2D,
    trim::{bspline_face_with_loops, linear_pcurve_use, sheet_body_from_faces, signed_area_2d},
};
use crate::{
    feature::non_parametric_base::{
        BrepBodyModel, BrepEdgeUseModel, BrepLoopModel, BsplineCurve2dModel,
    },
    surfacing::primary_surfaces::NurbsSurfacePatch,
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};

/// Places on the curve that tell on which side of it the corners are.
const PLACES: usize = 64;

/// The part of `patch` between `curve` and the straight lines from its end through `corners` to
/// its start. A polygon through places of the curve leaves it between these places, but this
/// boundary is one edge on the curve.
pub(crate) fn trim_surface_along_curve(
    patch: &NurbsSurfacePatch,
    curve: &CurveOnSurface2D,
    corners: &[[f64; 2]],
) -> BrepBodyModel {
    let bspline = patch.to_bspline_surface_model();
    let boundary = vec![closed_loop(curve, corners)];
    sheet_body_from_faces(vec![bspline_face_with_loops(&bspline, boundary)])
}

/// The curve and the straight sides, against the clock.
fn closed_loop(curve: &CurveOnSurface2D, corners: &[[f64; 2]]) -> BrepLoopModel {
    let [start, end] = [0.0, 1.0].map(|at| curve.eval(at));
    let mut path = vec![end];
    path.extend(corners);
    path.push(start);
    let is_ccw = encloses_ccw(curve, corners);
    if !is_ccw {
        path.reverse();
    }
    let mut uses = vec![curve_use(curve, !is_ccw)];
    let is_side =
        |[a, b]: &&[[f64; 2]; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) > GEOMETRIC_COINCIDENCE_TOL;
    let sides = path.array_windows::<2>().filter(is_side);
    uses.extend(sides.map(|[a, b]| linear_pcurve_use(*a, *b)));
    BrepLoopModel { uses }
}

fn encloses_ccw(curve: &CurveOnSurface2D, corners: &[[f64; 2]]) -> bool {
    let places = (0..=PLACES).map(|i| curve.eval(i as f64 / PLACES as f64));
    let polygon: Vec<_> = places.chain(corners.iter().copied()).collect();
    signed_area_2d(&polygon) > 0.0
}

fn curve_use(curve: &CurveOnSurface2D, is_reversed: bool) -> BrepEdgeUseModel {
    let mut model = curve.to_bspline_curve2d_model();
    if is_reversed {
        reverse(&mut model);
    }
    BrepEdgeUseModel {
        edge: 0,
        opposed: false,
        pcurve: Some(model),
    }
}

/// The same curve from its end to its start, with the same domain.
fn reverse(curve: &mut BsplineCurve2dModel) {
    curve.poles.reverse();
    if let Some(weights) = &mut curve.weights {
        weights.reverse();
    }
    if let [first, .., last] = curve.knots[..] {
        curve.knots.reverse();
        let mirrored = |knot: &mut f64| *knot = first + last - *knot;
        curve.knots.iter_mut().for_each(mirrored);
    }
}

#[cfg(test)]
#[path = "curve_loop_tests.rs"]
mod tests;
