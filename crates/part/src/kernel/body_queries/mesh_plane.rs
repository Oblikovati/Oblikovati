// SPDX-License-Identifier: GPL-2.0-only
//! The smallest, the mean, and the largest distance from a mesh to a plane (#4405).
//!
//! The distance is linear on each triangle. Thus the limits are at corners, and the mean of a triangle
//! is the mean of its three corners: the result is exact.

use super::{MOST_NEEDLES, mesh_vertices::mesh_vertices};
use crate::{
    kernel::{
        body_queries::{
            collect_unique_shapes,
            deviation_range::{Deviation, DeviationRange},
            deviation_target::DeviationTarget,
        },
        prism::in_parallel,
    },
    tolerances::CONFUSION_TOL,
    vec3::{cross, dot, sub},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;

/// The deviation of `mesh` from the plane with a place and a unit normal. It is negative behind the
/// plane.
pub(crate) fn mesh_plane_deviation(
    mesh: &Shape,
    plane: [[f64; 3]; 2],
) -> Result<DeviationRange, String> {
    let target = DeviationTarget::Plane(plane);
    let corners = mesh_vertices(mesh)?;
    let found: Result<Vec<Deviation>, _> = corners.iter().map(|at| target.measure(*at)).collect();
    let found = found?;
    let [least, most] = limits(&found).ok_or("expected a mesh with corners")?;
    let step = found.len().div_ceil(MOST_NEEDLES).max(1);
    Ok(DeviationRange {
        least,
        most,
        mean: mean_distance(mesh, plane)?,
        tolerance: CONFUSION_TOL,
        comb: found.iter().step_by(step).copied().collect(),
    })
}

/// The first one of equal corners is the one with the lowest index.
fn limits(found: &[Deviation]) -> Option<[Deviation; 2]> {
    let by_distance = |a: &&Deviation, b: &&Deviation| a.distance.total_cmp(&b.distance);
    let least = found.iter().min_by(by_distance)?;
    let most = found.iter().rev().max_by(by_distance)?;
    Some([*least, *most])
}

/// The mean of the triangles, each with its area as its weight.
fn mean_distance(mesh: &Shape, plane: [[f64; 3]; 2]) -> Result<f64, String> {
    let faces = collect_unique_shapes(mesh, ShapeEnum::Face, ShapeEnum::Shape)?;
    let parts = in_parallel(&faces, |face| area_and_distance(face, plane));
    let mut sums = [0.0; 2];
    for part in parts {
        let [area, distance] = part?;
        sums = [sums[0] + area, sums[1] + area * distance];
    }
    let [area, total] = sums;
    if area > 0.0 {
        Ok(total / area)
    } else {
        Err("expected a mesh with an area".into())
    }
}

/// Two times the area of a triangle, and its mean distance.
fn area_and_distance(face: &Shape, [origin, normal]: [[f64; 3]; 2]) -> Result<[f64; 2], String> {
    let corners = mesh_vertices(face)?;
    let [a, b, c] = corners[..] else {
        let count = corners.len();
        return Err(format!("face of a mesh with {count} corners: expected 3"));
    };
    let square = cross(sub(b, a), sub(c, a));
    let distance = [a, b, c].map(|at| dot(sub(at, origin), normal));
    let mean = distance.iter().sum::<f64>() / 3.0;
    Ok([dot(square, square).sqrt(), mean])
}
