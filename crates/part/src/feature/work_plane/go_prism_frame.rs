// SPDX-License-Identifier: GPL-2.0-only
//! Preserve Go's analytic extrusion-face frame convention during migration.
use super::WorkPlaneError;
use crate::sketch::SketchPlane;

pub(super) fn go_prism_frame(native: SketchPlane) -> Result<SketchPlane, WorkPlaneError> {
    let normal = native.normal();
    // Go geom.axisFrame chooses this seed at aa8297d1 (#3882).
    let seed = if normal[0].abs() > 0.9 {
        [0., 1., 0.]
    } else {
        [1., 0., 0.]
    };
    let x_axis = cross(normal, seed);
    let y_axis = cross(normal, x_axis);
    SketchPlane::from_directions(native.recipe().origin, x_axis, y_axis, native.options())
        .map_err(WorkPlaneError::Frame)
}

use crate::vec3::cross;

#[cfg(test)]
#[path = "go_prism_frame_tests.rs"]
mod tests;
