// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Smooth: the method of G. Taubin, "A signal processing approach to fair surface design",
//! SIGGRAPH 1995, with limits for the vertices that must stay (#4405).
use super::{
    MeshError, TriangleMesh,
    defects::corners,
    region::{MeshRegion, region_triangles},
    repair_helpers::{boundary_vertex_flags, build_vertex_neighbors},
    shells::{Sides, sides},
};
use crate::{tolerances::ULTRA_FINE_TOL, vec3};
use serde::{Deserialize, Serialize};

type Vec3 = [f64; 3];

/// Two triangles with a larger angle between their normals have a feature edge.
const FEATURE_DEGREES: f64 = 30.0;

/// Which vertices a smoothing moves, and how far. The default holds the border, as a file from
/// before expects it.
///
/// # Example
/// ```ignore
/// let near = SmoothLimits { most_travel: Some(0.1), ..SmoothLimits::default() };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SmoothLimits {
    /// The vertices of the border slide along it.
    pub frees_border: bool,
    /// The vertices of the edges with an angle stay.
    pub keeps_features: bool,
    /// The largest distance in cm of a vertex from its first place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_travel: Option<f64>,
    /// Only the triangles of this region change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<MeshRegion>,
    /// The width in cm of the zone at the limit of the region in which the change increases.
    pub feather: f64,
}

impl SmoothLimits {
    /// Whether the smoothing is the one of a file from before.
    ///
    /// # Example
    /// ```ignore
    /// assert!(SmoothLimits::default().is_empty());
    /// ```
    pub(crate) fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// The two weights and the number of passes of a smoothing.
pub(crate) type SmoothPasses = ([f64; 2], usize);

/// The mesh after the passes, with the same triangles.
///
/// Example: `let calm = smoothed_mesh(&mesh, ([0.5, -0.53], 4), &SmoothLimits::default())?;`
pub(crate) fn smoothed_mesh(
    mesh: &TriangleMesh,
    (weights, passes): SmoothPasses,
    limits: &SmoothLimits,
) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    let smoother = Smoother::new(mesh, limits)?;
    let mut places = mesh.vertices.clone();
    for _ in 0..passes {
        places = smoother.step(&places, weights[0]);
        places = smoother.step(&places, weights[1]);
        smoother.limit_travel(&mut places, limits.most_travel);
    }
    Ok(TriangleMesh {
        vertices: places,
        triangles: mesh.triangles.clone(),
    })
}

/// The largest distance that a vertex moved between two meshes with the same triangles.
///
/// Example: `let greatest = greatest_travel(&before, &after);`
pub(crate) fn greatest_travel(before: &TriangleMesh, after: &TriangleMesh) -> f64 {
    let pairs = before.vertices.iter().zip(&after.vertices);
    pairs.map(|(a, b)| vec3::dist(*a, *b)).fold(0.0, f64::max)
}

/// The vertices that do not move: where more than two triangles meet, and at a feature.
fn held_vertices(
    mesh: &TriangleMesh,
    sides: &Sides,
    limits: &SmoothLimits,
) -> impl Iterator<Item = usize> {
    let crossed = sides.iter().filter(|(_, at)| at.len() > 2);
    let mut held: Vec<usize> = crossed.flat_map(|((a, b), _)| [*a, *b]).collect();
    if limits.keeps_features {
        held.extend(feature_vertices(mesh, sides));
    }
    held.into_iter()
}

struct Smoother<'a> {
    mesh: &'a TriangleMesh,
    neighbors: Vec<Vec<usize>>,
    /// The two neighbours on the border, for a vertex that slides along it.
    rails: Vec<Option<[usize; 2]>>,
    /// The part of the movement that each vertex makes.
    shares: Vec<f64>,
}

impl<'a> Smoother<'a> {
    fn new(mesh: &'a TriangleMesh, limits: &SmoothLimits) -> Result<Self, MeshError> {
        let sides = sides(&mesh.triangles);
        let count = mesh.vertices.len();
        let mut shares = region_shares(mesh, &sides, limits)?;
        held_vertices(mesh, &sides, limits).for_each(|at| shares[at] = 0.0);
        let border = boundary_vertex_flags(count, &mesh.triangles);
        let rails = match limits.frees_border {
            true => border_rails(mesh, &sides),
            false => vec![None; count],
        };
        let fixed = (0..count).filter(|at| border[*at] && rails[*at].is_none());
        fixed.for_each(|at| shares[at] = 0.0);
        Ok(Self {
            mesh,
            neighbors: build_vertex_neighbors(count, &mesh.triangles),
            rails,
            shares,
        })
    }

    fn step(&self, places: &[Vec3], weight: f64) -> Vec<Vec3> {
        let all = places.iter().enumerate();
        all.map(|(at, place)| {
            let share = self.shares[at];
            if share == 0.0 || self.neighbors[at].is_empty() {
                return *place;
            }
            vec3::add(*place, vec3::scale(self.pull(places, at), weight * share))
        })
        .collect()
    }

    /// From a vertex to the middle of its neighbours. On a free border only the part along the
    /// border is used, thus the outline keeps its shape.
    fn pull(&self, places: &[Vec3], at: usize) -> Vec3 {
        let Some([back, ahead]) = self.rails[at] else {
            let near = &self.neighbors[at];
            let sum = near
                .iter()
                .fold([0.0; 3], |sum, other| vec3::add(sum, places[*other]));
            return vec3::sub(vec3::scale(sum, 1.0 / near.len() as f64), places[at]);
        };
        let middle = vec3::scale(vec3::add(places[back], places[ahead]), 0.5);
        let way = vec3::sub(places[ahead], places[back]);
        let Some(way) = vec3::normalize(way, ULTRA_FINE_TOL) else {
            return [0.0; 3];
        };
        vec3::scale(way, vec3::dot(vec3::sub(middle, places[at]), way))
    }

