// SPDX-License-Identifier: GPL-2.0-only
//! Picks of the points of the keypoint curves in the view (#4405).

use super::{EvaluatedPart, item_pick::Sight};
use crate::{
    PartDocument, features::panel_input::point_text, tolerances::SPATIAL_CLOSURE_TOL_CM, vec3::dist,
};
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

    /// All different points under a view line, the nearest one first. The arguments are as in
    /// [`Self::pick_item`], and each item is as from [`Self::pick_point_or_keypoint`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let points = evaluated.points_at(&part, line, &[([0.0, 100.0], false)], [0.1, 0.0]);
    /// assert!(points.unwrap().is_empty());
    /// ```
    pub fn points_at(
        &self,
        part: &PartDocument,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Vec<String>, DomainError> {
        let sight = Sight::new(part, line, spans, aperture);
        let mut points = self.candidate_pick_points(&sight)?;
        points.extend(self.visible_keypoints(part));
        let mut seen = Vec::new();
        for point in different_points_near(&sight, points) {
            if self.is_seen(&sight, point)? {
                seen.push(point_text(point));
            }
        }
        Ok(seen)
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

/// The points inside the radius of the pick, each place one time and the nearest one first.
fn different_points_near(sight: &Sight<'_>, points: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
    let measured = points.into_iter().filter_map(|point| {
        let (reach, distance) = sight.measure(point);
        (distance <= sight.radius(reach)).then_some((distance, point))
    });
    let mut near: Vec<_> = measured.collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut found: Vec<[f64; 3]> = Vec::new();
    for (_, point) in near {
        if !found
            .iter()
            .any(|known| dist(*known, point) <= SPATIAL_CLOSURE_TOL_CM)
        {
            found.push(point);
        }
    }
    found
}
