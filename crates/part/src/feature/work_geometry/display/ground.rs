// SPDX-License-Identifier: GPL-2.0-only
//! The place that a grounded work plane keeps when its sources change (#4432, #1851).
use super::*;
use crate::{
    feature::FeatureSequenceError,
    sketch::{SketchPlaneOptions, SketchPlaneRecipe},
};

/// A frame before the flip of the normal, thus a grounded plane can still be flipped.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GroundedFrame {
    frame: SketchPlaneRecipe,
    options: SketchPlaneOptions,
}

impl GroundedFrame {
    fn of(plane: SketchPlane) -> Self {
        Self {
            frame: plane.recipe(),
            options: plane.options(),
        }
    }

    fn plane(self) -> Result<SketchPlane, WorkGeometryError> {
        SketchPlane::from_recipe(self.frame, self.options).map_err(WorkGeometryError::Frame)
    }

    pub(super) fn validate(self) -> Result<(), WorkGeometryError> {
        self.plane().map(|_| ())
    }
}

pub(super) fn same_recipe(left: Option<GroundedFrame>, right: Option<GroundedFrame>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => match (left.plane(), right.plane()) {
            (Ok(left), Ok(right)) => left.same_recipe(right),
            _ => false,
        },
        _ => false,
    }
}

impl WorkPlaneDisplaySettings {
    /// True when the plane stays in its place although a source changes or is lost.
    pub(crate) fn holds_frame(&self) -> bool {
        self.place().is_some()
    }

    fn place(&self) -> Option<GroundedFrame> {
        self.frame.filter(|_| self.grounded)
    }
}

impl AuthoredFeature<WorkGeometryDefinition> {
    /// The place of a grounded plane, or the place that `by_sources` finds.
    pub(crate) fn grounded_or(
        &self,
        by_sources: impl FnOnce() -> Result<SketchPlane, WorkGeometryError>,
    ) -> Result<SketchPlane, WorkGeometryError> {
        let place = self.plane_display.place();
        place.map_or_else(by_sources, GroundedFrame::plane)
    }

    /// The definition to evaluate: a grounded plane is a fixed plane.
    pub(crate) fn placed_definition(&self) -> Result<WorkGeometryDefinition, WorkGeometryError> {
        match self.plane_display.place() {
            Some(place) => place.plane().map(WorkGeometryDefinition::Fixed),
            None => Ok(self.definition.clone()),
        }
    }
}

impl FeatureSequence<WorkGeometryDefinition> {
    /// A grounded plane goes to the place of its new inputs, and stays there after that.
    pub(crate) fn release_grounded_plane(
        &mut self,
        id: FeatureId,
    ) -> Result<(), FeatureSequenceError> {
        let index = self.position(id)?;
        if self.features[index].plane_display.holds_frame() {
            std::sync::Arc::make_mut(&mut self.features)[index]
                .plane_display
                .frame = None;
        }
        Ok(())
    }

    /// Keep the evaluated place of each plane that is grounded and has no place yet.
    ///
    /// Example: `features.hold_grounded_planes(|id| evaluation.plane(id).ok())`
    pub(crate) fn hold_grounded_planes(
        &mut self,
        evaluated: impl Fn(FeatureId) -> Option<SketchPlane>,
    ) {
        for index in 0..self.features.len() {
            let feature = &self.features[index];
            if !feature.plane_display.grounded || feature.plane_display.holds_frame() {
                continue;
            }
            let plane = evaluated(feature.id());
            let authored = match feature.is_normal_flipped() {
                true => plane.and_then(|plane| plane.flipped_normal().ok()),
                false => plane,
            };
            if let Some(plane) = authored {
                let features = std::sync::Arc::make_mut(&mut self.features);
                features[index].plane_display.frame = Some(GroundedFrame::of(plane));
            }
        }
    }
}
