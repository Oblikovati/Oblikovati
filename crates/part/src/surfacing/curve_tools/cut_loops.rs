// SPDX-License-Identifier: GPL-2.0-only
//! Offset a flat curve and remove the loops that a tight bend makes (#4405).
//!
//! The offset is exact at each parameter of its source, thus the two parameters of a loop are
//! exact too. A fit of the full offset would first go around the cusps of the loop.
use super::{
    math::{GEOM_EPS, orthonormal_basis, solve_2x2},
    sample_fit::fit_through,
};
use crate::{
    surfacing::{curves::NurbsCurve3D, curves_math::join_nurbs_curves_exact},
    vec3,
};

const SPANS: usize = 256;
const MAX_STEPS: usize = 30;
/// The two ends of a loop are at the same place when they are this near, in cm.
const CLOSED_TOL: f64 = 1e-7; // tol:weld

pub(super) type Flat = [f64; 2];

/// The offset of `curve` to the left in the plane with this unit `normal`, without its loops.
///
/// # Example
/// ```ignore
/// let clean = offset_without_loops(&curve, [0.0, 0.0, 1.0], 0.5)?;
/// ```
pub fn offset_without_loops(
    curve: &NurbsCurve3D,
    normal: [f64; 3],
    distance: f64,
) -> Result<NurbsCurve3D, String> {
    let offset = FlatOffset::new(curve, normal, distance)?;
    let kept = offset.kept_ranges()?;
    let part = |&[from, to]: &[f64; 2]| fit_through(|r| offset.at(from + r * (to - from)));
    let mut parts = kept.iter().map(part).collect::<Result<Vec<_>, _>>()?;
    for next in 1..parts.len() {
        // The fit starts and ends on its places, which are equal within the closing tolerance.
        let end = parts[next - 1].control_points.last().copied();
        parts[next].control_points[0] = end.unwrap_or(parts[next].control_points[0]);
    }
    Ok(join_nurbs_curves_exact(&parts)?.0)
}

pub(super) struct FlatOffset<'a> {
    curve: &'a NurbsCurve3D,
    normal: [f64; 3],
    axes: ([f64; 3], [f64; 3]),
    distance: f64,
}

impl<'a> FlatOffset<'a> {
    pub(super) fn new(
        curve: &'a NurbsCurve3D,
        normal: [f64; 3],
        distance: f64,
    ) -> Result<Self, String> {
        let unit = vec3::normalize(normal, GEOM_EPS);
        let normal =
            unit.ok_or_else(|| format!("plane normal {normal:?}: expected a direction"))?;
        let axes = orthonormal_basis(normal);
        Ok(Self {
            curve,
            normal,
            axes,
            distance,
        })
    }

    fn at(&self, t: f64) -> Result<[f64; 3], String> {
        let along = self.curve.unit_tangent(t);
        let side =
            along.and_then(|along| vec3::normalize(vec3::cross(self.normal, along), GEOM_EPS));
        let side = side.ok_or_else(|| {
            format!("offset at parameter {t}: the curve has no direction in the plane")
        })?;
        Ok(vec3::add(
            self.curve.eval(t),
            vec3::scale(side, self.distance),
        ))
    }

    fn flat(&self, t: f64) -> Result<Flat, String> {
        let at = self.at(t)?;
        Ok([vec3::dot(at, self.axes.0), vec3::dot(at, self.axes.1)])
    }

    /// The parameter ranges of the offset without its loops, from the start to the end.
    pub(super) fn kept_ranges(&self) -> Result<Vec<[f64; 2]>, String> {
        let (start, end) = self.curve.domain();
        let at = |i: usize| start + (end - start) * i as f64 / SPANS as f64;
        let places = (0..=SPANS)
            .map(|i| self.flat(at(i)))
            .collect::<Result<Vec<_>, _>>()?;
        let (mut kept, mut from, mut first) = (Vec::new(), start, 0);
        while let Some((i, j)) = next_loop(&places, first) {
            let [enter, leave] = self.close_loop([at(i), at(i + 1)], [at(j), at(j + 1)])?;
            kept.push([from, enter]);
            (from, first) = (leave, j + 1);
        }
        kept.push([from, end]);
        Ok(kept)
    }

    /// Newton steps to the two parameters at which the offset is at the same place.
    fn close_loop(&self, enter: [f64; 2], leave: [f64; 2]) -> Result<[f64; 2], String> {
        let mut pair = [enter, leave].map(|[low, high]| 0.5 * (low + high));
        for _ in 0..MAX_STEPS {
            let (a, b) = (self.flat(pair[0])?, self.flat(pair[1])?);
            let gap = [a[0] - b[0], a[1] - b[1]];
            if gap[0].hypot(gap[1]) <= CLOSED_TOL {
                return Ok(pair);
            }
            let (da, db) = (self.slope(enter)?, self.slope(leave)?);
            let step = solve_2x2(da[0], -db[0], da[1], -db[1], -gap[0], -gap[1]);
            let Some((step_a, step_b)) = step else { break };
            pair = [
                (pair[0] + step_a).clamp(enter[0], enter[1]),
                (pair[1] + step_b).clamp(leave[0], leave[1]),
            ];
        }
        Err(format!(
            "offset loop between the parameters {enter:?} and {leave:?}: expected one crossing"
        ))
    }

    /// The mean slope over one span; the span is short, thus the steps still converge.
    fn slope(&self, [low, high]: [f64; 2]) -> Result<Flat, String> {
        let (a, b) = (self.flat(low)?, self.flat(high)?);
        Ok([0, 1].map(|axis| (b[axis] - a[axis]) / (high - low)))
    }
}

/// The first span from `first` that a later span crosses, with the last such span.
pub(super) fn next_loop(places: &[Flat], first: usize) -> Option<(usize, usize)> {
    let last = places.len() - 1;
    let spans = |i: usize| (i + 2..last).rev().map(move |j| (i, j));
    (first..last)
        .flat_map(spans)
        .find(|&(i, j)| cross_each_other([places[i], places[i + 1]], [places[j], places[j + 1]]))
}

fn cross_each_other(a: [Flat; 2], b: [Flat; 2]) -> bool {
    let side = |[p, q]: [Flat; 2], at: Flat| {
        (q[0] - p[0]) * (at[1] - p[1]) - (q[1] - p[1]) * (at[0] - p[0]) > 0.0
    };
    side(a, b[0]) != side(a, b[1]) && side(b, a[0]) != side(b, a[1])
}
