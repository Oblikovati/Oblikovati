// SPDX-License-Identifier: GPL-2.0-only
//! A plane that the user placed in a view, and that follows nothing (#4430).

use crate::{
    feature::work_plane::WorkPlaneError,
    sketch::{SketchPlane, SketchPlaneOptions, SketchPlaneRecipe},
};

/// What gave the frame of a placed plane.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PlaneSource {
    /// Parallel to the view.
    View,
    /// Through a line that the user drew, and along the view.
    Slice,
}

/// A frame that stays as it is, and its source. Example: `PlacedPlane::new(PlaneSource::View, plane)`.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedPlane {
    source: PlaneSource,
    frame: SketchPlaneRecipe,
}

impl PlacedPlane {
    /// Keep the frame of `plane`; example: `PlacedPlane::new(PlaneSource::Slice, plane)`.
    pub fn new(source: PlaneSource, plane: SketchPlane) -> Self {
        let frame = plane.recipe();
        Self { source, frame }
    }

    /// What gave the frame; example: `placed.source()`.
    pub fn source(&self) -> PlaneSource {
        self.source
    }

    /// The checked frame; example: `placed.plane()?`.
    pub fn plane(&self) -> Result<SketchPlane, WorkPlaneError> {
        let options = SketchPlaneOptions::default();
        SketchPlane::from_recipe(self.frame, options).map_err(WorkPlaneError::Frame)
    }
}

#[cfg(test)]
#[path = "placed_tests.rs"]
mod tests;
