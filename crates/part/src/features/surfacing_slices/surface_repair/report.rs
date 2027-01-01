// SPDX-License-Identifier: GPL-2.0-only
//! What the panel of a mesh repair tells of its result (#4405).
use super::repair;
use crate::{
    feature::surfacing_feature::{SurfacingMeshKind, SurfacingOperation},
    surfacing::mesh::weld_duplicate_vertices,
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};

/// Whether the panel of this operation has rows for its result.
///
/// Example: `is_measured_mesh(definition.operation())` is true for a mesh repair.
pub(crate) fn is_measured_mesh(operation: &SurfacingOperation) -> bool {
    use SurfacingMeshKind::MeshRepair;
    matches!(operation, SurfacingOperation::MeshSurface { kind, .. } if *kind == MeshRepair)
}

/// The lines for the rows of a mesh repair.
///
/// Example: `let lines = mesh_lines(&operation);`
pub(crate) fn mesh_lines(operation: &SurfacingOperation) -> Vec<String> {
    let SurfacingOperation::MeshSurface { mesh, inputs, .. } = operation else {
        return Vec::new();
    };
    let source = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL);
    source.map_or_else(|_| Vec::new(), |mesh| repair::result_lines(&mesh, inputs))
}
