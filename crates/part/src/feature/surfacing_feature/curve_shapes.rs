// SPDX-License-Identifier: GPL-2.0-only
//! Curves from given points: a line, an arc, and a circle (#4395).
use crate::surfacing::{
    curves::NurbsCurve3D,
    keypoint_curves::{keypoint_arc_three_point, keypoint_circle, keypoint_line},
};
use serde::{Deserialize, Serialize};

/// The inputs of a keypoint curve, in cm.
///
/// # Example
/// ```
/// use oblikovati_part::feature::surfacing_feature::KeypointShape;
/// let line = KeypointShape::Line { start: [0.0; 3], end: [2.0, 0.0, 0.0] };
/// assert_eq!(line.curve().unwrap().control_points.len(), 2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "camelCase", deny_unknown_fields)]
pub enum KeypointShape {
    Line {
        start: [f64; 3],
        end: [f64; 3],
    },
    Arc {
        start: [f64; 3],
        middle: [f64; 3],
        end: [f64; 3],
    },
    Circle {
        center: [f64; 3],
        normal: [f64; 3],
        radius: f64,
    },
}

impl KeypointShape {
    /// The exact curve of the shape. Example: `KeypointShape::Line { start, end }.curve()?`.
    pub fn curve(&self) -> Result<NurbsCurve3D, String> {
        match *self {
            Self::Line { start, end } => keypoint_line(start, end),
            Self::Arc { start, middle, end } => keypoint_arc_three_point(start, middle, end),
            Self::Circle {
                center,
                normal,
                radius,
            } => keypoint_circle(center, normal, radius),
        }
    }
}
