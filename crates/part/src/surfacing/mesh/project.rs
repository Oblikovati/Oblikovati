// SPDX-License-Identifier: GPL-2.0-only
//! A curve that goes to a mesh along parallel rays, or along rays from the eye (#4405).
//!
//! Two points of the curve and their rays make a fan. The fan crosses each triangle in one line, thus
//! the result is exactly on the mesh, and each layer of the mesh that the rays meet has its curve.
use super::{
    TriangleMesh, canonical_edge,
    intersection::joined_lines,
    nearest::distance_to_side,
    section::{crossed_sides, crossing},
};
use crate::{surfacing::NurbsCurve3D, vec3};

type Vec3 = [f64; 3];

/// The largest distance in cm between a source curve and the chords that take its place.
const SOURCE_CHORD_CM: f64 = 1.0e-4; // tol:mesh-source-chord — lateral error of a projected curve
/// Each step divides a part of the curve in two. A part of a curve that needs more has a corner.
const MOST_DIVISIONS: usize = 12;

/// The rays that bring a curve to a mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Rays {
    /// Both ways along this vector.
    Along(Vec3),
    /// Away from this point.
    From(Vec3),
}

/// The curves on `mesh` that the rays through the points of `path` make. A part of the path that
/// does not meet the mesh has no curve. Where the front of the mesh looks against the rays, a curve
/// has the direction of the path, and on the back it has the opposite one.
///
/// Example: `let curves = projected_along(&mesh, &path, Rays::Along([0.0, 0.0, 1.0]));`
pub(crate) fn projected_along(mesh: &TriangleMesh, path: &[Vec3], rays: Rays) -> Vec<Vec<Vec3>> {
    let fans = path.windows(2);
    let fans = fans.filter_map(|ends| Fan::new([ends[0], ends[1]], rays));
    let lines = fans.flat_map(|fan| fan.lines(mesh));
    joined_lines(&lines.flatten().collect::<Vec<Vec3>>())
}

/// The points of a curve whose chords are near the curve. A curve of degree 1 gives its own points.
///
/// Example: `let path = curve_path(&curve);`
pub(crate) fn curve_path(curve: &NurbsCurve3D) -> Vec<Vec3> {
    if curve.degree == 1 {
        return curve.control_points.clone();
    }
    let (first, last) = curve.domain();
    let inside = curve
        .knots
        .iter()
        .filter(|knot| **knot > first && **knot < last);
    let mut stops: Vec<f64> = [first].into_iter().chain(inside.copied()).collect();
    stops.push(last);
    stops.dedup();
    let mut path = vec![curve.eval(first)];
    for part in stops.windows(2) {
        add_chords(curve, [part[0], part[1]], MOST_DIVISIONS, &mut path);
    }
    path
}

/// The middle and the quarters tell the distance from the chord, thus an S form is not seen as a line.
fn add_chords(curve: &NurbsCurve3D, [from, to]: [f64; 2], left: usize, path: &mut Vec<Vec3>) {
    let [start, end] = [from, to].map(|at| curve.eval(at));
    let gap = |part: f64| {
        let on_curve = curve.eval(from + (to - from) * part);
        distance_to_side([start, end], on_curve)
    };
    let gap = [0.25, 0.5, 0.75].map(gap).into_iter().fold(0.0, f64::max);
    if left == 0 || gap <= SOURCE_CHORD_CM {
        path.push(end);
        return;
    }
    let middle = f64::midpoint(from, to);
    add_chords(curve, [from, middle], left - 1, path);
    add_chords(curve, [middle, to], left - 1, path);
}

/// The plane part with the rays between two points of a curve.
struct Fan {
    origin: Vec3,
    normal: Vec3,
    /// The share of each of the two points at a place of the plane: a dot product with the offset
    /// from the origin, and a constant. Between the two rays no share is negative.
    shares: [(Vec3, f64); 2],
}

impl Fan {
    /// `None` when the line between the points is a ray itself.
    fn new([start, end]: [Vec3; 2], rays: Rays) -> Option<Self> {
        let (origin, one, other) = match rays {
            Rays::Along(way) => (start, vec3::sub(end, start), way),
            Rays::From(eye) => (eye, vec3::sub(start, eye), vec3::sub(end, eye)),
        };
        let normal = vec3::cross(one, other);
        let size = Some(vec3::dot(normal, normal)).filter(|size| *size > f64::MIN_POSITIVE)?;
        let turned = |(a, b)| vec3::scale(vec3::cross(a, b), 1.0 / size);
        let [first, last] = [(other, normal), (normal, one)].map(turned);
        let shares = match rays {
            Rays::Along(_) => [(vec3::scale(first, -1.0), 1.0), (first, 0.0)],
            Rays::From(_) => [(first, 0.0), (last, 0.0)],
        };
        let normal = vec3::scale(normal, size.sqrt().recip());
        Some(Self {
            origin,
            normal,
            shares,
        })
    }

    /// The line in which the fan crosses each triangle.
    fn lines(&self, mesh: &TriangleMesh) -> Vec<[Vec3; 2]> {
        let height = |at: &Vec3| vec3::dot(vec3::sub(*at, self.origin), self.normal);
        let heights: Vec<f64> = mesh.vertices.iter().map(height).collect();
        let crossed = mesh.triangles.iter().filter_map(|corners| {
            let mut sides = crossed_sides(*corners, &heights)?;
            if !falls(*corners, sides[0], &heights) {
                sides.reverse();
            }
            self.clipped(sides.map(|side| crossing(mesh, side, &heights)))
        });
        crossed.collect()
    }

    /// The part of a line in the plane that is between the two border rays.
    fn clipped(&self, [from, to]: [Vec3; 2]) -> Option<[Vec3; 2]> {
        let (mut low, mut high) = (0.0_f64, 1.0_f64);
        for (way, constant) in &self.shares {
            let share = |at: Vec3| vec3::dot(vec3::sub(at, self.origin), *way) + constant;
            let [one, other] = [share(from), share(to)];
            match (one < 0.0, other < 0.0) {
                (true, true) => return None,
                (true, false) => low = low.max(one / (one - other)),
                (false, true) => high = high.min(one / (one - other)),
                _ => {}
            }
        }
        let place = |part: f64| vec3::add(from, vec3::scale(vec3::sub(to, from), part));
        (low < high).then(|| [place(low), place(high)])
    }
}

/// Whether the plane is crossed downward at `side` on the way around the triangle.
fn falls([a, b, c]: [usize; 3], side: (usize, usize), heights: &[f64]) -> bool {
    let down = [(a, b), (b, c), (c, a)].into_iter();
    let mut down = down.filter(|(from, to)| heights[*from] >= 0.0 && heights[*to] < 0.0);
    down.any(|(from, to)| canonical_edge(from, to) == side)
}

#[cfg(test)]
#[path = "project_tests.rs"]
mod tests;
