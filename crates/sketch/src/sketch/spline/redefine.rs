// SPDX-License-Identifier: GPL-2.0-only
//! A projected spline takes the definition of its source (#4430).

use super::{SketchSpline2D, SketchSplineKind};
use crate::sketch::{Sketch2D, SketchError};

impl Sketch2D {
    /// Replace the points and the rule of the spline that has the identity of `spline`. The
    /// visibility of the control polygon stays. The result is true for a change.
    pub(crate) fn redefine_spline(
        &mut self,
        mut spline: SketchSpline2D,
        tension: u8,
    ) -> Result<bool, SketchError> {
        for point in spline.points() {
            self.point(*point)?;
        }
        spline.tension = tension;
        let owned = self.spline_mut(spline.id)?;
        spline.polygon_visible = owned.polygon_visible;
        let changed = *owned != spline;
        *owned = spline.clone();
        self.retain_usable_handles(&spline);
        Ok(changed)
    }

    /// Only an interpolation spline has handles, and each one is on a fit point.
    fn retain_usable_handles(&mut self, spline: &SketchSpline2D) {
        let is_fit = spline.kind != SketchSplineKind::Control;
        let count = spline.points.len();
        self.spline_handles
            .retain(|it| it.parent != spline.id || (is_fit && it.fit_index < count));
    }
}
