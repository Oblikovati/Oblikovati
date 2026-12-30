// SPDX-License-Identifier: GPL-2.0-only
//! Move the vertices of a cage until one of its edges lies on a target curve (#4405).
//!
//! The border of each patch is a linear function of the cage vertices, thus the moves are the
//! solution of a least-squares problem. A sample between the ends can slide along the target:
//! only its distance to the curve counts. The ends of the edge go to the ends of the target.
use super::{SubdCage, edge_samples::EdgeSample, edge_samples::edge_samples};
use crate::{
    surfacing::{
        NurbsCurve3D, align_rebuild::curve_math::closest_point,
        curves_math::solve_linear_system_3d, primary_surfaces::NurbsSurfacePatch,
    },
    tolerances::SINGULARITY_TOL,
    vec3,
};

type Point = [f64; 3];
type Matrix = [[f64; 3]; 3];

/// Each pass follows the target with a better tangent; the passes end when the gap stays.
const PASSES: usize = 24;
/// The share of the squared moves in the sum. It selects the smallest moves and keeps the system
/// regular, and it is too small to change the gap. tol:conditioning
const DAMPING: f64 = 1.0e-9;

/// The curve that the edge must reach, and the faces with which it must be smooth.
pub(super) struct EdgeTarget {
    pub(super) curve: NurbsCurve3D,
    /// Empty for a match of the position only.
    pub(super) faces: Vec<NurbsSurfacePatch>,
}

/// The moves of the vertices, and the largest distance from the edge to the target, in cm.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct EdgeMatch {
    pub(super) moves: Vec<(usize, Point)>,
    pub(super) gap: f64,
}

/// The effect of a move of one vertex on the place and on the cross direction of each sample.
struct Influence {
    vertex: usize,
    place: Vec<f64>,
    across: Vec<f64>,
}

/// A match of the position moves only the two vertices of the edge. A smooth match also moves the
/// vertices of the faces around them.
///
/// Example: `let found = match_edge(&cage, 1, [0, 1], &target)?;`
pub(super) fn match_edge(
    cage: &SubdCage,
    levels: usize,
    edge: [usize; 2],
    target: &EdgeTarget,
) -> Result<EdgeMatch, String> {
    let start = edge_samples(cage, levels, edge)?;
    let vertices = match target.faces.is_empty() {
        true => edge.to_vec(),
        false => vertices_around(cage, edge),
    };
    let influences = vertices.iter().map(|vertex| {
        let place = (cage, levels, edge);
        influence(place, *vertex, &start)
    });
    let influences: Vec<Influence> = influences.collect::<Result<_, _>>()?;
    let face = best_face(&target.faces, &start);
    solve(&start, &influences, (&target.curve, face))
}

fn vertices_around(cage: &SubdCage, edge: [usize; 2]) -> Vec<usize> {
    let touches = |face: &&Vec<usize>| face.iter().any(|vertex| edge.contains(vertex));
    let found = cage.faces.iter().filter(touches).flatten().copied();
    let found: std::collections::BTreeSet<usize> = found.collect();
    found.into_iter().collect()
}

fn influence(
    (cage, levels, edge): (&SubdCage, usize, [usize; 2]),
    vertex: usize,
    start: &[EdgeSample],
) -> Result<Influence, String> {
    // A move in a direction without a relation to the axes does not make a face of a box flat.
    let step = [0.37, 0.61, 0.23];
    let mut moved = cage.clone();
    moved.vertices[vertex] = vec3::add(moved.vertices[vertex], step);
    let moved = edge_samples(&moved, levels, edge)?;
    let share = |after: Point, before: Point| {
        vec3::dot(vec3::sub(after, before), step) / vec3::norm_sq(step)
    };
    let pairs = || moved.iter().zip(start);
    Ok(Influence {
        vertex,
        place: pairs().map(|(a, b)| share(a.place, b.place)).collect(),
        across: pairs().map(|(a, b)| share(a.across, b.across)).collect(),
    })
}

/// An edge of a solid has two faces; the form continues the one that is nearest to its direction.
fn best_face<'a>(
    faces: &'a [NurbsSurfacePatch],
    start: &[EdgeSample],
) -> Option<&'a NurbsSurfacePatch> {
    let turn = |face: &&NurbsSurfacePatch| -> f64 {
        let turns = start.iter().filter_map(|sample| {
            let normal = normal_at(face, sample.place)?;
            Some(vec3::dot(normal, vec3::normalize(sample.across, SINGULARITY_TOL)?).abs())
        });
        turns.sum()
    };
    faces.iter().min_by(|a, b| turn(a).total_cmp(&turn(b)))
}

fn normal_at(face: &NurbsSurfacePatch, place: Point) -> Option<Point> {
    let ([u, v], _, _) = face.closest_point_uv(place);
    face.normal(u, v)
}

