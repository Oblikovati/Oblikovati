// SPDX-License-Identifier: GPL-2.0-only
//! The places of a curvature comb on the exact spline of its curve (#4405).

use crate::{
    surfacing::{NurbsCurve3D, align_rebuild::detach_curve_at},
    vec3::{dist, dot, norm},
};

type Vec3 = [f64; 3];

/// A place of the comb on the curve.
#[derive(Clone, Copy, Debug)]
pub(super) struct Station {
    pub(super) at: Vec3,
    /// The curvature vector (1/cm). It points to the center of the curvature.
    pub(super) curvature: Vec3,
    /// How fast the curve leaves its plane (1/cm).
    pub(super) torsion: f64,
}

/// The places of one piece of the curve. The curvature does not jump in a piece.
pub(super) type CombPiece = Vec<Station>;

/// The number of places of one span in the search for the inflections.
const SEARCH_STEPS: usize = 32;
/// Each step halves the interval, thus the last one is as small as the numbers permit.
const HALVINGS: usize = 60;
/// The curvature at an inflection is this small part of the curvature beside it, or it is a fast turn
/// of a space curve and not an inflection.
const NO_CURVATURE: f64 = 1.0e-6; // tol:relative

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
    let station = |t: f64| Station {
        at: piece.eval(t),
        curvature: piece.curvature_vector(t),
        torsion: piece.torsion(t),
    };
    (from < to).then(|| places.map(station).collect())
}

/// The places in the part `range` (0 to 1) of `curve` where it starts to bend to its other side.
///
/// # Example
/// `let places = inflections(&curve, [0.0, 1.0])?;`
pub(super) fn inflections(curve: &NurbsCurve3D, range: [f64; 2]) -> Result<Vec<Vec3>, String> {
    let (first, last) = curve.domain();
    let [start, end] = range.map(|part| first + (last - first) * part);
    let mut places = Vec::new();
    for piece in smooth_pieces(curve)? {
        let steps = SEARCH_STEPS * piece.control_points.len();
        let (from, to) = piece.domain();
        let at = |step: usize| from + (to - from) * step as f64 / steps as f64;
        let found =
            (0..steps).filter_map(|step| inflection_between(&piece, [at(step), at(step + 1)]));
        let shown = found.filter(|t| (start..=end).contains(t));
        places.extend(shown.map(|t| piece.eval(t)));
    }
    Ok(places)
}

/// The parameter between the two ends where the curvature has no size and changes its side.
fn inflection_between(piece: &NurbsCurve3D, [mut a, mut b]: [f64; 2]) -> Option<f64> {
    let (before, after) = (piece.curvature_vector(a), piece.curvature_vector(b));
    let beside = norm(before).max(norm(after));
    // An inflection at the end of an interval belongs to the interval before it.
    let has_side = norm(before) > NO_CURVATURE * beside;
    if !has_side || dot(before, after) > 0.0 {
        return None;
    }
    for _ in 0..HALVINGS {
        let middle = a.midpoint(b);
        match dot(before, piece.curvature_vector(middle)) > 0.0 {
            true => a = middle,
            false => b = middle,
        }
    }
    let is_flat = norm(piece.curvature_vector(b)) <= NO_CURVATURE * beside;
    let turns = b < piece.domain().1;
    (is_flat && turns).then_some(b)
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
