// SPDX-License-Identifier: GPL-2.0-only
//! Curves from given points: a line, an arc, a circle, and an ellipse (#4395, #4405).
use crate::{
    surfacing::{
        curves::NurbsCurve3D,
        keypoint_curves::{
            keypoint_arc_three_point, keypoint_circle, keypoint_ellipse, keypoint_line,
        },
    },
    tolerances::DIRECTION_TOL,
    vec3,
};
use serde::{Deserialize, Serialize};

/// The inputs of a keypoint curve, in cm.
/// Example: `KeypointShape::Line { start: [0.0; 3], end: [2.0, 0.0, 0.0] }`.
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
    /// Two points, which are the ends of the major axis, or else its center and one end.
    Ellipse {
        points: [[f64; 3]; 2],
        by_ends: bool,
        normal: [f64; 3],
        /// The minor axis divided by the major axis.
        ratio: f64,
        /// In degrees, from the start of the ellipse.
        sweep: f64,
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
            Self::Ellipse { sweep, .. } => {
                let [center, major, minor] = self.half_axes()?;
                keypoint_ellipse(center, major, minor, sweep.to_radians())
            }
        }
    }

    /// The center, the major half axis to the start of the ellipse, and the minor half axis.
    fn half_axes(&self) -> Result<[[f64; 3]; 3], String> {
        let Self::Ellipse {
            points: [first, second],
            by_ends,
            normal,
            ratio,
            ..
        } = *self
        else {
            return Err(format!("half axes of {self:?}: expected an ellipse"));
        };
        let (center, start) = match by_ends {
            true => (vec3::scale(vec3::add(first, second), 0.5), first),
            false => (first, second),
        };
        let major = vec3::sub(start, center);
        Ok([center, major, minor_axis(normal, major, ratio)?])
    }
}

/// The minor axis is square to the major axis, thus the normal gives only its side.
fn minor_axis(normal: [f64; 3], major: [f64; 3], ratio: f64) -> Result<[f64; 3], String> {
    let across = vec3::normalize(vec3::cross(normal, major), DIRECTION_TOL);
    let across = across.ok_or_else(|| {
        format!("normal {normal:?} with the major axis {major:?}: expected two directions")
    })?;
    Ok(vec3::scale(across, ratio * vec3::norm(major)))
}
