// SPDX-License-Identifier: GPL-2.0-only
//! The two sides of a surface along an open curve (#4253, #4405).

use super::{
    TrimExtendError,
    cos::hypot2,
    trim_chain::LoopPair,
    uv_notch::{edge_split_params, point_on_polygon_boundary},
    uv_poly::{natural_uv_polygon, point_in_polygon, push_dedup},
};
use crate::{
    surfacing::primary_surfaces::NurbsSurfacePatch, tolerances::SPATIAL_CLOSURE_TOL_CM, vec3,
};

const BOUNDARY_TOL: f64 = 1e-6;
pub(super) const NO_REGION: &str = "Boundary does not enclose a region";

type UvLoopPair = (Vec<[f64; 2]>, Vec<[f64; 2]>);

/// Split the UV domain into the polygons on the left and on the right of an open UV polyline.
///
/// Each end of the line must be at the edge of `region` or out of it. An end inside the region does
/// not close a boundary, and a line from there to an edge is not in the curve of the user.
/// Example: `let (left, right) = split_uv_domain_with_open_curve(&patch, &cut, (&outer, &holes))?;`
pub(super) fn split_uv_domain_with_open_curve(
    patch: &NurbsSurfacePatch,
    curve: &[[f64; 2]],
    region: LoopPair<'_>,
) -> Result<UvLoopPair, TrimExtendError> {
    let corners = natural_uv_polygon(patch);
    let curve = without_ends_along_edge(curve, &corners);
    let (sb, ss) = closed_end(patch, curve[0], region)?;
    let (eb, se) = closed_end(patch, curve[curve.len() - 1], region)?;
    if hypot2(sb, eb) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(TrimExtendError::InvalidInput(format!(
            "{NO_REGION}: both ends of the trim curve are at the point {sb:?} of the edge"
        )));
    }
    let cut = build_snapped_polyline(curve, sb, eb);
    Ok(domain_halves(cut, (ss, se), &corners))
}

/// The projection of a curve that continues past the surface goes along the edge. That part cuts
/// nothing.
pub(super) fn without_ends_along_edge<'a>(
    curve: &'a [[f64; 2]],
    edge: &[[f64; 2]],
) -> &'a [[f64; 2]] {
    let along = |pair: &[[f64; 2]]| {
        let middle = [
            0.5 * (pair[0][0] + pair[1][0]),
            0.5 * (pair[0][1] + pair[1][1]),
        ];
        point_on_polygon_boundary(middle, edge)
    };
    let mut rest = curve;
    while rest.len() > 2 && along(&rest[..2]) {
        rest = &rest[1..];
    }
    while rest.len() > 2 && along(&rest[rest.len() - 2..]) {
        rest = &rest[..rest.len() - 1];
    }
    rest
}

/// The place on the natural edge that closes the boundary at this end of the curve.
pub(super) fn closed_end(
    patch: &NurbsSurfacePatch,
    end: [f64; 2],
    region: LoopPair<'_>,
) -> Result<([f64; 2], f64), TrimExtendError> {
    let edge = snap_to_uv_boundary(end, patch.u_domain(), patch.v_domain());
    let gap = length_in_region(patch, (end, edge.0), region);
    if gap <= SPATIAL_CLOSURE_TOL_CM {
        return Ok(edge);
    }
    let at = patch.eval(end[0], end[1]);
    Err(TrimExtendError::InvalidInput(format!(
        "{NO_REGION}: the trim curve ends at {at:?} cm, {gap:.4} cm from the edge of the surface, \
         expected a curve that reaches the edge at both ends"
    )))
}

