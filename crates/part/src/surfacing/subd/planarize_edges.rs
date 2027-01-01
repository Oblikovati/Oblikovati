// SPDX-License-Identifier: GPL-2.0-only
//! Chains of edges whose vertices go to a plane (#4405).
use super::{
    SubdCage, SubdError,
    chains::{Chain, Edge, chains_of, refused},
};
use crate::{
    surfacing::curve_tools::{GEOM_EPS, best_fit_plane, plane_with_locked_ends},
    vec3,
};
use serde::{Deserialize, Serialize};

/// A normal with a smaller part along the normal of the plane does not reach the plane.
// tol:angular — the cosine of the angle between two normals.
const LEAST_COSINE: f64 = 0.1;

type Plane = ([f64; 3], [f64; 3]);

/// How the vertices of selected edges go to a plane.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EdgePlane {
    /// The normal of the plane. Without it, the plane fits the vertices.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal: Option<[f64; 3]>,
    /// The vertices go along the normals of the form, and not straight to the plane.
    pub is_adaptive: bool,
    /// The two ends of an open chain stay where they are.
    pub locks_ends: bool,
}

impl SubdCage {
    /// Put the vertices of each separate chain of edges on a plane.
    ///
    /// Example: `let made = cage.planarized(&[[0, 1], [1, 2]], plane)?;`
    pub(crate) fn planarized(
        &self,
        edges: &[Edge],
        options: EdgePlane,
    ) -> Result<SubdCage, SubdError> {
        check_count(edges)?;
        let normals = self.vertex_normals()?;
        let mut made = self.clone();
        for chain in chains_of(edges)? {
            let locks = options.locks_ends && !chain.is_closed;
            let (origin, normal) = self.plane_of(&chain, options.normal, locks)?;
            for vertex in movable(&chain, locks) {
                let way = way_to_plane(normal, options.is_adaptive.then_some(normals[*vertex]));
                let at = &mut made.vertices[*vertex];
                let height = vec3::dot(vec3::sub(*at, origin), normal);
                *at = vec3::sub(*at, vec3::scale(way, height));
            }
        }
        made.validate().map(|()| made)
    }

    fn plane_of(
        &self,
        chain: &Chain,
        normal: Option<[f64; 3]>,
        locks_ends: bool,
    ) -> Result<Plane, SubdError> {
        let points = chain.vertices.iter().map(|vertex| self.vertices[*vertex]);
        let points: Vec<[f64; 3]> = points.collect();
        let plane = match (normal, locks_ends) {
            (None, true) => plane_with_locked_ends(&points),
            (None, false) => best_fit_plane(&points),
            (Some(normal), true) => plane_through_ends(&points, normal),
            (Some(normal), false) => best_fit_plane(&points).map(|(middle, _)| (middle, normal)),
        };
        let (origin, normal) = plane.map_err(refused)?;
        let reason = || refused(format!("plane normal {normal:?}, expected a direction"));
        let normal = vec3::normalize(normal, GEOM_EPS).ok_or_else(reason)?;
        Ok((origin, normal))
    }
}

fn check_count(edges: &[Edge]) -> Result<(), SubdError> {
    match edges.len() {
        0 | 1 => Err(refused(format!(
            "{} edges, expected 2 or more",
            edges.len()
        ))),
        _ => Ok(()),
    }
}

/// The vertices of a chain that can move: all, or those between its ends.
fn movable(chain: &Chain, locks_ends: bool) -> &[usize] {
    match (locks_ends, &chain.vertices[..]) {
        (true, [_, inner @ .., _]) => inner,
        (_, all) => all,
    }
}

/// The plane with the line between the ends that is nearest to the direction `normal`.
fn plane_through_ends(points: &[[f64; 3]], normal: [f64; 3]) -> Result<Plane, String> {
    let [start, end] = [points[0], points[points.len() - 1]];
    let Some(along) = vec3::normalize(vec3::sub(end, start), GEOM_EPS) else {
        return Ok((start, normal));
    };
    let across = vec3::sub(normal, vec3::scale(along, vec3::dot(normal, along)));
    match vec3::norm(across) > LEAST_COSINE * vec3::norm(normal) {
        true => Ok((start, across)),
        false => Err(format!(
            "the line between the locked ends goes along the plane normal {normal:?}, expected a different plane or no Lock Ends"
        )),
    }
}

/// The way to the plane from a height of 1.
fn way_to_plane(normal: [f64; 3], along: Option<[f64; 3]>) -> [f64; 3] {
    let along = along.unwrap_or(normal);
    let cosine = vec3::dot(along, normal);
    match cosine.abs() < LEAST_COSINE {
        true => normal,
        false => vec3::scale(along, 1.0 / cosine),
    }
}

#[cfg(test)]
#[path = "planarize_edges_tests.rs"]
mod tests;
