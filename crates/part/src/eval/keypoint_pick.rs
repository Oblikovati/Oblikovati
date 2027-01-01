// SPDX-License-Identifier: GPL-2.0-only
//! Picks of the points of the keypoint curves in the view (#4405).

use super::{EvaluatedPart, item_pick::Sight};
use crate::PartDocument;
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// The nearest point under a view line, with the center, the middle, and the quarters of the
    /// visible keypoint curves. It is for a tool that asks for a point, because a plain click there
    /// selects the curve. The arguments are as in [`Self::pick_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let point = evaluated.pick_point_or_keypoint(&part, line, &[([0.0, 100.0], false)], [0.1, 0.0]);
    /// assert_eq!(point.unwrap(), None);
    /// ```
    pub fn pick_point_or_keypoint(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<String>, DomainError> {
        let points = self.visible_keypoints(part).collect();
        self.point_item_or(&Sight::new(part, line, spans, aperture), points)
    }

    /// The center, the middle, and the quarters of each visible keypoint curve.
    fn visible_keypoints<'a>(
        &'a self,
        part: &'a PartDocument,
    ) -> impl Iterator<Item = [f64; 3]> + 'a {
        let slots = self.evaluation().ordered_body_slots();
        let shown = slots.filter(|(_, body)| self.is_shown(part, body));
        shown.flat_map(|((feature, _), _)| part.curve_keypoints(feature))
    }
}
