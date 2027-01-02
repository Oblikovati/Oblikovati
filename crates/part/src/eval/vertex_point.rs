// SPDX-License-Identifier: GPL-2.0-only
//! The position of a vertex that a reference key names.

use super::EvaluatedPart;
use crate::kernel::body_queries::hex_key;

impl EvaluatedPart {
    /// The position of the vertex with this key, in centimeters. The key is as in
    /// [`Self::pick_vertex`]; `None` tells that no body has the vertex now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.vertex_point("00"), None);
    /// ```
    pub fn vertex_point(&self, key: &str) -> Option<[f64; 3]> {
        let (scope, guid) = (self.scope(), self.document_guid());
        self.evaluation().ordered_bodies().find_map(|body| {
            let keys = body.subentity_reference_keys(scope, guid).ok()?;
            let named = keys.iter().find(|named| hex_key(named) == key)?;
            body.subentity_point(scope, guid, named).ok()
        })
    }
}
