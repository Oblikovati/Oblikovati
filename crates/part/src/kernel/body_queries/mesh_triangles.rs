// SPDX-License-Identifier: GPL-2.0-only
//! The triangles of a mesh, and its place that is nearest to a point (#4405).

use super::facets::tessellate_shape;
use crate::{
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::{add, cross, dist, dot, normalize, scale, sub},
};
use martensite_tkbrep::topods::Shape;

type Vec3 = [f64; 3];

/// One triangle with the box around it.
struct Facet {
    corners: [Vec3; 3],
    normal: Vec3,
    limits: [Vec3; 2],
}

pub(crate) struct MeshTriangles {
    facets: Vec<Facet>,
}

/// The nearest place on a mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MeshPlace {
    pub(crate) distance: f64,
    pub(crate) at: Vec3,
    pub(crate) normal: Vec3,
}

impl MeshTriangles {
    /// The triangles of a body that a mesh tool made. They are its exact faces.
    pub(crate) fn new(body: &Shape) -> Result<Self, String> {
        let read = tessellate_shape(
            body,
            CONFUSION_TOL,
            true,
            false,
            "mesh",
            "triangles of a mesh",
        )?;
        let places = read.vertex_coordinates.unwrap_or_default();
        let corners = corner_places(
            places.as_chunks::<3>().0,
            &read.vertex_indices.unwrap_or_default(),
        )?;
        Ok(Self::of(corners.as_chunks::<3>().0))
    }

    fn of(triangles: &[[Vec3; 3]]) -> Self {
        let facet = |corners: &[Vec3; 3]| {
            let [a, b, c] = *corners;
            Some(Facet {
                corners: *corners,
                normal: normalize(cross(sub(b, a), sub(c, a)), SINGULARITY_TOL)?,
                limits: limits_of(corners),
            })
        };
        Self {
            facets: triangles.iter().filter_map(facet).collect(),
        }
    }

    pub(crate) fn corners(&self) -> impl Iterator<Item = &[Vec3; 3]> {
        self.facets.iter().map(|facet| &facet.corners)
    }

    /// `None` for a mesh without a triangle.
    pub(crate) fn nearest(&self, at: Vec3) -> Option<MeshPlace> {
        let mut best: Option<(f64, Vec3, &Facet)> = None;
        for facet in &self.facets {
            let least = best.map_or(f64::INFINITY, |(distance, ..)| distance);
            if distance_to_box(at, facet.limits) >= least {
                continue;
            }
            let foot = nearest_on_triangle(at, &facet.corners);
            let distance = dist(at, foot);
            if distance < least {
                best = Some((distance, foot, facet));
            }
        }
        best.map(|(distance, at, facet)| MeshPlace {
            distance,
            at,
            normal: facet.normal,
        })
    }
}

fn corner_places(places: &[Vec3], indices: &[i64]) -> Result<Vec<Vec3>, String> {
    let corner = |index: &i64| {
        let place = usize::try_from(*index).ok();
        let place = place.and_then(|index| places.get(index));
        place.copied().ok_or_else(|| {
            let count = places.len();
            format!("corner {index} of a mesh: expected an index below {count}")
        })
    };
    indices.iter().map(corner).collect()
}

fn sides([a, b, c]: &[Vec3; 3]) -> [[Vec3; 2]; 3] {
    [[*a, *b], [*b, *c], [*c, *a]]
}

fn limits_of(corners: &[Vec3; 3]) -> [Vec3; 2] {
    [f64::min, f64::max].map(|choose: fn(f64, f64) -> f64| {
        std::array::from_fn(|axis| {
            choose(choose(corners[0][axis], corners[1][axis]), corners[2][axis])
        })
    })
}

/// Zero for a point in the box.
pub(crate) fn distance_to_box(at: Vec3, [low, high]: [Vec3; 2]) -> f64 {
    let inside: Vec3 = std::array::from_fn(|axis| at[axis].clamp(low[axis], high[axis]));
    dist(at, inside)
}

/// The place of the line between two ends that is nearest to `at`.
pub(crate) fn nearest_on_side(at: Vec3, [from, to]: [Vec3; 2]) -> Vec3 {
    let along = sub(to, from);
    let part = dot(sub(at, from), along) / dot(along, along).max(f64::MIN_POSITIVE);
    add(from, scale(along, part.clamp(0.0, 1.0)))
}

fn nearest_on_triangle(at: Vec3, corners: &[Vec3; 3]) -> Vec3 {
    let [a, b, c] = *corners;
    let normal = cross(sub(b, a), sub(c, a));
    let height = dot(sub(at, a), normal) / dot(normal, normal).max(f64::MIN_POSITIVE);
    let foot = sub(at, scale(normal, height));
    let is_left = |[from, to]: [Vec3; 2]| dot(cross(sub(to, from), sub(foot, from)), normal) >= 0.0;
    if sides(corners).into_iter().all(is_left) {
        return foot;
    }
    let feet = sides(corners).map(|side| nearest_on_side(at, side));
    let nearer = |a: Vec3, b: Vec3| if dist(b, at) < dist(a, at) { b } else { a };
    nearer(nearer(feet[0], feet[1]), feet[2])
}

#[cfg(test)]
mod tests;
