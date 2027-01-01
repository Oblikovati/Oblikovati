// SPDX-License-Identifier: GPL-2.0-only
//! The mesh that a smooth, reduce, hole-fill, or offset operation makes (#4258, #4395).
use super::SurfacingMeshKind;
use crate::{
    surfacing::{
        mesh::{
            HoleFillReport, TriangleMesh, decimate_mesh_shortest_edge,
            fill_planar_boundary_holes_with_max_size, mesh_offset, mesh_offset_shell,
            taubin_smooth_mesh, weld_duplicate_vertices,
        },
        primary_surfaces::PrimarySurfaceError,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use std::fmt::Display;

/// The `iterations` of an offset that makes a closed mesh. A file from before has 0, and keeps the
/// offset surface only.
pub(crate) const OFFSET_SHELL: u32 = 1;

type EditedMesh = Result<TriangleMesh, PrimarySurfaceError>;

fn refused(cause: impl Display) -> PrimarySurfaceError {
    PrimarySurfaceError::InvalidInput(cause.to_string())
}

pub(super) fn edited_mesh(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> EditedMesh {
    use SurfacingMeshKind as K;
    let welded = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL).map_err(refused)?;
    match kind {
        K::MeshSmooth => smooth(&welded, iterations, factor),
        K::MeshReduce => {
            decimate_mesh_shortest_edge(&welded, (iterations as usize).max(4)).map_err(refused)
        }
        K::MeshHoleFill => fill_holes(&welded, iterations, factor),
        K::MeshOffset => offset(&welded, iterations, factor),
        K::NurbsToMesh | K::FitNurbsFromMesh => {
            Err(refused(format!("{kind:?}: expected a mesh edit")))
        }
    }
}

fn offset(mesh: &TriangleMesh, output: u32, distance: f64) -> EditedMesh {
    let made = match output {
        OFFSET_SHELL => mesh_offset_shell(mesh, distance),
        _ => mesh_offset(mesh, distance),
    };
    made.map_err(refused)
}

fn smooth(mesh: &TriangleMesh, iterations: u32, factor: f64) -> EditedMesh {
    let lambda = match factor > 0.0 && factor < 1.0 {
        true => factor,
        false => 0.5,
    };
    let steps = (iterations as usize).max(1);
    taubin_smooth_mesh(mesh, lambda, -(lambda + 0.03), steps, true).map_err(refused)
}

/// Why each hole stays open; a mesh without a hole in the limit has no reasons.
fn no_hole_filled(reasons: &[String], max_edges: u32) -> String {
    match (reasons, max_edges) {
        ([], 0) => "mesh hole fill: expected an open hole, got a mesh without one".into(),
        ([], limit) => format!("mesh hole fill: expected a hole with at most {limit} edges"),
        _ => format!("mesh hole fill: no hole is filled: {}", reasons.join("; ")),
    }
}

/// Fill the holes. A mesh in which each hole stays open is refused with the reasons.
fn fill_holes(mesh: &TriangleMesh, iterations: u32, factor: f64) -> EditedMesh {
    let filled = filled_holes(mesh, iterations)?;
    if filled.holes_filled == 0 {
        return Err(refused(no_hole_filled(&filled.holes_refused, iterations)));
    }
    smooth_patches(filled.mesh, factor)
}

/// The result of an edit in a file of an older version. Such a file can have a hole fill that fills
/// nothing, and it must open as before.
pub(super) fn edited_mesh_of_old_file(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> EditedMesh {
    if kind != SurfacingMeshKind::MeshHoleFill {
        return edited_mesh(kind, mesh, iterations, factor);
    }
    let welded = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL).map_err(refused)?;
    smooth_patches(filled_holes(&welded, iterations)?.mesh, factor)
}

fn filled_holes(
    mesh: &TriangleMesh,
    iterations: u32,
) -> Result<HoleFillReport, PrimarySurfaceError> {
    let max_edges = match iterations {
        0 => usize::MAX,
        count => count as usize,
    };
    fill_planar_boundary_holes_with_max_size(mesh, max_edges).map_err(refused)
}

fn smooth_patches(mesh: TriangleMesh, factor: f64) -> EditedMesh {
    match factor.round() as i32 {
        1 => taubin_smooth_mesh(&mesh, 0.35, -0.38, 2, true).map_err(refused),
        2 => taubin_smooth_mesh(&mesh, 0.5, -0.53, 5, true).map_err(refused),
        _ => Ok(mesh),
    }
}

#[cfg(test)]
#[path = "eval_mesh_edit_tests.rs"]
mod tests;
