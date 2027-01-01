// SPDX-License-Identifier: GPL-2.0-only
//! The direction of a curve that Reverse Curve shows (#4405).
use crate::{
    eval::EvaluatedPart, feature::surfacing_feature::edge_nurbs, kernel::body_queries::hex_key,
    surfacing::NurbsCurve3D,
};

impl EvaluatedPart {
    /// The middle of an edge in cm, and the unit direction in which its parameter goes there.
    /// `None` when the part has no such edge.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.edge_direction("00"), None);
    /// ```
    pub fn edge_direction(&self, edge: &str) -> Option<[[f64; 3]; 2]> {
        let (scope, document) = (self.scope(), self.document_guid());
        let mut bodies = self.evaluation().ordered_body_slots();
        let curve = bodies.find_map(|(_, body)| {
            let keys = body.edge_reference_keys(scope, document).ok()?;
            let is_here = keys.iter().any(|key| hex_key(key) == edge);
            is_here
                .then(|| edge_nurbs(body, (scope, document), edge))
                .flatten()
        });
        middle_of(&curve?)
    }
}

fn middle_of(curve: &NurbsCurve3D) -> Option<[[f64; 3]; 2]> {
    let (start, end) = curve.domain();
    let middle = 0.5 * (start + end);
    Some([curve.eval(middle), curve.unit_tangent(middle)?])
}

#[cfg(test)]
#[path = "curve_direction_tests.rs"]
mod tests;
