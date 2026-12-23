// SPDX-License-Identifier: GPL-2.0-only
//! The mesh that a smooth, reduce, hole-fill, or offset operation makes (#4258, #4395).
use super::SurfacingMeshKind;
use crate::{
    surfacing::{
        mesh::{
            TriangleMesh, decimate_mesh_shortest_edge, fill_planar_boundary_holes_with_max_size,
            mesh_offset, taubin_smooth_mesh, weld_duplicate_vertices,
        },
        primary_surfaces::PrimarySurfaceError,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use std::fmt::Display;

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
    // A pole or a seam of a surface gives points and triangles that have no size.
    let welded = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL).map_err(refused)?;
    let mesh = &welded;
    match kind {
        SurfacingMeshKind::MeshSmooth => smooth(mesh, iterations, factor),
        SurfacingMeshKind::MeshReduce => {
            decimate_mesh_shortest_edge(mesh, (iterations as usize).max(4)).map_err(refused)
        }
        SurfacingMeshKind::MeshHoleFill => fill_holes(mesh, iterations, factor),
        SurfacingMeshKind::MeshOffset => mesh_offset(mesh, factor).map_err(refused),
        SurfacingMeshKind::NurbsToMesh | SurfacingMeshKind::FitNurbsFromMesh => {
            Err(refused(format!("{kind:?}: expected a mesh edit")))
        }
    }
}

fn smooth(mesh: &TriangleMesh, iterations: u32, factor: f64) -> EditedMesh {
    let lambda = match factor > 0.0 && factor < 1.0 {
        true => factor,
        false => 0.5,
    };
    let steps = (iterations as usize).max(1);
    taubin_smooth_mesh(mesh, lambda, -(lambda + 0.03), steps, true).map_err(refused)
}

fn fill_holes(mesh: &TriangleMesh, iterations: u32, factor: f64) -> EditedMesh {
    let max_edges = match iterations {
        0 => usize::MAX,
        count => count as usize,
    };
    let filled = fill_planar_boundary_holes_with_max_size(mesh, max_edges).map_err(refused)?;
    match factor.round() as i32 {
        1 => taubin_smooth_mesh(&filled.mesh, 0.35, -0.38, 2, true).map_err(refused),
        2 => taubin_smooth_mesh(&filled.mesh, 0.5, -0.53, 5, true).map_err(refused),
        _ => Ok(filled.mesh),
    }
}
