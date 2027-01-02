// SPDX-License-Identifier: GPL-2.0-only
//! The work axis that a surfacing feature follows (#4405).
use super::{SurfacingFeatureDefinition, SurfacingOperation};
use crate::{
    feature::{
        FeatureId,
        work_axis::{WorkAxisLine, WorkAxisReference},
    },
    history::DocumentSnapshot,
};

impl SurfacingFeatureDefinition {
    /// The work axis of a surface of revolution, or the one that a projection has selected.
    ///
    /// # Example
    /// ```ignore
    /// let axis = definition.followed_axis();
    /// ```
    pub(crate) fn followed_axis(&self) -> Option<FeatureId> {
        if let SurfacingOperation::Revolve { axis_feature, .. } = self.operation() {
            return *axis_feature;
        }
        match self.curve_projection()?.picked? {
            WorkAxisReference::Feature(axis) => Some(axis),
            _ => None,
        }
    }
}

/// Put the current place of the followed axis into a surface of revolution.
pub(super) fn refresh_axis(
    op: &mut SurfacingOperation,
    part: &DocumentSnapshot,
) -> Result<(), String> {
    if let SurfacingOperation::Revolve {
        axis_feature: Some(axis),
        axis_origin,
        axis_dir,
        ..
    } = op
    {
        let line = current_line(*axis, part)?;
        (*axis_origin, *axis_dir) = (line.origin(), line.direction());
    }
    Ok(())
}

/// The replay knows each axis, also one on a body. Outside of it, the datums give the line.
fn current_line(axis: FeatureId, part: &DocumentSnapshot) -> Result<WorkAxisLine, String> {
    if let Some(line) = part.live_inputs.axis(axis) {
        return Ok(line);
    }
    let datums = part.work_geometry.evaluate_work_geometry(&part.parameters);
    let datums = datums.map_err(|cause| format!("work axis {axis:?}: {cause}"))?;
    let line = datums.axis(axis);
    line.map_err(|cause| format!("work axis {axis:?}: {cause}"))
}

#[cfg(test)]
#[path = "followed_axis_tests.rs"]
mod tests;
