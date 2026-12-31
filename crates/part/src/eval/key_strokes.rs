// SPDX-License-Identifier: GPL-2.0-only
//! The curves in the model of an edge or a face that a reference key names. A linked projection
//! reads them after each edit, thus there is no list of all the keys of the part (#4430).

use super::EvaluatedPart;
use oblikovati_api::wire::StrokeSetResult;

/// The number of equal steps along an edge.
const EDGE_STEPS: u32 = 16;

impl EvaluatedPart {
    /// Points along the edge with this key, in centimeters. `None` tells that no body has the edge.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.edge_points("00"), None);
    /// ```
    pub fn edge_points(&self, key: &str) -> Option<Vec<[f64; 3]>> {
        let (scope, guid) = (self.scope(), self.document_guid());
        self.evaluation().ordered_bodies().find_map(|body| {
            let range = body.body_edge_geometry(scope, guid, key, false).ok()?;
            let range = range.param_range;
            let at =
                |step| range[0] + (range[1] - range[0]) * f64::from(step) / f64::from(EDGE_STEPS);
            let places: Vec<f64> = (0..=EDGE_STEPS).map(at).collect();
            let found = body
                .body_edge_evaluate(scope, guid, key, "", &places)
                .ok()?;
            Some(found.points?.as_chunks::<3>().0.to_vec())
        })
    }

    /// The border of the face with this key as polylines that are `tolerance` centimeters or less
    /// from the curves. `None` tells that no body has the face.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.face_strokes("00", 0.02).is_none());
    /// ```
    pub fn face_strokes(&self, key: &str, tolerance: f64) -> Option<StrokeSetResult> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let mut bodies = self.evaluation().ordered_bodies();
        bodies.find_map(|body| {
            body.face_calculate_strokes(scope, guid, key, tolerance)
                .ok()
        })
    }
}
