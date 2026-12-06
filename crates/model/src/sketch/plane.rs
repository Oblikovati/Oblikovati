// SPDX-License-Identifier: GPL-2.0-only
//! Strangler delegation to `oblikovati-sketch` for `SketchPlane` and frame orientation types.

use super::SketchError;
pub use oblikovati_sketch::{
    SketchFrameAlignment, SketchFrameAxis, SketchPlane, SketchPlaneOptions, SketchPlaneRecipe,
};

pub(crate) fn normalize_direction(direction: [f64; 3]) -> Result<[f64; 3], SketchError> {
    SketchPlane::normalize_direction(direction).map_err(Into::into)
}

pub(crate) fn point_difference(first: [f64; 3], second: [f64; 3]) -> [f64; 3] {
    SketchPlane::point_difference(first, second)
}

pub(crate) fn require_unit(axis: [f64; 3], tolerance: f64) -> Result<(), SketchError> {
    SketchPlane::require_unit(axis, tolerance).map_err(Into::into)
}
