// SPDX-License-Identifier: GPL-2.0-only
//! The triangles of a mesh that the user selects for Mesh Subset and Mesh Smooth (#4405).
//!
//! A region keeps the clicked places and not the numbers of the triangles, thus it stays at its place
//! when the source mesh changes.
use super::{
    MeshError, TriangleMesh,
    defects::corners,
    nearest::{TriangleGrid, distance_to_triangle},
    repair_helpers::compact_mesh,
    shells::sides,
    smooth::angle_between,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

type Vec3 = [f64; 3];

/// How far a region goes from a clicked triangle.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RegionReach {
    /// Over each side whose two triangles make a smaller angle, in degrees.
    Angle(f64),
    /// To the triangles that are connected and nearer than this distance in cm.
    Radius(f64),
    /// Only the triangle.
    Triangle,
}

/// A change of a selected region.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RegionStep {
    /// Add one ring of triangles.
    Grow,
    /// Add all that is connected.
    GrowAll,
    Invert,
}

/// The clicked places in cm, their reach, and the changes after the clicks.
///
/// # Example
/// ```ignore
/// let flat = MeshRegion { seeds: vec![[1.0, 2.0, 0.0]], reach: RegionReach::Angle(3.0), steps: vec![] };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MeshRegion {
    pub seeds: Vec<Vec3>,
    pub reach: RegionReach,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<RegionStep>,
}

/// For each triangle whether it is in the region.
///
/// Example: `let count = region_triangles(&mesh, &region)?.iter().filter(|it| **it).count();`
pub(crate) fn region_triangles(
    mesh: &TriangleMesh,
    region: &MeshRegion,
) -> Result<Vec<bool>, MeshError> {
    check_reach(region.reach)?;
    let near = connected(mesh);
    let mut chosen = vec![false; mesh.triangles.len()];
    let grid = TriangleGrid::new(mesh);
    let seeds = region.seeds.iter();
    let seeds = seeds.filter_map(|at| Some((*at, grid.as_ref()?.nearest(*at)?)));
    for (at, seed) in seeds {
        let found = flood(&near, &[seed], |from, to| {
            is_reached(mesh, (region.reach, at), [from, to])
        });
        found.into_iter().for_each(|found| chosen[found] = true);
    }
    let steps = region.steps.iter();
    Ok(steps.fold(chosen, |chosen, step| changed(&near, chosen, *step)))
}

/// Whether the region of a click at `at` goes on from one triangle to the next one.
fn is_reached(mesh: &TriangleMesh, (reach, at): (RegionReach, Vec3), step: [usize; 2]) -> bool {
    let [_, to] = step;
    let gap = || distance_to_triangle(corners(mesh, mesh.triangles[to]), at);
    match reach {
        RegionReach::Angle(most) => angle_between(mesh, step) < most,
        RegionReach::Radius(most) => gap() <= most,
        RegionReach::Triangle => false,
    }
}

fn check_reach(reach: RegionReach) -> Result<(), MeshError> {
    let (RegionReach::Angle(size) | RegionReach::Radius(size)) = reach else {
        return Ok(());
    };
    match size.is_finite() && size > 0.0 {
        true => Ok(()),
        false => Err(MeshError::InvalidParameter(format!(
            "mesh region: expected a reach of more than 0, got {size}"
        ))),
    }
}

/// The triangles beside each triangle.
fn connected(mesh: &TriangleMesh) -> Vec<Vec<usize>> {
    let mut near = vec![Vec::new(); mesh.triangles.len()];
    for at in sides(&mesh.triangles).values() {
        for one in at {
            near[*one].extend(at.iter().filter(|other| *other != one));
        }
    }
    near
}

/// The triangles that a walk from `seeds` finds.
fn flood(
    near: &[Vec<usize>],
    seeds: &[usize],
    is_reached: impl Fn(usize, usize) -> bool,
) -> Vec<usize> {
    let mut is_found = vec![false; near.len()];
    seeds.iter().for_each(|seed| is_found[*seed] = true);
    let mut waiting: VecDeque<usize> = seeds.iter().copied().collect();
    let mut found = Vec::new();
    while let Some(from) = waiting.pop_front() {
        found.push(from);
        for to in &near[from] {
            if !is_found[*to] && is_reached(from, *to) {
                is_found[*to] = true;
                waiting.push_back(*to);
            }
        }
    }
    found
}

fn changed(near: &[Vec<usize>], chosen: Vec<bool>, step: RegionStep) -> Vec<bool> {
    let is_beside = |at: usize| chosen[at] || near[at].iter().any(|other| chosen[*other]);
    match step {
        RegionStep::Invert => chosen.iter().map(|it| !it).collect(),
        RegionStep::Grow => (0..chosen.len()).map(is_beside).collect(),
        RegionStep::GrowAll => {
            let seeds: Vec<usize> = (0..chosen.len()).filter(|at| chosen[*at]).collect();
            let mut all = chosen;
            let found = flood(near, &seeds, |_, _| true).into_iter();
            found.for_each(|at| all[at] = true);
            all
        }
    }
}

/// The region as a mesh, and the rest of the mesh. Both have the vertices at their common limit. A
/// region without triangles, or with all of them, is refused.
///
/// Example: `let [part, rest] = divided_mesh(&mesh, &region)?;`
pub(crate) fn divided_mesh(
    mesh: &TriangleMesh,
    region: &MeshRegion,
) -> Result<[TriangleMesh; 2], MeshError> {
    mesh.validate()?;
    let chosen = region_triangles(mesh, region)?;
    check_divides(&chosen)?;
    let part = |is_region: bool| {
        let all = mesh.triangles.iter().zip(&chosen);
        let own = all.map(|(corners, it)| (*it == is_region).then_some(*corners));
        compact_mesh(&mesh.vertices, &own.collect::<Vec<_>>())
    };
    Ok([part(true), part(false)])
}

fn check_divides(chosen: &[bool]) -> Result<(), MeshError> {
    let (count, all) = (chosen.iter().filter(|it| **it).count(), chosen.len());
    let what = match count {
        0 => "no",
        _ if count == all => "all",
        _ => return Ok(()),
    };
    Err(MeshError::InvalidParameter(format!(
        "mesh subset: cannot separate or delete {what} triangles, got {count} of {all}"
    )))
}

#[cfg(test)]
#[path = "region_tests.rs"]
mod tests;
