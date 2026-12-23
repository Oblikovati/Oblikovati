// SPDX-License-Identifier: GPL-2.0-only
//! Pick the visible surface point of an [`EvaluatedPart`] under a view line.
use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    document::PartDocument,
    kernel::{NamedSurfaceHit, body_queries::hex_key},
};
use oblikovati_api::wire::ViewportPickedEvent;
use oblikovati_foundation::DomainError;

/// The surface point that the user sees, with the reference keys of its body and face.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SurfacePick {
    pub body_key: Vec<u8>,
    pub hit: NamedSurfaceHit,
}

impl SurfacePick {
    /// Give the pick in wire spelling, without the ID of a pick session.
    fn into_event(self) -> ViewportPickedEvent {
        ViewportPickedEvent {
            point: self.hit.point,
            normal: self.hit.normal.unwrap_or_default(),
            uv: self.hit.uv,
            body_key: hex_key(&self.body_key),
            face_key: hex_key(&self.hit.face_key),
            ..ViewportPickedEvent::default()
        }
    }
}

/// One visible part of the view line, `([enter, leave], capped)`; `capped` means that a section cap
/// closes each solid body at `enter`.
pub(super) type VisibleSpan = ([f64; 2], bool);

impl EvaluatedPart {
    /// Return the nearest surface point on `line` (point, direction) inside `spans`, which are in
    /// view order: `([enter, leave], capped)`. A section cap that covers the model gives `None`,
    /// because a cap has no model face. The event has no pick ID.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let picked = evaluated.pick_surface(&doc, line, &[([0.0, 100.0], false)]);
    /// assert!(picked.unwrap().is_none());
    /// ```
    pub fn pick_surface(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
    ) -> Result<Option<ViewportPickedEvent>, DomainError> {
        let nearest = self.nearest_pick(part, line, spans)?;
        Ok(nearest.map(SurfacePick::into_event))
    }

    /// The plane of a face as `[origin, u axis, v axis, outward normal]`, in which the UV of
    /// [`Self::pick_surface`] is a position; `None` when no body has a planar face of that name.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(evaluated.planar_face_frame(b"no face").is_none());
    /// ```
    pub fn planar_face_frame(&self, key: &[u8]) -> Option<[[f64; 3]; 4]> {
        let (scope, document) = (self.scope(), self.document_guid());
        let mut bodies = self.evaluation().ordered_bodies();
        // A body answers with an error when the face belongs to a different body.
        let frame = bodies.find_map(|body| body.planar_face_frame(scope, document, key).ok());
        frame.flatten()
    }

    pub(super) fn nearest_pick(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        spans: &[VisibleSpan],
    ) -> Result<Option<SurfacePick>, DomainError> {
        for &(range, capped) in spans {
            let hits = self.surface_hits(part, line, range)?;
            let covered = |(is_solid, pick): &(bool, SurfacePick)| {
                capped && *is_solid && leaves_body(&pick.hit, line[1])
            };
            if hits.iter().any(covered) {
                return Ok(None);
            }
            let nearest = hits.into_iter().map(|(_, pick)| pick).min_by(|a, b| {
                let order = a.hit.distance.total_cmp(&b.hit.distance);
                order.then(a.body_key.cmp(&b.body_key))
            });
            if nearest.is_some() {
                return Ok(nearest);
            }
        }
        Ok(None)
    }

    fn surface_hits(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        range: [f64; 2],
    ) -> Result<Vec<(bool, SurfacePick)>, DomainError> {
        let (scope, document) = (self.scope(), self.document_guid());
        let mut hits = Vec::new();
        let bodies = self.evaluation().ordered_bodies();
        for body in bodies.filter(|body| self.is_shown(part, body)) {
            let hit = body
                .surface_hit_on_line(scope, document, line, range)
                .map_err(|e| eval_err("pick_surface", e))?;
            let Some(hit) = hit else { continue };
            let key = body
                .body_reference_key(scope, document)
                .map_err(|e| eval_err("body_reference_key", e))?;
            let body_key = key.to_vec();
            hits.push((!body.is_surface(), SurfacePick { body_key, hit }));
        }
        Ok(hits)
    }
}

/// True when the line goes out of the solid at `hit`, thus the span started inside it.
fn leaves_body(hit: &NamedSurfaceHit, direction: [f64; 3]) -> bool {
    let along = |n: [f64; 3]| n.iter().zip(direction).map(|(a, b)| a * b).sum::<f64>();
    hit.normal.is_some_and(|normal| along(normal) > 0.0)
}
