// SPDX-License-Identifier: GPL-2.0-only
//! The curve that lies on a picked curve (#4430).

use crate::{
    kernel::SketchKernelService,
    sketch::{Sketch2D, SketchEntityId},
};
use oblikovati_foundation::LENGTH_TOLERANCE_CM;

impl SketchKernelService {
    /// A curve at the same distance from `point` as the curve `picked`, which is not in `taken`,
    /// with its nearest position. Collinear lines can lie on each other, and rounding then decides
    /// which one is nearest.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchKernelService};
    /// let place = ([0.0; 2], 0.1);
    /// let other = SketchKernelService::overlapping_curve(&Sketch2D::default(), place, (4, &[4]));
    /// assert!(other.is_none());
    /// ```
    pub fn overlapping_curve(
        sketch: &Sketch2D,
        (point, radius): ([f64; 2], f64),
        (picked, taken): (u64, &[u64]),
    ) -> Option<(u64, [f64; 2])> {
        let near = Self::pick_all_near(sketch, point, radius);
        let own = near
            .iter()
            .find(|found| found.entity == SketchEntityId(picked))?;
        let other = near.iter().find(|found| {
            let is_new = found.curve.is_some() && !taken.contains(&found.entity.0);
            is_new && (found.distance - own.distance).abs() <= LENGTH_TOLERANCE_CM
        });
        other.map(|found| (found.entity.0, found.position))
    }
}
