// SPDX-License-Identifier: GPL-2.0-only
//! The parts of a curve inside a region. A piece of an arc is again an arc.

use super::{PlanarArc, PlanarCurve, distance};
use std::f64::consts::TAU;

/// The samples that separate the crossings of an ellipse and a circle: there are four at most.
const ELLIPSE_SAMPLES: u32 = 256;
const BISECTIONS: u32 = 60;

/// One border of a region. A region is the common part of all its borders.
///
/// ```
/// use oblikovati_foundation::PlanarBorder;
/// let left_of_two = PlanarBorder::HalfPlane { normal: [1.0, 0.0], offset: 2.0 };
/// assert!(left_of_two.excess([1.0, 7.0]) < 0.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlanarBorder {
    /// The points with `normal . point <= offset`; `normal` is a unit vector.
    HalfPlane { normal: [f64; 2], offset: f64 },
    /// The points of a full disc.
    Disc { center: [f64; 2], radius: f64 },
}

impl PlanarBorder {
    /// The distance of `point` to the border; it is negative for a point in the region.
    ///
    /// ```
    /// use oblikovati_foundation::PlanarBorder;
    /// let disc = PlanarBorder::Disc { center: [0.0; 2], radius: 2.0 };
    /// assert_eq!(disc.excess([5.0, 0.0]), 3.0);
    /// ```
    pub fn excess(self, point: [f64; 2]) -> f64 {
        match self {
            Self::HalfPlane { normal, offset } => dot(normal, point) - offset,
            Self::Disc { center, radius } => distance(point, center) - radius,
        }
    }
}

pub(super) fn clip(
    curve: &PlanarCurve,
    region: &[PlanarBorder],
    tolerance: f64,
) -> Vec<PlanarCurve> {
    if let PlanarCurve::Path(points) = curve {
        return clip_path(points, region, tolerance);
    }
    kept_ranges(curve, region, tolerance)
        .into_iter()
        .map(|range| piece(curve, range))
        .collect()
}

/// The parameter ranges in 0..=1 that are inside all borders.
fn kept_ranges(curve: &PlanarCurve, region: &[PlanarBorder], tolerance: f64) -> Vec<[f64; 2]> {
    let stops = sorted_stops(curve, region);
    let mut kept: Vec<[f64; 2]> = Vec::new();
    for pair in stops.windows(2) {
        let middle = point_at(curve, 0.5 * (pair[0] + pair[1]));
        let inside = region.iter().all(|b| b.excess(middle) <= tolerance);
        if pair[1] > pair[0] && inside {
            push_range(&mut kept, [pair[0], pair[1]]);
        }
    }
    // A crossing at an end of the curve leaves a piece without a length.
    let reach = reach_of(curve);
    kept.retain(|[from, to]| (to - from) * reach > tolerance);
    kept
}

fn sorted_stops(curve: &PlanarCurve, region: &[PlanarBorder]) -> Vec<f64> {
    let mut stops: Vec<f64> = region
        .iter()
        .flat_map(|border| crossings(curve, *border))
        .filter(|t| *t > 0.0 && *t < 1.0)
        .chain([0.0, 1.0])
        .collect();
    stops.sort_by(f64::total_cmp);
    stops
}

fn push_range(kept: &mut Vec<[f64; 2]>, range: [f64; 2]) {
    if let Some(last) = kept.last_mut()
        && last[1] >= range[0]
    {
        last[1] = range[1];
    } else {
        kept.push(range);
    }
}

/// An upper bound of the length of the curve.
fn reach_of(curve: &PlanarCurve) -> f64 {
    match curve {
        PlanarCurve::Segment { start, end } => distance(*start, *end),
        PlanarCurve::Arc(arc) => arc.radii[0] * arc.sweep.abs(),
        PlanarCurve::Path(points) => points.windows(2).map(|p| distance(p[0], p[1])).sum(),
    }
}

fn point_at(curve: &PlanarCurve, t: f64) -> [f64; 2] {
    match curve {
        PlanarCurve::Segment { start, end } => between(*start, *end, t),
        PlanarCurve::Arc(arc) => arc.point_at(arc.start + t * arc.sweep),
        PlanarCurve::Path(points) => points[0],
    }
}

fn piece(curve: &PlanarCurve, [from, to]: [f64; 2]) -> PlanarCurve {
    if from <= 0.0 && to >= 1.0 {
        return curve.clone();
    }
    match curve {
        PlanarCurve::Arc(arc) => PlanarCurve::Arc(PlanarArc {
            start: arc.start + from * arc.sweep,
            sweep: (to - from) * arc.sweep,
            ..*arc
        }),
        other => PlanarCurve::Segment {
            start: point_at(other, from),
            end: point_at(other, to),
        },
    }
}

