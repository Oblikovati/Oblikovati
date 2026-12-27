// SPDX-License-Identifier: GPL-2.0-only
//! The plane of a drawing view and its kernel axis.
use martensite_tkmath::gp::{Axis2, Direction3, Point3};

/// A right-handed view frame in model units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingProjectionFrame {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub x_direction: [f64; 3],
}

pub(super) fn projection_axis(frame: DrawingProjectionFrame) -> Result<Axis2, String> {
    if frame
        .origin
        .iter()
        .chain(&frame.normal)
        .chain(&frame.x_direction)
        .any(|value| !value.is_finite())
    {
        return Err(format!(
            "drawing frame {frame:?}: expected finite coordinates"
        ));
    }
    let direction = |values: [f64; 3]| {
        Direction3::new(values[0], values[1], values[2]).map_err(|cause| cause.to_string())
    };
    Axis2::with_x_direction(
        Point3::new(frame.origin[0], frame.origin[1], frame.origin[2]),
        direction(frame.normal)?,
        direction(frame.x_direction)?,
    )
    .map_err(|cause| {
        format!("drawing frame {frame:?}: expected independent normal and x direction: {cause}")
    })
}
