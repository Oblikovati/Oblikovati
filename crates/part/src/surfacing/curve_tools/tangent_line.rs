// SPDX-License-Identifier: GPL-2.0-only
//! The straight lines that touch two curves of one plane (#4405).
use super::math::{GEOM_EPS, PLANE_TOL, plane_through, solve_2x2};
use crate::{
    surfacing::curves::NurbsCurve3D,
    tolerances::CONFUSION_TOL,
    vec3::{cross, dist, dot, norm, scale, sub},
};

type Vec3 = [f64; 3];

/// Spans of each curve in the search for the lines.
const SPANS: usize = 96;
const MAX_STEPS: usize = 24;
/// The largest sine of the angle between the line and a curve that it touches.
const TOUCH_SINE: f64 = 1e-9; // tol:angular

/// The tangent line number `solution` from `from` to `to`; the shortest one is number 1.
///
/// # Example
/// ```ignore
/// let line = tangent_line(&circle, &other, 1)?;
/// ```
pub fn tangent_line(
    from: &NurbsCurve3D,
    to: &NurbsCurve3D,
    solution: usize,
) -> Result<NurbsCurve3D, String> {
    let lines = tangent_lines(from, to)?;
    let count = lines.len();
    if count == 0 {
        return Err("no tangent exists between the two curves".into());
    }
    let chosen = solution.checked_sub(1).and_then(|index| lines.get(index));
    let ends = chosen.ok_or_else(|| {
        format!("tangent line {solution}: expected 1 to {count}, the number of tangent lines")
    })?;
    NurbsCurve3D::from_explicit(1, ends.to_vec(), None, vec![0.0, 0.0, 1.0, 1.0])
}

/// The two ends of each line, from the shortest to the longest.
fn tangent_lines(from: &NurbsCurve3D, to: &NurbsCurve3D) -> Result<Vec<[Vec3; 2]>, String> {
    let (places, others) = (evenly(from), evenly(to));
    let pair = Pair {
        from,
        to,
        normal: shared_normal(&places, &others)?,
    };
    let mut found: Vec<[Vec3; 2]> = Vec::new();
    for seed in pair.seeds(&places, &others) {
        let line = pair.refine(seed);
        let is_new = |line: &[Vec3; 2]| found.iter().all(|other| !is_same(other, line));
        found.extend(line.filter(is_new));
    }
    found.sort_by(|a, b| dist(a[0], a[1]).total_cmp(&dist(b[0], b[1])));
    Ok(found)
}

/// The start of a closed curve is also its end, thus two searches can find one line.
fn is_same(a: &[Vec3; 2], b: &[Vec3; 2]) -> bool {
    dist(a[0], b[0]) <= PLANE_TOL && dist(a[1], b[1]) <= PLANE_TOL
}

struct Place {
    at: f64,
    point: Vec3,
    tangent: Vec3,
}

fn evenly(curve: &NurbsCurve3D) -> Vec<Place> {
    let (start, end) = curve.domain();
    let place = |i: usize| {
        let at = start + (end - start) * i as f64 / SPANS as f64;
        let (point, tangent) = (curve.eval(at), curve.d1(at));
        Place { at, point, tangent }
    };
    (0..=SPANS).map(place).collect()
}

fn shared_normal(a: &[Place], b: &[Place]) -> Result<Vec3, String> {
    let points: Vec<Vec3> = a.iter().chain(b).map(|place| place.point).collect();
    let (origin, normal) = plane_through(&points)?;
    let off = points.iter().map(|at| dot(sub(*at, origin), normal).abs());
    let off = off.fold(0.0, f64::max);
    match off <= PLANE_TOL {
        true => Ok(normal),
        false => Err(format!(
            "the curves are {off:e} cm out of their common plane: expected two curves in one plane"
        )),
    }
}

struct Pair<'a> {
    from: &'a NurbsCurve3D,
    to: &'a NurbsCurve3D,
    normal: Vec3,
}

impl Pair<'_> {
    /// How much the line turns away from each curve. Both values are zero for a tangent line.
    fn turns(&self, a: &Place, b: &Place) -> [f64; 2] {
        let line = sub(b.point, a.point);
        [a.tangent, b.tangent].map(|tangent| dot(cross(tangent, line), self.normal))
    }

    /// The middle of each cell in which both values change their sign.
    fn seeds(&self, places: &[Place], others: &[Place]) -> Vec<(f64, f64)> {
        let row = |a: &Place| others.iter().map(|b| self.turns(a, b)).collect();
        let rows: Vec<Vec<[f64; 2]>> = places.iter().map(row).collect();
        let cells = (0..SPANS).flat_map(|i| (0..SPANS).map(move |j| (i, j)));
        let seeds = cells.filter(|(i, j)| has_line(&rows, *i, *j));
        let middle = |places: &[Place], i: usize| 0.5 * (places[i].at + places[i + 1].at);
        seeds
            .map(|(i, j)| (middle(places, i), middle(others, j)))
            .collect()
    }

    /// Newton steps to the line that touches both curves; `None` when there is no such line.
    fn refine(&self, (mut u, mut v): (f64, f64)) -> Option<[Vec3; 2]> {
        for _ in 0..MAX_STEPS {
            let Some((step_u, step_v)) = self.step(u, v) else {
                break;
            };
            u = clamped(self.from, u + step_u);
            v = clamped(self.to, v + step_v);
        }
        let line = [self.from.eval(u), self.to.eval(v)];
        let along = sub(line[1], line[0]);
        // Two curves that cross have a line without a length there.
        let is_line = norm(along) > CONFUSION_TOL;
        let touches =
            |tangent: Vec3| norm(cross(tangent, along)) <= TOUCH_SINE * norm(tangent) * norm(along);
        (is_line && touches(self.from.d1(u)) && touches(self.to.d1(v))).then_some(line)
    }

    fn step(&self, u: f64, v: f64) -> Option<(f64, f64)> {
        let (a, b) = (self.from.derivatives(u, 2), self.to.derivatives(v, 2));
        let line = sub(b[0], a[0]);
        let area = |x: Vec3, y: Vec3| dot(cross(x, y), self.normal);
        let (turn_a, turn_b) = (area(a[1], line), area(b[1], line));
        if turn_a.abs().max(turn_b.abs()) <= GEOM_EPS {
            return None;
        }
        let cross_term = area(a[1], b[1]);
        solve_2x2(
            area(a[2], line),
            cross_term,
            area(b[1], scale(a[1], -1.0)),
            area(b[2], line),
            -turn_a,
            -turn_b,
        )
    }
}

/// Both values change their sign between the four corners of a cell.
fn has_line(rows: &[Vec<[f64; 2]>], i: usize, j: usize) -> bool {
    let corners = [(i, j), (i, j + 1), (i + 1, j), (i + 1, j + 1)];
    (0..2).all(|k| changes_sign(corners.map(|(i, j)| rows[i][j][k])))
}

fn changes_sign(values: [f64; 4]) -> bool {
    values.iter().any(|value| *value <= 0.0) && values.iter().any(|value| *value >= 0.0)
}

fn clamped(curve: &NurbsCurve3D, at: f64) -> f64 {
    let (start, end) = curve.domain();
    at.clamp(start, end)
}
