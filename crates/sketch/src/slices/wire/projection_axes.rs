// SPDX-License-Identifier: GPL-2.0-only
//! Projection of the origin axes onto the plane of a sketch (#4430).

use super::{SketchWireContext, projection_curves::insert_line_or_point};
use crate::sketch::{Sketch2D, SketchPlane};
use oblikovati_api::Error;
use oblikovati_foundation::WorkAxisReference;

/// An axis has no ends. Its projection is a line with this length on each side of the origin, in
/// centimeters.
const HALF_LENGTH_CM: f64 = 5.0;

/// The axis of a reference such as `origin/axis/z` or `Z Axis`.
pub(super) fn origin_axis(reference: &str) -> Option<WorkAxisReference> {
    match reference.to_ascii_lowercase().as_str() {
        "origin/axis/x" | "x axis" => Some(WorkAxisReference::OriginX),
        "origin/axis/y" | "y axis" => Some(WorkAxisReference::OriginY),
        "origin/axis/z" | "z axis" => Some(WorkAxisReference::OriginZ),
        _ => None,
    }
}

/// Add the line of the axis; an axis at a right angle to the sketch gives a point.
pub(super) fn project_axis(
    ctx: &mut SketchWireContext<'_>,
    plane: SketchPlane,
    sketch: &mut Sketch2D,
    axis: WorkAxisReference,
) -> Result<Vec<u64>, Error> {
    let end = axis_end(axis)?;
    let on_plane = |at| {
        plane
            .to_sketch(at)
            .map_err(|cause| Error(cause.to_string()))
    };
    let ends = [on_plane(end.map(|part| -part))?, on_plane(end)?];
    insert_line_or_point(ctx, sketch, ends[0], ends[1])
}

/// The positive end of the line in model space.
fn axis_end(axis: WorkAxisReference) -> Result<[f64; 3], Error> {
    match axis {
        WorkAxisReference::OriginX => Ok([HALF_LENGTH_CM, 0.0, 0.0]),
        WorkAxisReference::OriginY => Ok([0.0, HALF_LENGTH_CM, 0.0]),
        WorkAxisReference::OriginZ => Ok([0.0, 0.0, HALF_LENGTH_CM]),
        WorkAxisReference::Feature(_) => {
            Err(Error(format!("axis {axis:?}: expected an origin axis")))
        }
    }
}

#[cfg(test)]
#[path = "projection_axes_tests.rs"]
mod tests;
