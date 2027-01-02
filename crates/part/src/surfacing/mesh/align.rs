// SPDX-License-Identifier: GPL-2.0-only
//! Move a mesh to the nearest places of another mesh (#4405).
use super::{
    MeshError, TriangleMesh, canonical_edge,
    nearest::{TriangleGrid, distance_to_side, foot_on_triangle, is_over},
    shells::sides,
    weld_duplicate_vertices,
};
use crate::{
    surfacing::{rigid_pose::RigidPose, symmetric_eigen::symmetric_eigen},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
    vec3,
};
use serde::{Deserialize, Serialize};

type Vec3 = [f64; 3];

/// A vertex belongs to the target in this part of the size of the mesh.
const REACH_SHARE: f64 = 0.1;
/// A smaller part of the vertices on the target does not tell a position.
const LEAST_MATCHED: f64 = 0.3;
/// The search uses at most this number of vertices.
const MOST_SAMPLES: usize = 30_000;
/// Along a flat or a round target the mesh can move without a change of its distances.
const FREE_SHARE: f64 = 1e-9; // tol:ratio — eigenvalue of a movement that changes no distance

/// The place to which a mesh goes: the other mesh, pairs `[from, to]` of points for the start, and
/// the end of the search after `steps`, or at a movement in cm of less than `tolerance`.
///
/// # Example
/// ```ignore
/// let position = MeshPosition { target, pairs: Vec::new(), steps: 50, tolerance: 1e-7 };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MeshPosition {
    pub target: TriangleMesh,
    pub pairs: Vec<[[f64; 3]; 2]>,
    pub steps: u32,
    pub tolerance: f64,
}

/// The mesh at the place where its distances from the target are the smallest. Its vertices keep
/// their distances from each other.
///
/// Example: `let moved = aligned_mesh(&scan, &position)?;`
pub(crate) fn aligned_mesh(
    mesh: &TriangleMesh,
    position: &MeshPosition,
) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    let target = weld_duplicate_vertices(&position.target, GEOMETRIC_COINCIDENCE_TOL)?;
    let target = Target::new(&target)?;
    let search = Search::new(mesh, target);
    let end = (position.steps, position.tolerance);
    let pose = search.best(end, start_of(&position.pairs)?)?;
    let mut moved = mesh.clone();
    let vertices = moved.vertices.iter_mut();
    vertices.for_each(|at| *at = pose.apply(*at));
    Ok(moved)
}

/// The position that the pairs give; without them it is the one that the mesh has.
fn start_of(pairs: &[[Vec3; 2]]) -> Result<RigidPose, MeshError> {
    match pairs {
        [] => Ok(RigidPose::NONE),
        pairs => RigidPose::of_pairs(pairs).map_err(refused),
    }
}

fn refused(cause: impl Into<String>) -> MeshError {
    MeshError::InvalidParameter(format!("mesh position: {}", cause.into()))
}

fn reach_of(mesh: &TriangleMesh) -> f64 {
    let size = mesh
        .bounding_box()
        .map_or(0.0, |(low, high)| vec3::dist(low, high));
    REACH_SHARE * size
}

/// The average, the standard deviation, and the largest of the distances in cm of the vertices that
/// have a place on `target`.
///
/// Example: `let [average, standard, largest] = target_deviation(&moved, &target)?;`
pub(crate) fn target_deviation(
    mesh: &TriangleMesh,
    target: &TriangleMesh,
) -> Result<[f64; 3], MeshError> {
    let target = weld_duplicate_vertices(target, GEOMETRIC_COINCIDENCE_TOL)?;
    let target = Target::new(&target)?;
    let reach = reach_of(mesh);
    let found = mesh.vertices.iter().filter_map(|at| target.nearest(*at));
    let gaps: Vec<f64> = found
        .filter(|it| it.is_on(reach))
        .map(|it| it.gap)
        .collect();
    let count = gaps.len().max(1) as f64;
    let average = gaps.iter().sum::<f64>() / count;
    let squares = gaps.iter().map(|gap| (gap - average).powi(2)).sum::<f64>();
    let largest = gaps.iter().copied().fold(0.0, f64::max);
    Ok([average, (squares / count).sqrt(), largest])
}

