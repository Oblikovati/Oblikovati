// SPDX-License-Identifier: GPL-2.0-only
//! Common volume of the solid bodies of two placed parts, for assembly interference analysis.

use super::evaluated::{EvaluatedPart, eval_err};
use crate::kernel::{
    overlap::{SolidOverlap, common_volume, placed},
    prism::named::bounds::shape_least_side,
};
use martensite_tkbrep::topods::Shape;
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// Return each volume that a solid body of this part at `pose` has in common with a solid
    /// body of `other` at `other_pose`. The poses are row-major rigid matrices in cm.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let identity = std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 });
    /// assert!(part.solid_overlaps(&identity, &part, &identity).unwrap().is_empty());
    /// ```
    pub fn solid_overlaps(
        &self,
        pose: &[f64; 16],
        other: &Self,
        other_pose: &[f64; 16],
    ) -> Result<Vec<SolidOverlap>, DomainError> {
        let mine = self.placed_solids(pose)?;
        let theirs = other.placed_solids(other_pose)?;
        let pairs = mine.iter().flat_map(|a| theirs.iter().map(move |b| (a, b)));
        pairs
            .filter_map(|(a, b)| common_volume(a, b).transpose())
            .collect::<Result<_, _>>()
            .map_err(|cause| eval_err("solid_overlaps", cause))
    }

    /// The shortest side (cm) of the boxes around the solid bodies, or none for a part without a
    /// solid. A motion with steps of this length does not go through the part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert_eq!(part.least_solid_side().unwrap(), None);
    /// ```
    pub fn least_solid_side(&self) -> Result<Option<f64>, DomainError> {
        let bodies = self.evaluation().ordered_bodies();
        let mut least: Option<f64> = None;
        for body in bodies.filter(|body| !body.is_surface()) {
            let shape = body
                .native_shape(self.scope(), self.document_guid())
                .map_err(|cause| eval_err("least_solid_side body", cause))?;
            let side =
                shape_least_side(shape).map_err(|cause| eval_err("least_solid_side", cause))?;
            least = Some(least.map_or(side, |other| other.min(side)));
        }
        Ok(least)
    }

    pub(super) fn placed_solids(&self, pose: &[f64; 16]) -> Result<Vec<Shape>, DomainError> {
        let bodies = self.evaluation().ordered_bodies();
        bodies
            .filter(|body| !body.is_surface())
            .map(|body| {
                let shape = body
                    .native_shape(self.scope(), self.document_guid())
                    .map_err(|cause| eval_err("solid_overlaps body", cause))?;
                placed(shape, pose).map_err(|cause| eval_err("solid_overlaps", cause))
            })
            .collect()
    }
}