fn crossings(curve: &PlanarCurve, border: PlanarBorder) -> Vec<f64> {
    match (curve, border) {
        (PlanarCurve::Segment { start, end }, PlanarBorder::HalfPlane { .. }) => {
            let (a, b) = (border.excess(*start), border.excess(*end));
            vec![a / (a - b)]
        }
        (PlanarCurve::Segment { start, end }, PlanarBorder::Disc { center, radius }) => {
            segment_and_circle(*start, *end, center, radius).to_vec()
        }
        (PlanarCurve::Arc(arc), PlanarBorder::HalfPlane { normal, offset }) => {
            arc_and_line(*arc, normal, offset)
        }
        (PlanarCurve::Arc(arc), PlanarBorder::Disc { center, radius }) => {
            arc_and_circle(*arc, center, radius)
        }
        (PlanarCurve::Path(_), _) => Vec::new(),
    }
}

/// Parameters without a meaning (no crossing) are NaN, and the range filter drops them.
fn segment_and_circle(a: [f64; 2], b: [f64; 2], center: [f64; 2], radius: f64) -> [f64; 2] {
    let along = [b[0] - a[0], b[1] - a[1]];
    let from = [a[0] - center[0], a[1] - center[1]];
    let square = dot(along, along);
    let half = dot(from, along);
    let root = (half * half - square * (dot(from, from) - radius * radius)).sqrt();
    [(-half - root) / square, (-half + root) / square]
}

/// `offset = normal . point(angle)` is `reach * cos(angle - phase)` from the centre.
fn arc_and_line(arc: PlanarArc, normal: [f64; 2], offset: f64) -> Vec<f64> {
    let along = arc.radii[0] * dot(normal, arc.axis);
    let across = arc.radii[1] * dot(normal, [-arc.axis[1], arc.axis[0]]);
    let phase = across.atan2(along);
    let half = ((offset - dot(normal, arc.center)) / along.hypot(across)).acos();
    [phase - half, phase + half]
        .into_iter()
        .flat_map(|angle| parameters_of(arc, angle))
        .collect()
}

fn arc_and_circle(arc: PlanarArc, center: [f64; 2], radius: f64) -> Vec<f64> {
    if !arc.is_circular() {
        return sampled_crossings(arc, PlanarBorder::Disc { center, radius });
    }
    // The common points of two circles lie on one line, at right angles to the line of centres.
    let apart = distance(arc.center, center);
    let normal = [0, 1].map(|k| (center[k] - arc.center[k]) / apart);
    let own = arc.radii[0];
    let reach = (apart * apart + own * own - radius * radius) / (2.0 * apart);
    arc_and_line(arc, normal, dot(normal, arc.center) + reach)
}

fn sampled_crossings(arc: PlanarArc, border: PlanarBorder) -> Vec<f64> {
    let excess = |t: f64| border.excess(arc.point_at(arc.start + t * arc.sweep));
    let at = |step: u32| f64::from(step) / f64::from(ELLIPSE_SAMPLES);
    (0..ELLIPSE_SAMPLES)
        .map(|step| [at(step), at(step + 1)])
        .filter(|[a, b]| (excess(*a) > 0.0) != (excess(*b) > 0.0))
        .map(|range| bisect(range, &excess))
        .collect()
}

fn bisect([mut low, mut high]: [f64; 2], excess: &dyn Fn(f64) -> f64) -> f64 {
    let outside_first = excess(low) > 0.0;
    for _ in 0..BISECTIONS {
        let middle = 0.5 * (low + high);
        if (excess(middle) > 0.0) == outside_first {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

/// The parameters in 0..=1 of an angle, which can be in the sweep of the arc in one turn only.
fn parameters_of(arc: PlanarArc, angle: f64) -> Option<f64> {
    let turned = (arc.sweep.signum() * (angle - arc.start)).rem_euclid(TAU);
    let t = turned / arc.sweep.abs();
    (t <= 1.0).then_some(t)
}

/// Clip each chord, then unite the chords that still touch.
fn clip_path(points: &[[f64; 2]], region: &[PlanarBorder], tolerance: f64) -> Vec<PlanarCurve> {
    let mut runs: Vec<Vec<[f64; 2]>> = Vec::new();
    for pair in points.windows(2) {
        let chord = PlanarCurve::Segment {
            start: pair[0],
            end: pair[1],
        };
        for [from, to] in kept_ranges(&chord, region, tolerance) {
            let (start, end) = (point_at(&chord, from), point_at(&chord, to));
            match runs.last_mut() {
                Some(run) if from <= 0.0 && run.last() == Some(&pair[0]) => run.push(end),
                _ => runs.push(vec![start, end]),
            }
        }
    }
    runs.into_iter().map(PlanarCurve::Path).collect()
}

fn between(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    // Exact at the two ends, thus the chords of a path stay connected.
    if t >= 1.0 {
        return b;
    }
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