/// The mesh that stays, and the sides of each of its triangles at a border.
struct Target<'a> {
    mesh: &'a TriangleMesh,
    grid: TriangleGrid<'a>,
    open: Vec<[bool; 3]>,
}

/// The place of the target for one vertex.
struct Place {
    gap: f64,
    /// The unit direction in which the gap becomes larger.
    way: Vec3,
    /// The distance along the target from its border, for a vertex that is not over the target.
    beyond: f64,
}

impl Place {
    /// The place in the plane of a triangle; `to` goes there from the triangle to the vertex.
    fn over([a, b, c]: [Vec3; 3], to: Vec3) -> Option<Self> {
        let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
        let normal = vec3::normalize(normal, f64::MIN_POSITIVE)?;
        let height = vec3::dot(to, normal);
        Some(Self {
            gap: height.abs(),
            way: vec3::scale(normal, height.signum()),
            beyond: 0.0,
        })
    }

    /// Whether the vertex has its own place on the target.
    fn is_on(&self, reach: f64) -> bool {
        self.gap <= reach && self.beyond <= GEOMETRIC_COINCIDENCE_TOL
    }
}

impl<'a> Target<'a> {
    fn new(mesh: &'a TriangleMesh) -> Result<Self, MeshError> {
        let grid = TriangleGrid::new(mesh);
        let grid = grid.ok_or_else(|| refused("expected a target with triangles, got none"))?;
        let sides = sides(&mesh.triangles);
        let is_open = |from, to| sides[&canonical_edge(from, to)].len() == 1;
        let triangles = mesh.triangles.iter();
        let open = triangles.map(|[a, b, c]| [is_open(*a, *b), is_open(*b, *c), is_open(*c, *a)]);
        let open = open.collect();
        Ok(Self { mesh, grid, open })
    }

    fn nearest(&self, at: Vec3) -> Option<Place> {
        let triangle = self.grid.nearest(at)?;
        let corners = self.mesh.triangles[triangle].map(|it| self.mesh.vertices[it]);
        let foot = foot_on_triangle(corners, at);
        let to = vec3::sub(at, foot);
        let gap = vec3::norm(to);
        let up = Place::over(corners, to)?;
        if is_over(corners, at) || gap <= GEOMETRIC_COINCIDENCE_TOL {
            return Some(up);
        }
        // The target goes on in its plane there, thus a step over the border changes no gap suddenly.
        if self.is_at_border(triangle, corners, foot) {
            let beyond = (gap * gap - up.gap * up.gap).max(0.0).sqrt();
            return Some(Place { beyond, ..up });
        }
        let way = vec3::scale(to, 1.0 / gap);
        Some(Place { gap, way, ..up })
    }

    fn is_at_border(&self, triangle: usize, [a, b, c]: [Vec3; 3], foot: Vec3) -> bool {
        let sides = [[a, b], [b, c], [c, a]].into_iter();
        let mut sides = sides.zip(self.open[triangle]);
        let is_on = |side| distance_to_side(side, foot) <= GEOMETRIC_COINCIDENCE_TOL;
        sides.any(|(side, is_open)| is_open && is_on(side))
    }
}

struct Search<'a> {
    target: Target<'a>,
    samples: Vec<Vec3>,
    reach: f64,
}

impl<'a> Search<'a> {
    fn new(mesh: &TriangleMesh, target: Target<'a>) -> Self {
        let every = mesh.vertices.len().div_ceil(MOST_SAMPLES).max(1);
        Self {
            target,
            samples: mesh.vertices.iter().step_by(every).copied().collect(),
            reach: reach_of(mesh),
        }
    }

    /// The pose after the last step that makes the distances smaller.
    fn best(
        &self,
        (steps, tolerance): (u32, f64),
        start: RigidPose,
    ) -> Result<RigidPose, MeshError> {
        let mut pose = start;
        for _ in 0..steps {
            let Some(next) = self.better(&pose, tolerance) else {
                break;
            };
            pose = next;
        }
        self.check_overlap(&pose)?;
        Ok(pose)
    }

