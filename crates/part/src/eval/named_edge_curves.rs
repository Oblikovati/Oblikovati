// SPDX-License-Identifier: GPL-2.0-only
//! The named edges of a part on a view plane, for annotations that follow the model (#4399).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::kernel::{
    DrawingProjectionFrame, NamedSolid, body_queries::hex_key, edge_projection::project_edge,
    section_cut::on_view_plane,
};
use oblikovati_foundation::{DomainError, PlanarCurve};

/// An edge on the view plane and its height toward the viewer.
type EdgeOnView = (f64, (String, PlanarCurve));

impl EvaluatedPart {
    /// Each named edge of the live bodies, as its key and its exact curve on the plane of
    /// `frame`, in model units. The edges nearest to the viewer come first, thus the first of
    /// two edges on one line is the edge that the view shows.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{DrawingProjectionFrame, PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let (normal, x_direction) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    /// let frame = DrawingProjectionFrame { origin: [0.0; 3], normal, x_direction };
    /// assert!(evaluated.named_edge_curves(frame, 0.01).unwrap().is_empty());
    /// ```
    pub fn named_edge_curves(
        &self,
        frame: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<Vec<(String, PlanarCurve)>, DomainError> {
        let mut edges = Vec::new();
        for body in self.evaluation().ordered_bodies() {
            let of_body = self.body_edges(body, frame, deflection);
            edges.extend(of_body.map_err(|cause| eval_err("named_edge_curves", cause))?);
        }
        edges.sort_by(|(a, _), (b, _)| b.total_cmp(a));
        Ok(edges.into_iter().map(|(_, edge)| edge).collect())
    }

    fn body_edges(
        &self,
        body: &NamedSolid,
        frame: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<Vec<EdgeOnView>, String> {
        let (scope, document) = (self.scope(), self.document_guid());
        let map = |point| Ok(on_view_plane(point, frame));
        let on_view = |key: Vec<u8>| {
            let curve = project_edge(body.native_edge(scope, document, &key)?, &map, deflection)?;
            let height = height(body.subentity_point(scope, document, &key)?, frame);
            Ok((height, (hex_key(&key), curve)))
        };
        let keys = body.edge_reference_keys(scope, document)?;
        keys.into_iter().map(on_view).collect()
    }
}

fn height(point: [f64; 3], frame: DrawingProjectionFrame) -> f64 {
    (0..3)
        .map(|axis| (point[axis] - frame.origin[axis]) * frame.normal[axis])
        .sum()
}
