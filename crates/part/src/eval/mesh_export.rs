// SPDX-License-Identifier: GPL-2.0-only
//! The mesh of picked bodies and the edges that leave it open (#4405).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    exported_mesh::ExportedMesh,
    kernel::{NamedSolid, body_queries::hex_key, face_outline::free_edges},
};
use oblikovati_api::{
    types::{FORMAT_STL, RESOLUTION_HIGH},
    wire::ExportRequest,
};
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// The number of sides of the mesh of the bodies `body_keys` that do not have two triangles.
    /// A closed mesh has none. No key stands for all bodies.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart) {
    /// let is_closed = part.open_mesh_side_count(&[]).is_ok_and(|count| count == 0);
    /// # }
    /// ```
    pub fn open_mesh_side_count(&self, body_keys: &[String]) -> Result<usize, DomainError> {
        Ok(self.exported_mesh(body_keys)?.open_edge_count())
    }

    /// The binary SLC file with the slices of the closed bodies `body_keys`, and their number.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart) {
    /// let (bytes, count) = part.contour_file(&[], 0.1).unwrap();
    /// # }
    /// ```
    pub fn contour_file(
        &self,
        body_keys: &[String],
        thickness_mm: f64,
    ) -> Result<(Vec<u8>, usize), DomainError> {
        let file = self.exported_mesh(body_keys)?.contour_file(thickness_mm);
        file.map_err(|cause| eval_err("contours", cause))
    }

    /// The stitched triangles of the bodies. The facets are at most 0.0125 mm and 5 degrees from
    /// the surfaces.
    fn exported_mesh(&self, body_keys: &[String]) -> Result<ExportedMesh, DomainError> {
        let request = ExportRequest {
            format: FORMAT_STL.0.into(),
            resolution: RESOLUTION_HIGH.0.into(),
            body_keys: Some(body_keys.to_vec()),
            ..Default::default()
        };
        let (bytes, _) = self.export_bodies(&request, "mesh")?;
        ExportedMesh::from_binary_stl(&bytes).map_err(|cause| eval_err("export mesh", cause))
    }

    /// The keys of the edges that belong to one face only, in the bodies `body_keys`.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart) {
    /// let is_solid = part.open_edge_keys(&[]).is_ok_and(|edges| edges.is_empty());
    /// # }
    /// ```
    pub fn open_edge_keys(&self, body_keys: &[String]) -> Result<Vec<String>, DomainError> {
        let mut keys = Vec::new();
        for body in self.bodies_with_keys(body_keys)? {
            let open = self.open_edges_of(body);
            keys.extend(open.map_err(|cause| eval_err("open edges", cause))?);
        }
        Ok(keys)
    }

    fn open_edges_of(&self, body: &NamedSolid) -> Result<Vec<String>, String> {
        let (scope, document) = (self.scope(), self.document_guid());
        let free = free_edges(body.native_shape(scope, document)?)?;
        let mut keys = Vec::new();
        for key in body.edge_keys_in_body_order(scope, document)? {
            let edge = body.native_edge(scope, document, &key)?;
            if free.iter().any(|it| it.is_same(edge)) {
                keys.push(hex_key(&key));
            }
        }
        Ok(keys)
    }
}
