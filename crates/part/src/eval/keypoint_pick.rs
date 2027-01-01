// SPDX-License-Identifier: GPL-2.0-only
//! Picks of the points of the keypoint curves in the view (#4405).

use super::{EvaluatedPart, item_pick::Sight};
use crate::PartDocument;
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// The center, the middle, or a quarter of a visible keypoint curve under a view line. Only a
    /// tool that asks for a point takes them, because a plain click there selects the curve. The
    /// arguments are as in [`Self::pick_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let point = evaluated.pick_keypoint(&part, line, &[([0.0, 100.0], false)], [0.1, 0.0]);
    /// assert_eq!(point.unwrap(), None);
    /// ```
    pub fn pick_keypoint(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<String>, DomainError> {
        let points = self.visible_keypoints(part).collect();
        let sight = Sight::new(part, line, spans, aperture);
        let nearest = self.nearest_seen_point(&sight, points)?;
        Ok(nearest.map(crate::features::panel_input::point_text))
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