    fn limit_travel(&self, places: &mut [Vec3], most: Option<f64>) {
        let Some(most) = most else {
            return;
        };
        for (place, start) in places.iter_mut().zip(&self.mesh.vertices) {
            let moved = vec3::dist(*place, *start);
            if moved > most {
                let way = vec3::sub(*place, *start);
                *place = vec3::add(*start, vec3::scale(way, most / moved));
            }
        }
    }
}

/// The two border neighbours of each vertex in the middle of a smooth part of the border. A corner of
/// the border has no direction, thus it stays.
fn border_rails(mesh: &TriangleMesh, sides: &Sides) -> Vec<Option<[usize; 2]>> {
    let mut near = vec![Vec::new(); mesh.vertices.len()];
    for ((a, b), _) in sides.iter().filter(|(_, at)| at.len() == 1) {
        near[*a].push(*b);
        near[*b].push(*a);
    }
    let pair = |(at, near): (usize, Vec<usize>)| {
        let pair = <[usize; 2]>::try_from(near).ok()?;
        let places = pair.map(|other| mesh.vertices[other]);
        is_smooth_way(mesh.vertices[at], places).then_some(pair)
    };
    near.into_iter().enumerate().map(pair).collect()
}

/// Whether the way through `at` turns by less than the angle of a feature edge.
fn is_smooth_way(at: Vec3, [back, ahead]: [Vec3; 2]) -> bool {
    let unit = |way| vec3::normalize(way, ULTRA_FINE_TOL);
    let ways = unit(vec3::sub(at, back)).zip(unit(vec3::sub(ahead, at)));
    ways.is_some_and(|(one, other)| vec3::dot(one, other) > FEATURE_DEGREES.to_radians().cos())
}

fn feature_vertices<'a>(
    mesh: &'a TriangleMesh,
    sides: &'a Sides,
) -> impl Iterator<Item = usize> + 'a {
    let features = sides
        .iter()
        .filter(|(_, at)| at.len() == 2 && angle_between(mesh, [at[0], at[1]]) > FEATURE_DEGREES);
    features.flat_map(|((a, b), _)| [*a, *b])
}

/// The angle in degrees between the normals of two triangles. A triangle without a normal makes no
/// angle.
///
/// Example: `assert_eq!(angle_between(&flat, [0, 1]), 0.0);`
pub(super) fn angle_between(mesh: &TriangleMesh, triangles: [usize; 2]) -> f64 {
    let normal = |at: usize| {
        let [a, b, c] = corners(mesh, mesh.triangles[at]);
        let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
        vec3::normalize(normal, f64::MIN_POSITIVE)
    };
    let [Some(one), Some(other)] = triangles.map(normal) else {
        return 0.0;
    };
    vec3::dot(one, other).clamp(-1.0, 1.0).acos().to_degrees()
}

/// 1 for each vertex, or the share of each vertex of the region: 0 at its limit, and 1 at the
/// distance `feather` from it.
fn region_shares(
    mesh: &TriangleMesh,
    sides: &Sides,
    limits: &SmoothLimits,
) -> Result<Vec<f64>, MeshError> {
    let Some(region) = &limits.region else {
        return Ok(vec![1.0; mesh.vertices.len()]);
    };
    let chosen = region_triangles(mesh, region)?;
    let limit = region_limit(sides, &chosen);
    let share = |at: usize| feathered(gap_to(mesh, &limit, at), limits.feather);
    let is_inside = region_vertices(mesh, &chosen);
    let all = is_inside.iter().enumerate();
    Ok(all
        .map(|(at, it)| if *it { share(at) } else { 0.0 })
        .collect())
}

/// The distance of the vertex `at` from the nearest one of `others`.
fn gap_to(mesh: &TriangleMesh, others: &[usize], at: usize) -> f64 {
    let places = others.iter().map(|it| mesh.vertices[*it]);
    let gaps = places.map(|it| vec3::dist(mesh.vertices[at], it));
    gaps.fold(f64::INFINITY, f64::min)
}

fn region_vertices(mesh: &TriangleMesh, chosen: &[bool]) -> Vec<bool> {
    let mut is_inside = vec![false; mesh.vertices.len()];
    let inside = mesh.triangles.iter().zip(chosen).filter(|(_, it)| **it);
    for at in inside.flat_map(|(corners, _)| corners) {
        is_inside[*at] = true;
    }
    is_inside
}

/// The vertices between the region and the rest of the mesh.
fn region_limit(sides: &Sides, chosen: &[bool]) -> Vec<usize> {
    let is_limit = |at: &&Vec<usize>| {
        let inside = at.iter().filter(|triangle| chosen[**triangle]).count();
        inside > 0 && inside < at.len()
    };
    let limit = sides.iter().filter(|(_, at)| is_limit(at));
    let mut found: Vec<usize> = limit.flat_map(|((a, b), _)| [*a, *b]).collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// A part of a cosine from 0 at the limit to 1 at the width of the zone.
fn feathered(gap: f64, width: f64) -> f64 {
    if gap >= width {
        return if gap > 0.0 { 1.0 } else { 0.0 };
    }
    0.5 * (1.0 - (std::f64::consts::PI * gap / width).cos())
}

#[cfg(test)]
#[path = "smooth_tests.rs"]
mod tests;
