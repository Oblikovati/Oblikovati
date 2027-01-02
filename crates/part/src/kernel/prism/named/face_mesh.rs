// SPDX-License-Identifier: GPL-2.0-only
//! Named, complete derived face meshes for display, not geometric decisions (#4048).
use super::*;
use crate::kernel::DisplayDetail;

/// Display triangles retained under the exact face reference that produced them.
/// Example: compare `key` with a selected face before coloring `triangles`.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedFaceMesh {
    pub key: Vec<u8>,
    pub triangles: Vec<[[f64; 3]; 3]>,
    pub normals: Vec<[[f64; 3]; 3]>,
}

impl NamedFaceMesh {
    /// Display boundary segments (facet sides shared by only one triangle in this face).
    pub fn boundary_segments(&self) -> Vec<[[f64; 3]; 2]> {
        super::super::mesh::boundary_segments(&self.triangles)
    }
}

impl NamedSolid {
    /// Mesh a copied body with one complete, uniquely named group per face.
    /// Example: `solid.named_face_meshes(&history, document, options)?`.
    pub fn named_face_meshes(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        detail: impl Into<DisplayDetail>,
    ) -> Result<Vec<NamedFaceMesh>, String> {
        let keys = self.face_reference_keys(history, document)?;
        let faces = keys
            .iter()
            .map(|k| self.native_face(history, document, k).cloned())
            .collect::<Result<Vec<_>, _>>()?;
        let body = self.native_shape(history, document)?;
        let detail = detail.into();
        let display = super::super::mesh::named_face_display_triangles(body, &faces, detail, true)?;
        Ok(keys
            .into_iter()
            .zip(display)
            .map(to_named_face_mesh)
            .collect())
    }
}

fn to_named_face_mesh(
    (key, face): (Vec<u8>, Vec<super::super::mesh::DisplayTriangle>),
) -> NamedFaceMesh {
    NamedFaceMesh {
        key,
        triangles: face.iter().map(|t| t.positions).collect(),
        normals: face.into_iter().filter_map(|t| t.normals).collect(),
    }
}
