// SPDX-License-Identifier: GPL-2.0-only
//! Union of curves that lie on one carrier.

use super::{PlanarArc, PlanarCurve, distance};
use std::f64::consts::{PI, TAU};

pub(super) fn join(curves: Vec<PlanarCurve>, tolerance: f64) -> Vec<PlanarCurve> {
    let mut joined: Vec<PlanarCurve> = Vec::with_capacity(curves.len());
    for curve in curves {
        absorb(&mut joined, curve, tolerance);
    }
    joined
}

/// A union can touch a third curve, thus the united curve goes through the list again.
fn absorb(joined: &mut Vec<PlanarCurve>, mut curve: PlanarCurve, tolerance: f64) {
    while let Some((at, both)) = joined
        .iter()
        .enumerate()
        .find_map(|(at, held)| union(held, &curve, tolerance).map(|both| (at, both)))
    {
        joined.remove(at);
        curve = both;
    }
    joined.push(curve);
}

fn union(a: &PlanarCurve, b: &PlanarCurve, tolerance: f64) -> Option<PlanarCurve> {
    use PlanarCurve::{Arc, Path, Segment};
    match (a, b) {
        (Segment { start, end }, Segment { start: c, end: d }) => {
            segment_union([*start, *end], [*c, *d], tolerance)
        }
        (Arc(a), Arc(b)) => arc_union(*a, *b, tolerance).map(Arc),
        (Path(a), Path(b)) => same_path(a, b, tolerance).then(|| Path(a.clone())),
        _ => None,
    }
}

fn segment_union(a: [[f64; 2]; 2], b: [[f64; 2]; 2], tolerance: f64) -> Option<PlanarCurve> {
    // The longer segment gives the more accurate direction.
    let a_is_longer = distance(a[0], a[1]) >= distance(b[0], b[1]);
    let (long, short) = if a_is_longer { (a, b) } else { (b, a) };
    let (length, along) = direction(long, tolerance)?;
    let local = short.map(|p| from_line(long[0], along, p));
    let (low, high) = (local[0][0].min(local[1][0]), local[0][0].max(local[1][0]));
    let on_line = local.iter().all(|p| p[1].abs() <= tolerance);
    let touches = low <= length + tolerance && high >= -tolerance;
    let at = |s: f64| [0, 1].map(|k| long[0][k] + s * along[k]);
    (on_line && touches).then(|| PlanarCurve::Segment {
        start: if low < 0.0 { at(low) } else { long[0] },
        end: if high > length { at(high) } else { long[1] },
    })
}

/// The length and the direction of a segment that is longer than the tolerance.
fn direction([start, end]: [[f64; 2]; 2], tolerance: f64) -> Option<(f64, [f64; 2])> {
    let length = distance(start, end);
    let along = [0, 1].map(|k| (end[k] - start[k]) / length);
    (length > tolerance).then_some((length, along))
}

/// The distances of a point along a line and to its left.
fn from_line(origin: [f64; 2], along: [f64; 2], p: [f64; 2]) -> [f64; 2] {
    let d = [p[0] - origin[0], p[1] - origin[1]];
    [
        d[0] * along[0] + d[1] * along[1],
        d[1] * along[0] - d[0] * along[1],
    ]
}

/// The segment that covers `points` when all of them lie on the line of the two outermost.
pub(super) fn straight(points: &[[f64; 2]], tolerance: f64) -> Option<PlanarCurve> {
    let first = points.first()?;
    let far = |from: &[f64; 2]| {
        let order =
            |a: &&[f64; 2], b: &&[f64; 2]| distance(*from, **a).total_cmp(&distance(*from, **b));
        points.iter().max_by(order).copied()
    };
    let end = far(first)?;
    let start = far(&end)?;
    let (_, along) = direction([start, end], tolerance)?;
    let on_line = |p: &[f64; 2]| from_line(start, along, *p)[1].abs() <= tolerance;
    // The order of the points gives the direction of the segment.
    let forward = distance(*first, start) <= distance(*first, end);
    let (start, end) = if forward { (start, end) } else { (end, start) };
    points
        .iter()
        .all(on_line)
        .then_some(PlanarCurve::Segment { start, end })
}

fn arc_union(a: PlanarArc, b: PlanarArc, tolerance: f64) -> Option<PlanarArc> {
    let turn = common_carrier(a, b, tolerance)?;
    let slack = tolerance / a.radii[0];
    let [a0, a1] = [a.start.min(a.end()), a.start.max(a.end())];
    let b0 = b.start.min(b.end()) + turn;
    let (start, end) = merge_arc_span([a0, a1], b0, b.sweep.abs(), slack)?;
    let sweep = end - start;
    Some(PlanarArc {
        start,
        sweep: if sweep >= TAU - slack { TAU } else { sweep },
        ..a
    })
}

fn merge_arc_span([a0, a1]: [f64; 2], b0: f64, length: f64, slack: f64) -> Option<(f64, f64)> {
    // The first turn of `b` that starts at or after the start of `a`.
    let after = a0 - slack + (b0 - a0 + slack).rem_euclid(TAU);
    if after <= a1 + slack {
        Some((a0, a1.max(after + length)))
    } else if after - TAU + length >= a0 - slack {
        Some((after - TAU, a1.max(after - TAU + length)))
    } else {
        None
    }
}

/// The angle that changes a parameter of `b` into a parameter of `a` on the same conic.
fn common_carrier(a: PlanarArc, b: PlanarArc, tolerance: f64) -> Option<f64> {
    let same = distance(a.center, b.center) <= tolerance
        && (a.radii[0] - b.radii[0]).abs() <= tolerance
        && (a.radii[1] - b.radii[1]).abs() <= tolerance;
    if !same || a.is_circular() != b.is_circular() {
        return None;
    }
    if a.is_circular() {
        return Some(0.0);
    }
    let cross = a.axis[0] * b.axis[1] - a.axis[1] * b.axis[0];
    let along = a.axis[0] * b.axis[0] + a.axis[1] * b.axis[1];
    let parallel = cross.abs() * a.radii[0] <= tolerance;
    parallel.then_some(if along < 0.0 { PI } else { 0.0 })
}

fn same_path(a: &[[f64; 2]], b: &[[f64; 2]], tolerance: f64) -> bool {
    let agrees = |other: &mut dyn Iterator<Item = &[f64; 2]>| {
        a.iter()
            .zip(other)
            .all(|(p, q)| distance(*p, *q) <= tolerance)
    };
    a.len() == b.len() && (agrees(&mut b.iter()) || agrees(&mut b.iter().rev()))
}
