// SPDX-License-Identifier: GPL-2.0-only
//! Pick the visible surface point of an [`EvaluatedPart`] under a view line.
use super::evaluated::{EvaluatedPart, eval_err};
use crate::kernel::NamedSurfaceHit;
use oblikovati_foundation::DomainError;

/// The surface point that the user sees, with the reference keys of its body and face.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfacePick {
    pub body_key: Vec<u8>,
    pub hit: NamedSurfaceHit,
}

impl SurfacePick {
    /// Give the body and face keys as `body.list` and `model.referenceKeys` spell them.
    /// Example: `let [body_key, face_key] = pick.wire_keys();`.
    pub fn wire_keys(&self) -> [String; 2] {
        [&self.body_key, &self.hit.face_key].map(|key| crate::kernel::body_queries::hex_key(key))
    }
}

/// One visible part of the view line, from `enter` to `leave`. `capped` means that a cap closes
/// each solid body at `enter`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisibleSpan {
    pub enter: f64,
    pub leave: f64,
    pub capped: bool,
}

impl EvaluatedPart {
    /// Return the nearest surface point on `line` (point, direction) inside `spans`, which are in
    /// view order. A section cap that covers the model gives `None`: a cap has no model face.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, VisibleSpan};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let span = VisibleSpan { enter: 0.0, leave: 100.0, capped: false };
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(evaluated.pick_surface(line, &[span]).unwrap().is_none());
    /// ```
    pub fn pick_surface(
        &self,
        line: [[f64; 3]; 2],
        spans: &[VisibleSpan],
    ) -> Result<Option<SurfacePick>, DomainError> {
        for span in spans {
            let hits = self.surface_hits(line, span)?;
            let covered = |(is_solid, pick): &(bool, SurfacePick)| {
                span.capped && *is_solid && leaves_body(&pick.hit, line[1])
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
        line: [[f64; 3]; 2],
        span: &VisibleSpan,
    ) -> Result<Vec<(bool, SurfacePick)>, DomainError> {
        let (scope, document) = (self.scope(), self.document_guid());
        let mut hits = Vec::new();
        for body in self.evaluation().ordered_bodies() {
            let hit = body
                .surface_hit_on_line(scope, document, line, [span.enter, span.leave])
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
