// SPDX-License-Identifier: GPL-2.0-only
//! What the panel of a mesh tool tells of its result (#4405).
use super::{bridge, position, reduce, repair, smooth, subset};
use crate::{
    feature::surfacing_feature::{
        MeasuredMesh, SurfacingMeshKind, SurfacingOperation, measured_edit,
    },
    surfacing::mesh::{TriangleMesh, weld_duplicate_vertices},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};

/// Whether the panel of this operation has rows for its result.
///
/// Example: `is_measured_mesh(definition.operation())` is true for a mesh repair.
pub(crate) fn is_measured_mesh(operation: &SurfacingOperation) -> bool {
    use SurfacingMeshKind::{
        MeshBridge, MeshPosition, MeshReduce, MeshRepair, MeshSmooth, MeshSubset,
    };
    let SurfacingOperation::MeshSurface { kind, .. } = operation else {
        return false;
    };
    matches!(
        kind,
        MeshBridge | MeshPosition | MeshRepair | MeshReduce | MeshSmooth | MeshSubset
    )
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
    match kind {
        SurfacingMeshKind::MeshRepair => Some(repair::result_lines(&source, inputs)),
        SurfacingMeshKind::MeshSubset => subset::result_lines(&source, inputs),
        _ => {
            let made = measured_edit(*kind, mesh, mesh_numbers(operation)?, inputs).ok()?;
            Some(match inputs.position {
                Some(_) => position::result_lines(&made.mesh, inputs),
                None => changed_lines(*kind, &source, &made),
            })
        }
    }
}

fn changed_lines(
    kind: SurfacingMeshKind,
    source: &TriangleMesh,
    made: &MeasuredMesh,
) -> Vec<String> {
    match kind {
        SurfacingMeshKind::MeshReduce => reduce::result_lines(source, made),
        SurfacingMeshKind::MeshBridge => bridge::result_lines(source, &made.mesh),
        _ => smooth::result_lines(source, &made.mesh),
    }
}
