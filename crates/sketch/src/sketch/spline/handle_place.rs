// SPDX-License-Identifier: GPL-2.0-only
//! The end point that a handle gets before the user moves it (#4430).
use super::{SketchSplineHandle2D, SketchSplineHandleMode};
use crate::kernel::planar_curve::sketch::natural_fit_tangent;
use crate::sketch::{Sketch2D, SketchEntityId, SketchError};

impl Sketch2D {
    /// Activate a handle on `(parent, fit_index)` with the owned defining point `end_id`. The
    /// handle has the direction of the curve, thus the curve keeps its shape.
    /// Example: `sketch.activate_spline_handle_at(parent, 1, end)?`.
    pub fn activate_spline_handle_at(
        &mut self,
        parent: SketchEntityId,
        fit_index: usize,
        end_id: SketchEntityId,
    ) -> Result<(), SketchError> {
        let end = self.natural_handle_end(parent, fit_index)?;
        let mut candidate = self.clone();
        candidate.add_defining_point(end_id, end)?;
        candidate.add_spline_handle(SketchSplineHandle2D::new(parent, fit_index, end_id)?)?;
        *self = candidate;
        Ok(())
    }

    /// Put an active handle back to the direction of the free curve, with the Curvature mode.
    /// Example: `sketch.reset_spline_handle(parent, 1)?`.
    pub fn reset_spline_handle(
        &mut self,
        parent: SketchEntityId,
        fit_index: usize,
    ) -> Result<(), SketchError> {
        let handle = self.spline_handle(parent, fit_index)?;
        let end = self.natural_handle_end(parent, fit_index)?;
        self.set_position(handle.end(), end)?;
        self.set_spline_handle_mode(parent, fit_index, SketchSplineHandleMode::Curvature)?;
        Ok(())
    }

    pub(super) fn natural_handle_end(
        &self,
        parent: SketchEntityId,
        fit_index: usize,
    ) -> Result<[f64; 2], SketchError> {
        let spline = self.spline(parent)?;
        let points: Vec<[f64; 2]> = spline
            .points()
            .iter()
            .map(|id| self.point(*id).map(|point| point.position))
            .collect::<Result<_, _>>()?;
        let tangent = natural_fit_tangent(&points, spline.closed(), fit_index, spline.kind())
            .map_err(SketchError::Definition)?;
        let reach = neutral_reach(&points, spline.closed(), fit_index);
        Ok(end_along(points[fit_index], tangent, reach))
    }
}

/// The length of a handle that keeps the size of the derivative: a third of the distance between
/// the neighbors, as the fit measures the weight of a handle.
fn neutral_reach(points: &[[f64; 2]], closed: bool, index: usize) -> f64 {
    let last = points.len() - 1;
    let before = match index {
        0 if closed => last,
        _ => index.saturating_sub(1),
    };
    let after = match index {
        _ if index < last => index + 1,
        _ if closed => 0,
        _ => last,
    };
    let ([ax, ay], [bx, by]) = (points[before], points[after]);
    (bx - ax).hypot(by - ay) / 3.0
}

fn end_along([x, y]: [f64; 2], [dx, dy]: [f64; 2], reach: f64) -> [f64; 2] {
    let size = dx.hypot(dy);
    // The two neighbors can be one position; then each length keeps the derivative.
    let share = if reach > 0.0 { reach / size } else { 1.0 };
    if size > 0.0 {
        [x + dx * share, y + dy * share]
    } else {
        [x, y]
    }
}

#[cfg(test)]
#[path = "handle_place_tests.rs"]
mod tests;
