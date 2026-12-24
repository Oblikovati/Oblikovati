// SPDX-License-Identifier: GPL-2.0-only
//! The named edges of a part on a view plane, for annotations that follow the model (#4399).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::kernel::{
    DrawingProjectionFrame, NamedSolid, body_queries::hex_key, edge_projection::project_edge,
    section_cut::on_view_plane,
};
use oblikovati_foundation::{DomainError, PlanarCurve};

/// The position of a part in the list of parts, the key of an edge, and its curve.
type NamedEdge = (usize, String, PlanarCurve);
/// An edge on the view plane and its height toward the viewer.
type EdgeOnView = (f64, NamedEdge);

impl EvaluatedPart {
    /// Each named edge of placed parts, as the position of its part in `parts`, its key, and its
    /// exact curve on the plane of `frame`, in model units. The edges nearest to the viewer come first, thus the first of
    /// two edges on one line is the edge that the view shows.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart};
    /// let (normal, x_direction) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    /// let frame = DrawingProjectionFrame { origin: [0.0; 3], normal, x_direction };
    /// assert!(EvaluatedPart::named_edge_curves(&[], frame, 0.01).unwrap().is_empty());
    /// ```
    pub fn named_edge_curves(
        parts: &[(&Self, [f64; 16])],
        frame: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<Vec<NamedEdge>, DomainError> {
        let mut edges = Vec::new();
        for (index, (part, place)) in parts.iter().enumerate() {
            let of_part = part.placed_edges((index, place), frame, deflection);
            edges.extend(of_part.map_err(|cause| eval_err("named_edge_curves", cause))?);
        }
        edges.sort_by(|(a, _), (b, _)| b.total_cmp(a));
        Ok(edges.into_iter().map(|(_, edge)| edge).collect())
    }

    fn placed_edges(
        &self,
        at: (usize, &[f64; 16]),
        frame: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<Vec<EdgeOnView>, String> {
        let bodies = self.evaluation().ordered_bodies();
        let edges = bodies.map(|body| self.body_edges(body, at, frame, deflection));
        let edges: Result<Vec<_>, _> = edges.collect();
        Ok(edges?.into_iter().flatten().collect())
    }

    fn body_edges(
        &self,
        body: &NamedSolid,
        (index, place): (usize, &[f64; 16]),
        frame: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<Vec<EdgeOnView>, String> {
        let (scope, document) = (self.scope(), self.document_guid());
        let map = |point| Ok(on_view_plane(placed(place, point), frame));
        let on_view = |key: Vec<u8>| {
            let curve = project_edge(body.native_edge(scope, document, &key)?, &map, deflection)?;
            let point = placed(place, body.subentity_point(scope, document, &key)?);
            Ok((height(point, frame), (index, hex_key(&key), curve)))
        };
        let keys = body.edge_reference_keys(scope, document)?;
        keys.into_iter().map(on_view).collect()
    }
}

/// A point of a part in the space of the model.
fn placed(place: &[f64; 16], point: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| {
        let cells = &place[row * 4..row * 4 + 4];
        cells[0] * point[0] + cells[1] * point[1] + cells[2] * point[2] + cells[3]
    })
}

fn height(point: [f64; 3], frame: DrawingProjectionFrame) -> f64 {
    (0..3)
        .map(|axis| (point[axis] - frame.origin[axis]) * frame.normal[axis])
        .sum()
}
