// SPDX-License-Identifier: GPL-2.0-only
//! The exact outline of a body for a 3D sketch, and the numbers of faces, edges, and vertices that
//! a 3D sketch request can use as short names (#4397).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    kernel::{
        body_outline::body_outline,
        body_queries::face_curves::{EdgeCurve, joined_edge_paths},
    },
    tolerances::DIRECTION_TOL,
};
use oblikovati_foundation::{DatumFeatureId, DomainError, ReferenceEnvelope, Vec3};

const VERTEX_KIND: u32 = 3;

impl EvaluatedPart {
    /// The outline of one body of [`Self::live_body_slots`] that shows its front to `direction`.
    /// Each curve is as in [`Self::edge_path`]; the parts of one circle are one curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let outline = evaluated.body_outline((DatumFeatureId(1), 0), [0.0, 0.0, 1.0]);
    /// assert!(outline.is_err(), "the part has no body");
    /// ```
    pub fn body_outline(
        &self,
        slot: (DatumFeatureId, u32),
        direction: [f64; 3],
    ) -> Result<Vec<EdgeCurve>, DomainError> {
        let refused = |cause: String| eval_err("body outline", cause);
        let length = Vec3::norm_sq(direction).sqrt();
        if !length.is_finite() || length <= DIRECTION_TOL {
            let expected = "expected a finite view direction that is not zero";
            return Err(refused(format!("direction {direction:?}: {expected}")));
        }
        let body = self.body_at(slot)?;
        let shape = body.native_shape(self.scope(), self.document_guid());
        let toward = direction.map(|part| part / length);
        let edges = body_outline(shape.map_err(refused)?, toward).map_err(refused)?;
        joined_edge_paths(&edges).map_err(refused)
    }

    /// The reference keys of the faces of one body of [`Self::live_body_slots`]. The short name
    /// `face:<number>` counts through these lists of all bodies.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.body_face_keys((DatumFeatureId(1), 0)).is_err(), "the part has no body");
    /// ```
    pub fn body_face_keys(&self, slot: (DatumFeatureId, u32)) -> Result<Vec<Vec<u8>>, DomainError> {
        let body = self.body_at(slot)?;
        let keys = body.face_reference_keys(self.scope(), self.document_guid());
        keys.map_err(|cause| eval_err("body_face_keys", cause))
    }

    /// The reference key of the edge `number` in the edges of all bodies, in the order of
    /// `model.referenceKeys`; `None` after the last edge.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.numbered_edge(0).unwrap().is_none(), "the part has no body");
    /// ```
    pub fn numbered_edge(&self, number: usize) -> Result<Option<Vec<u8>>, DomainError> {
        let (scope, document) = (self.scope(), self.document_guid());
        let mut left = number;
        for body in self.evaluation().ordered_bodies() {
            let keys = body.edge_keys_in_body_order(scope, document);
            let keys = keys.map_err(|cause| eval_err("numbered_edge", cause))?;
            match left.checked_sub(keys.len()) {
                Some(after) => left = after,
                None => return Ok(keys.into_iter().nth(left)),
            }
        }
        Ok(None)
    }

    /// The position of the vertex `number` in the vertices of all bodies; `None` after the last
    /// vertex.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.numbered_vertex(0).unwrap().is_none(), "the part has no body");
    /// ```
    pub fn numbered_vertex(&self, number: usize) -> Result<Option<[f64; 3]>, DomainError> {
        let (scope, document) = (self.scope(), self.document_guid());
        let refused = |cause: String| eval_err("numbered_vertex", cause);
        let mut left = number;
        for body in self.evaluation().ordered_bodies() {
            let keys = self.vertex_keys_for_body(body).map_err(refused)?;
            match left.checked_sub(keys.len()) {
                Some(after) => left = after,
                None => {
                    let at = body.subentity_point(scope, document, &keys[left]);
                    return at.map(Some).map_err(refused);
                }
            }
        }
        Ok(None)
    }

    fn vertex_keys_for_body(
        &self,
        body: &crate::kernel::NamedSolid,
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut keys = body.subentity_reference_keys(self.scope(), self.document_guid())?;
        keys.retain(|key| {
            ReferenceEnvelope::decode(key).is_ok_and(|name| name.kind == VERTEX_KIND)
        });
        Ok(keys)
    }
}
