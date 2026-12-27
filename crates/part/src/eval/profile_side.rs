// SPDX-License-Identifier: GPL-2.0-only
//! On which side of a sketch profile the solids are (#4424).

use super::{
    default_part_policy,
    evaluated::{EvaluatedPart, eval_err},
};
use crate::{
    document::PartDocument,
    features::panel_input::{SelectedItem, selected_item},
    kernel::{NamedSolid, sketch_prism::sketch_region_point},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
    vec3::{norm, sub},
};
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// True when the solids are only behind the profile `item`, opposite to the normal of its
    /// sketch. A cut in the direction of the normal then removes nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.is_material_behind(&part, "sketch:1/profile/0").is_err());
    /// ```
    pub fn is_material_behind(&self, part: &PartDocument, item: &str) -> Result<bool, DomainError> {
        let (sketch, index) = match selected_item(part, self, item)? {
            SelectedItem::Profile(sketch, index) => (sketch, index),
            SelectedItem::Sketch(sketch) => (sketch, 0),
            _ => return Err(eval_err(format!("item {item:?}"), "a profile of a sketch")),
        };
        let snapshot = part.to_eval_snapshot();
        let datums = self.evaluation().datum_evaluation();
        let solved = snapshot.require_converged_resolved_sketch_with_datums(sketch, &datums);
        let solved = solved.map_err(|cause| eval_err(format!("item {item:?}"), cause))?;
        let place = sketch_region_point(solved, default_part_policy(), index);
        let [point, normal] = place.map_err(|cause| eval_err(format!("item {item:?}"), cause))?;
        let reaches = |side: f64| self.reaches_solid(point, normal.map(|axis| axis * side));
        Ok(!reaches(1.0)? && reaches(-1.0)?)
    }

    /// True when the part has a solid; surfaces do not count.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(!evaluated.has_solid());
    /// ```
    pub fn has_solid(&self) -> bool {
        let mut bodies = self.evaluation().ordered_bodies();
        bodies.any(|body| !body.is_surface())
    }

    /// True when a solid is in this direction from the point.
    fn reaches_solid(&self, point: [f64; 3], direction: [f64; 3]) -> Result<bool, DomainError> {
        let bodies = self.evaluation().ordered_bodies();
        for body in bodies.filter(|body| !body.is_surface()) {
            let reach = self.outer_reach(body, point, direction);
            let reach = reach.map_err(|cause| eval_err("side of a profile", cause))?;
            if reach.is_some_and(|reach| reach > GEOMETRIC_COINCIDENCE_TOL) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The distance from the point to the last surface of the body in this direction. The view
    /// line comes from the outside, because a face that touches the point hides its other half:
    /// for example the cylinder below a sketch on a tangent plane.
    fn outer_reach(
        &self,
        body: &NamedSolid,
        point: [f64; 3],
        direction: [f64; 3],
    ) -> Result<Option<f64>, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let bounds = body.bounding_box(scope, guid)?;
        let corner = std::array::from_fn(|axis| bounds[axis]);
        let outside = norm(sub(corner, point)) + body.bounding_diagonal(scope, guid)?;
        let start = std::array::from_fn(|axis| point[axis] + direction[axis] * outside);
        let back = direction.map(|axis| -axis);
        let hits = body.face_hits_on_line(scope, guid, [start, back])?;
        Ok(hits.first().map(|(_, distance)| outside - distance))
    }
}
