// SPDX-License-Identifier: GPL-2.0-only
//! The places of a curvature comb on the exact spline of its curve (#4405).

use crate::{
    surfacing::{NurbsCurve3D, align_rebuild::detach_curve_at},
    vec3::{dist, norm},
};

type Vec3 = [f64; 3];

/// The places of one piece of the curve, each with its curvature vector (1/cm). The curvature does
/// not jump in a piece.
pub(super) type CombPiece = Vec<(Vec3, Vec3)>;

/// A smaller part of the larger curvature is a rounding error and not a jump.
const SAME_CURVATURE: f64 = 1.0e-6; // tol:relative
/// Two directions with a smaller difference are the same.
const SAME_DIRECTION: f64 = 1.0e-9; // tol:angular

/// `samples` places at equal parameter steps in the part `range` (0 to 1) of `curve`. A knot where the
/// curvature jumps has two more places, because it has one curvature for each side.
///
/// # Example
/// `let pieces = comb_pieces(&curve, [0.25, 0.75], 20)?;`
pub(super) fn comb_pieces(
    curve: &NurbsCurve3D,
    range: [f64; 2],
    samples: usize,
) -> Result<Vec<CombPiece>, String> {
    let (first, last) = curve.domain();
    let ends = range.map(|part| first + (last - first) * part);
    let steps = samples.max(2) - 1;
    let at = |step: usize| ends[0] + (ends[1] - ends[0]) * step as f64 / steps as f64;
    let inner: Vec<f64> = (1..steps).map(at).collect();
    let pieces = smooth_pieces(curve)?.into_iter();
    Ok(pieces
        .filter_map(|piece| stations(&piece, ends, &inner))
        .collect())
}

/// The places of `piece` at its two ends and at the `inner` parameters; `None` outside the range.
fn stations(piece: &NurbsCurve3D, [start, end]: [f64; 2], inner: &[f64]) -> Option<CombPiece> {
    let (from, to) = piece.domain();
    let (from, to) = (from.max(start), to.min(end));
    let inside = inner.iter().copied().filter(|at| from < *at && *at < to);
    let places = [from].into_iter().chain(inside).chain([to]);
    let station = |t: f64| (piece.eval(t), piece.curvature_vector(t));
    (from < to).then(|| places.map(station).collect())
}

/// The curve, divided at each knot where its direction or its curvature jumps.
fn smooth_pieces(curve: &NurbsCurve3D) -> Result<Vec<NurbsCurve3D>, String> {
    let mut pieces = Vec::new();
    let mut rest = curve.clone();
    for knot in weak_knots(curve) {
        let (before, after) = detach_curve_at(&rest, knot)?;
        if has_jump(&before, &after) {
            pieces.push(before);
            rest = after;
        }
    }
    pieces.push(rest);
    Ok(pieces)
}

/// The inner knots with so many repeats that the curvature can jump there.
fn weak_knots(curve: &NurbsCurve3D) -> Vec<f64> {
    let (first, last) = curve.domain();
    let repeats = curve.knots.chunk_by(|a, b| a == b);
    repeats
        .filter(|knots| knots.len() + 2 > curve.degree)
        .map(|knots| knots[0])
        .filter(|knot| first < *knot && *knot < last)
        .collect()
}

fn has_jump(before: &NurbsCurve3D, after: &NurbsCurve3D) -> bool {
    let (end, start) = (before.domain().1, after.domain().0);
    let turns = match (before.unit_tangent(end), after.unit_tangent(start)) {
        (Some(a), Some(b)) => dist(a, b) > SAME_DIRECTION,
        _ => true,
    };
    let [a, b] = [before.curvature_vector(end), after.curvature_vector(start)];
    turns || dist(a, b) > SAME_CURVATURE * norm(a).max(norm(b))
}