fn solve(
    start: &[EdgeSample],
    influences: &[Influence],
    (curve, face): (&NurbsCurve3D, Option<&NurbsSurfacePatch>),
) -> Result<EdgeMatch, String> {
    let mut feet = first_feet(curve, start);
    let mut best: Option<EdgeMatch> = None;
    for _ in 0..PASSES {
        let shifts = solve_pass(start, influences, (curve, face), &feet)?;
        let places = moved_places(start, influences, &shifts);
        let gap = follow(curve, &places, &mut feet);
        if best.as_ref().is_some_and(|best| best.gap <= gap) {
            break;
        }
        let moves = influences.iter().map(|it| it.vertex).zip(shifts).collect();
        best = Some(EdgeMatch { moves, gap });
    }
    best.ok_or_else(|| "the target gives no place for the edge".into())
}

/// The parameters of the target for the samples. The edge takes the direction with near ends.
fn first_feet(curve: &NurbsCurve3D, start: &[EdgeSample]) -> Vec<f64> {
    let (low, high) = curve.domain();
    let last = start.len() - 1;
    let far = |[first, second]: [f64; 2]| {
        vec3::dist(curve.eval(first), start[0].place)
            + vec3::dist(curve.eval(second), start[last].place)
    };
    let [from, to] = match far([low, high]) <= far([high, low]) {
        true => [low, high],
        false => [high, low],
    };
    let share = |at: usize| from + (to - from) * at as f64 / last as f64;
    (0..=last).map(share).collect()
}

fn moved_places(start: &[EdgeSample], influences: &[Influence], shifts: &[Point]) -> Vec<Point> {
    let place = |(at, sample): (usize, &EdgeSample)| {
        let steps = influences.iter().zip(shifts);
        let steps = steps.map(|(it, shift)| vec3::scale(*shift, it.place[at]));
        steps.fold(sample.place, vec3::add)
    };
    start.iter().enumerate().map(place).collect()
}

/// Put each foot at the nearest point of the target, and give the largest distance.
fn follow(curve: &NurbsCurve3D, places: &[Point], feet: &mut [f64]) -> f64 {
    let last = places.len() - 1;
    let mut gap: f64 = 0.0;
    for (at, place) in places.iter().enumerate() {
        let off = if at == 0 || at == last {
            vec3::dist(curve.eval(feet[at]), *place)
        } else {
            let (foot, off) = closest_point(curve, *place, feet[at]);
            feet[at] = foot;
            off
        };
        gap = gap.max(off);
    }
    gap
}

/// One linear least-squares step from the start with the present feet.
fn solve_pass(
    start: &[EdgeSample],
    influences: &[Influence],
    (curve, face): (&NurbsCurve3D, Option<&NurbsSurfacePatch>),
    feet: &[f64],
) -> Result<Vec<Point>, String> {
    let mut system = System::new(influences.len());
    for (at, sample) in start.iter().enumerate() {
        let is_end = at == 0 || at + 1 == start.len();
        let foot = curve.derivatives(feet[at], 1);
        let off = vec3::sub(foot[0], sample.place);
        let weights = influences.iter().map(|it| it.place[at]).collect();
        system.add(weights, across_tangent(foot[1], is_end), off);
        if let Some(normal) = face.and_then(|face| normal_at(face, foot[0])) {
            let weights = influences.iter().map(|it| it.across[at]).collect();
            system.add(weights, along(normal), vec3::scale(sample.across, -1.0));
        }
    }
    system.solve()
}

/// The part of an error that counts: all of it at an end, else only the part beside the tangent.
fn across_tangent(tangent: Point, is_end: bool) -> Matrix {
    let one: Matrix = std::array::from_fn(|r| std::array::from_fn(|c| f64::from(r == c)));
    match vec3::normalize(tangent, SINGULARITY_TOL) {
        Some(tangent) if !is_end => {
            let slide = along(tangent);
            std::array::from_fn(|r| std::array::from_fn(|c| one[r][c] - slide[r][c]))
        }
        _ => one,
    }
}

fn along(direction: Point) -> Matrix {
    std::array::from_fn(|r| std::array::from_fn(|c| direction[r] * direction[c]))
}

/// The normal equations for the shift of each vertex.
struct System {
    rows: Vec<Vec<f64>>,
    right: Vec<Point>,
}

impl System {
    fn new(vertices: usize) -> Self {
        let size = 3 * vertices;
        let row = |at: usize| {
            (0..size)
                .map(|c| if c == at { DAMPING } else { 0.0 })
                .collect()
        };
        Self {
            rows: (0..size).map(row).collect(),
            right: vec![[0.0; 3]; size],
        }
    }

    /// Add the square of `part * (sum of weight * shift - wanted)`.
    fn add(&mut self, weights: Vec<f64>, part: Matrix, wanted: Point) {
        let wanted = part.map(|row| vec3::dot(row, wanted));
        for (row, weight) in weights.iter().enumerate() {
            for axis in 0..3 {
                self.right[3 * row + axis][0] += weight * wanted[axis];
                for (column, other) in weights.iter().enumerate() {
                    for (c, share) in part[axis].iter().enumerate() {
                        self.rows[3 * row + axis][3 * column + c] += weight * other * share;
                    }
                }
            }
        }
    }

    fn solve(self) -> Result<Vec<Point>, String> {
        let found = solve_linear_system_3d(self.rows, self.right)?;
        let shift = |axes: &[Point]| [axes[0][0], axes[1][0], axes[2][0]];
        Ok(found.chunks(3).map(shift).collect())
    }
}

#[cfg(test)]
#[path = "edge_match_tests.rs"]
mod tests;
