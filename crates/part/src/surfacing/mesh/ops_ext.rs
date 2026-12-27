// SPDX-License-Identifier: GPL-2.0-only
//! Triangle mesh vertex-normal offset operation (Milestone M49 Step 6B-3, #4258).

use super::{MeshError, io::TriangleMesh};
use crate::surfacing::primary_surfaces::{vec_add, vec_scale};

/// Offset every vertex of `mesh` along its area-weighted unit vertex normal by `distance`.
///
/// Example: `let shifted = mesh_offset(&mesh, 0.5)?;`
pub fn mesh_offset(mesh: &TriangleMesh, distance: f64) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    if !distance.is_finite() {
        return Err(MeshError::InvalidParameter(format!(
            "offset distance must be finite, got {distance}"
        )));
    }
    let normals = mesh.vertex_normals();
    let vertices = mesh
        .vertices
        .iter()
        .zip(normals.iter())
        .map(|(&p, &n)| vec_add(p, vec_scale(n, distance)))
        .collect();
    TriangleMesh::new(vertices, mesh.triangles.clone())
}
