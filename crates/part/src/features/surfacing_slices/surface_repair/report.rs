// SPDX-License-Identifier: GPL-2.0-only
//! What the panel of a mesh tool tells of its result (#4405).
use super::{reduce, repair, smooth, subset};
use crate::{
    feature::surfacing_feature::{
        SurfacingMeshKind, SurfacingOperation, edited_mesh, reduced_mesh,
    },
    surfacing::mesh::weld_duplicate_vertices,
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};

/// Whether the panel of this operation has rows for its result.
///
/// Example: `is_measured_mesh(definition.operation())` is true for a mesh repair.
pub(crate) fn is_measured_mesh(operation: &SurfacingOperation) -> bool {
    use SurfacingMeshKind::{MeshReduce, MeshRepair, MeshSmooth, MeshSubset};
    let SurfacingOperation::MeshSurface { kind, .. } = operation else {
        return false;
    };
    matches!(kind, MeshRepair | MeshReduce | MeshSmooth | MeshSubset)
}

/// The lines for the rows of a mesh tool.
///
/// Example: `let lines = mesh_lines(&operation);`
pub(crate) fn mesh_lines(operation: &SurfacingOperation) -> Vec<String> {
    measured_lines(operation).unwrap_or_default()
}

/// The number and the size of a mesh tool.
fn mesh_numbers(operation: &SurfacingOperation) -> Option<(u32, f64)> {
    match operation {
        SurfacingOperation::MeshSurface {
            iterations, factor, ..
        } => Some((*iterations, *factor)),
        _ => None,
    }
}

fn measured_lines(operation: &SurfacingOperation) -> Option<Vec<String>> {
    let SurfacingOperation::MeshSurface {
        kind, mesh, inputs, ..
    } = operation
    else {
        return None;
    };
    let source = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL).ok()?;
    let settings = mesh_numbers(operation)?;
    match kind {
        SurfacingMeshKind::MeshRepair => Some(repair::result_lines(&source, inputs)),
        SurfacingMeshKind::MeshSubset => subset::result_lines(&source, inputs),
        SurfacingMeshKind::MeshReduce => reduced_mesh(&source, settings, inputs.percent)
            .map(|made| reduce::result_lines(&source, made))
            .ok(),
        _ => edited_mesh(*kind, &source, settings, inputs)
            .map(|made| smooth::result_lines(&source, &made))
            .ok(),
    }
}
