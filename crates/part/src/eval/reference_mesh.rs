// SPDX-License-Identifier: GPL-2.0-only
//! The display mesh of one named body or face, for graphics that show a part of the model (#4389).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    kernel::body_queries::hex_key,
    kernel::{DisplayDetail, NamedFaceMesh, NamedSolid, PrismMeshOptions},
};
use oblikovati_foundation::DomainError;

impl PrismMeshOptions {
    /// The limits of the view. A map on a surface needs the same triangles as the view.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_part::PrismMeshOptions::DISPLAY.chord_error < 0.1);
    /// ```
    pub const DISPLAY: Self = Self {
        chord_error: 0.05,   // tol:tessellation display linear chord deflection
        angular_error: 0.25, // tol:tessellation display angular deflection in radians
    };
}

impl EvaluatedPart {
    /// The face meshes of the body or of the face with the hexadecimal reference `key`. The answer
    /// is `None` when no live body has that name.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PrismMeshOptions};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let options = PrismMeshOptions { chord_error: 0.05, angular_error: 0.25 };
    /// assert!(evaluated.reference_mesh("00", options).unwrap().is_none());
    /// ```
    pub fn reference_mesh(
        &self,
        key: &str,
        detail: impl Into<DisplayDetail>,
    ) -> Result<Option<Vec<NamedFaceMesh>>, DomainError> {
        let detail = detail.into();
        for body in self.evaluation().ordered_bodies() {
            let is_body = self.has_body_key(body, key)?;
            if !is_body && !self.has_face_key(body, key)? {
                continue;
            }
            let meshes = body.named_face_meshes(self.scope(), self.document_guid(), detail);
            let mut meshes = meshes.map_err(|cause| eval_err("reference_mesh", cause))?;
            meshes.retain(|face| is_body || hex_key(&face.key) == key);
            return Ok(Some(meshes));
        }
        Ok(None)
    }

    fn has_body_key(&self, body: &NamedSolid, key: &str) -> Result<bool, DomainError> {
        let own = body.body_reference_key(self.scope(), self.document_guid());
        let own = own.map_err(|cause| eval_err("body_reference_key", cause))?;
        Ok(hex_key(own) == key)
    }

    fn has_face_key(&self, body: &NamedSolid, key: &str) -> Result<bool, DomainError> {
        let faces = body.face_reference_keys(self.scope(), self.document_guid());
        let faces = faces.map_err(|cause| eval_err("face_reference_keys", cause))?;
        Ok(faces.iter().any(|face| hex_key(face) == key))
    }
}
