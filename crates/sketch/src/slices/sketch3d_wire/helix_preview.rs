// SPDX-License-Identifier: GPL-2.0-only
//! The curve and the axis of a helix before the sketch has it (#4430).

use super::{Error, helix_entity, helix_shape};
use crate::{sketch::SketchEntityId, spatial_sketch::SpatialSketch};
use oblikovati_api::wire::AddSketch3DEntityArgs;
use oblikovati_parameters::ParameterSheet;

/// Enough for a smooth curve in the picture of an open command.
const STEPS_PER_TURN: usize = 48;

impl SpatialSketch {
    /// The curve and the axis that `sketch3d.addEntity` makes for a helix, in centimeters. The
    /// same code makes the finished helix, thus the preview is at its place.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::AddSketch3DEntityArgs;
    /// use oblikovati_sketch::Sketch3D;
    /// let request = AddSketch3DEntityArgs {
    ///     // The start of the axis, and the side on which the curve starts.
    ///     points: Some(vec![Some(vec![0.0; 3]), Some(vec![1.0, 0.0, 0.0])]),
    ///     radius: "5 mm".into(),
    ///     pitch: "10 mm".into(),
    ///     revolutions: 1.0,
    ///     ..Default::default()
    /// };
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let [curve, axis] = Sketch3D::helix_preview(&sheet, &request).unwrap();
    /// assert_eq!(curve[0], [0.5, 0.0, 0.0]);
    /// assert_eq!(axis, [[0.0; 3], [0.0, 0.0, 1.0]]);
    /// ```
    pub fn helix_preview(
        params: &ParameterSheet,
        request: &AddSketch3DEntityArgs,
    ) -> Result<[Vec<[f64; 3]>; 2], oblikovati_api::Error> {
        let shape = helix_shape(params, request)?;
        let helix = helix_entity(SketchEntityId(0), &shape, request);
        let curve = helix.sample_points(STEPS_PER_TURN).map_err(Error)?;
        Ok([curve, vec![helix.axis_start, helix.axis_end]])
    }
}

#[cfg(test)]
#[path = "helix_preview_tests.rs"]
mod tests;