    /// The place of each sample that has one on the target. A part that is beside the target has no
    /// place, and it must not pull the mesh.
    fn places(&self, pose: &RigidPose) -> Vec<(Vec3, Place)> {
        let moved = self.samples.iter().map(|at| pose.apply(*at));
        let places = moved.filter_map(|at| Some((at, self.target.nearest(at)?)));
        places
            .filter(|(_, place)| place.is_on(self.reach))
            .collect()
    }

    /// The next pose, with smaller distances. There is none when the movement is not larger than the
    /// tolerance. Half of a step that goes too far is tried.
    fn better(&self, pose: &RigidPose, tolerance: f64) -> Option<RigidPose> {
        let places = self.places(pose);
        let (centre, [turn, shift]) = step(&places)?;
        let sum: f64 = places.iter().map(|(_, place)| place.gap.powi(2)).sum();
        let mut share = 1.0;
        loop {
            let [turn, shift] = [turn, shift].map(|part| vec3::scale(part, share));
            let next = RigidPose::around(centre, turn, shift);
            let moved = || places.iter().map(|(at, _)| (*at, next.apply(*at)));
            if moved().all(|(at, to)| vec3::dist(at, to) <= tolerance) {
                return None;
            }
            let gaps = moved().filter_map(|(_, to)| Some(self.target.nearest(to)?.gap.powi(2)));
            if gaps.sum::<f64>() < sum {
                return Some(pose.then(&next));
            }
            share /= 2.0;
        }
    }

    fn check_overlap(&self, pose: &RigidPose) -> Result<(), MeshError> {
        let matched = self.places(pose).len();
        let share = matched as f64 / self.samples.len().max(1) as f64;
        match share >= LEAST_MATCHED {
            true => Ok(()),
            false => Err(refused(format!(
                "Meshes do not overlap: expected {:.0} % of the vertices on the target, got {:.0} %",
                100.0 * LEAST_MATCHED,
                100.0 * share
            ))),
        }
    }
}

/// The turn and the shift, with the centre of the turn, that make the linear part of the distances
/// zero in the sense of least squares.
fn step(places: &[(Vec3, Place)]) -> Option<(Vec3, [Vec3; 2])> {
    let sum = places.iter().map(|(at, _)| *at).fold([0.0; 3], vec3::add);
    let centre = vec3::scale(sum, 1.0 / places.len() as f64);
    let arms = places.iter().map(|(at, _)| vec3::dist(*at, centre));
    let size = arms.fold(0.0, f64::max);
    if size <= 0.0 {
        return None;
    }
    let (mut matrix, mut right) = ([[0.0; 6]; 6], [0.0; 6]);
    for (at, place) in places {
        let arm = vec3::scale(vec3::sub(*at, centre), 1.0 / size);
        let [[a, b, c], [d, e, f]] = [vec3::cross(arm, place.way), place.way];
        add_row((&mut matrix, &mut right), [a, b, c, d, e, f], place.gap);
    }
    let [a, b, c, d, e, f] = smallest_solution(matrix, right);
    Some((centre, [vec3::scale([a, b, c], 1.0 / size), [d, e, f]]))
}

/// Add one equation to the normal equations of the least squares.
fn add_row((matrix, right): (&mut [[f64; 6]; 6], &mut [f64; 6]), row: [f64; 6], gap: f64) {
    for (line, left) in row.into_iter().enumerate() {
        right[line] -= left * gap;
        (0..6).for_each(|column| matrix[line][column] += left * row[column]);
    }
}

/// The solution without the movements that change no distance.
fn smallest_solution(matrix: [[f64; 6]; 6], right: [f64; 6]) -> [f64; 6] {
    let (sizes, columns) = symmetric_eigen(matrix, 500);
    let largest = sizes.into_iter().fold(0.0, f64::max);
    let mut solution = [0.0; 6];
    for (at, size) in sizes.into_iter().enumerate() {
        if size > FREE_SHARE * largest {
            let along: f64 = (0..6).map(|row| columns[row][at] * right[row]).sum();
            (0..6).for_each(|row| solution[row] += columns[row][at] * along / size);
        }
    }
    solution
}

#[cfg(test)]
#[path = "align_tests.rs"]
mod tests;