/// The length in cm of the parts of a UV line that are in the region.
fn length_in_region(
    patch: &NurbsSurfacePatch,
    (from, to): ([f64; 2], [f64; 2]),
    region: LoopPair<'_>,
) -> f64 {
    let at = |t: f64| [0, 1].map(|axis| from[axis] + t * (to[axis] - from[axis]));
    let point = |t: f64| patch.eval(at(t)[0], at(t)[1]);
    let boundaries = std::iter::once(region.0).chain(region.1.iter().map(Vec::as_slice));
    let mut cuts: Vec<f64> = boundaries
        .flat_map(|boundary| edge_split_params(from, to, boundary))
        .chain([1.0])
        .collect();
    cuts.sort_by(f64::total_cmp);
    let parts = cuts.windows(2).map(|pair| (pair[0], pair[1]));
    let inside = parts.filter(|(a, b)| is_in_region(at(0.5 * (a + b)), region));
    inside.map(|(a, b)| vec3::dist(point(a), point(b))).sum()
}

pub(super) fn is_in_region(place: [f64; 2], (outer, holes): LoopPair<'_>) -> bool {
    point_in_polygon(place, outer)
        && !point_on_polygon_boundary(place, outer)
        && !holes.iter().any(|hole| point_in_polygon(place, hole))
}

fn domain_halves(
    cut: Vec<[f64; 2]>,
    (start, end): (f64, f64),
    corners: &[[f64; 2]; 4],
) -> UvLoopPair {
    let mut right: Vec<_> = cut.iter().rev().copied().collect();
    append_ccw_boundary_corners(&mut right, start, end, corners);
    let mut left = cut;
    append_ccw_boundary_corners(&mut left, end, start, corners);
    (left, right)
}

fn build_snapped_polyline(
    curve: &[[f64; 2]],
    start_bnd: [f64; 2],
    end_bnd: [f64; 2],
) -> Vec<[f64; 2]> {
    let mut poly = Vec::with_capacity(curve.len() + 2);
    poly.push(start_bnd);
    for &pt in curve.iter().chain(std::iter::once(&end_bnd)) {
        push_dedup(&mut poly, pt);
    }
    poly
}

/// Project a UV point onto the nearest edge of `[u_min, u_max] x [v_min, v_max]`, returning
/// `(boundary_point, ccw_perimeter_param)` where `s in [0, 4)`.
fn snap_to_uv_boundary(
    pt: [f64; 2],
    (u0, u1): (f64, f64),
    (v0, v1): (f64, f64),
) -> ([f64; 2], f64) {
    let tol = crate::tolerances::SINGULARITY_TOL;
    let (du, dv) = ((u1 - u0).max(tol), (v1 - v0).max(tol));
    let (u, v) = (pt[0].clamp(u0, u1), pt[1].clamp(v0, v1));
    let [bottom, others @ ..] = [
        ((v - v0).abs(), [u, v0], (u - u0) / du),
        ((u1 - u).abs(), [u1, v], 1.0 + (v - v0) / dv),
        ((v1 - v).abs(), [u, v1], 2.0 + (u1 - u) / du),
        ((u - u0).abs(), [u0, v], 3.0 + (v1 - v) / dv),
    ];
    let nearest = |a: (f64, _, _), b: (f64, _, _)| if b.0 < a.0 { b } else { a };
    let (_, place, along) = others.into_iter().fold(bottom, nearest);
    (place, along.rem_euclid(4.0))
}

/// Append all rectangle corners encountered while walking CCW along the UV boundary strictly
/// from perimeter parameter `s_from` to `s_to` (modulo 4).
fn append_ccw_boundary_corners(
    out: &mut Vec<[f64; 2]>,
    s_from: f64,
    s_to: f64,
    corners: &[[f64; 2]; 4],
) {
    let raw = (s_to - s_from).rem_euclid(4.0);
    let dist = if raw < BOUNDARY_TOL { 4.0 } else { raw };
    let mut steps: Vec<_> = corners
        .iter()
        .enumerate()
        .map(|(i, &c)| ((i as f64 - s_from).rem_euclid(4.0), c))
        .filter(|&(d, _)| d > BOUNDARY_TOL && d < dist - BOUNDARY_TOL)
        .collect();
    steps.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, c) in steps {
        push_dedup(out, c);
    }
}
