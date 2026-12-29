// SPDX-License-Identifier: GPL-2.0-only
//! The tool that adds a fit point or a control vertex to a spline (#4430).
use super::tool_modify::SketchModification;
use crate::{
    kernel::planar_curve::sketch::plan_spline_insertion,
    sketch::{SketchEntityId, entity_id},
};
use oblikovati_foundation::DomainError;

impl SketchModification<'_> {
    /// Put a point into the spline at the picked position; returns the spline and the new point.
    pub(super) fn insert_spline_point(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let (spline, at) = self.picked(0)?;
        if self.sketch.spline(spline).is_err() {
            return Err(self.recipe.refused("a position on a spline"));
        }
        let plan = plan_spline_insertion(self.sketch, spline, at)
            .map_err(|cause| self.recipe.refused(&cause.to_string()))?;
        let point = entity_id(self.ids).map_err(|cause| self.recipe.refused(&cause.to_string()))?;
        self.sketch
            .insert_spline_point(spline, point, &plan)
            .map_err(|cause| self.recipe.refused(&cause.to_string()))?;
        Ok(vec![spline, point])
    }
}
