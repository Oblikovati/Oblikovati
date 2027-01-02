// SPDX-License-Identifier: GPL-2.0-only
//! Curves from given points: a line, an arc, a circle, and an ellipse (#4395, #4405).
mod keypoint_form;

use crate::{
    surfacing::{
        curves::NurbsCurve3D,
        keypoint_curves::{
            TurnFrame, arc_turn, circle_turn, keypoint_arc_three_point, keypoint_circle,
            keypoint_ellipse, keypoint_line_of_degree,
        },
    },
    tolerances::{DIRECTION_TOL, PART_POLICY_ANGULAR_TOL},
    vec3,
};
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, TAU};

pub use keypoint_form::KeypointForm;

const fn lowest_degree() -> usize {
    1
}

fn is_lowest(degree: &usize) -> bool {
    *degree == lowest_degree()
}

/// The inputs of a keypoint curve, in cm.
/// Example: `KeypointShape::Line { start: [0.0; 3], end: [2.0, 0.0, 0.0], degree: 1 }`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "camelCase", deny_unknown_fields)]
pub enum KeypointShape {
    Line {
        start: [f64; 3],
        end: [f64; 3],
        /// A higher degree has more control vertices on the same line.
        #[serde(default = "lowest_degree", skip_serializing_if = "is_lowest")]
        degree: usize,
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
    /// The exact curve of the shape. Example: `KeypointShape::Line { start, end, degree: 1 }.curve()?`.
    pub fn curve(&self) -> Result<NurbsCurve3D, String> {
        match *self {
            Self::Line { start, end, degree } => keypoint_line_of_degree(start, end, degree),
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

    /// The curve in the form `form`; no form is the exact curve.
    pub(crate) fn curve_in(&self, form: Option<KeypointForm>) -> Result<NurbsCurve3D, String> {
        let exact = self.curve()?;
        form.map_or(Ok(exact.clone()), |form| form.of(&exact))
    }

    /// The places on and beside the curve that the user can select: the ends and the middle, and for
    /// a round curve its center and each quarter of a turn from its start that the sweep goes past.
    /// Example: `KeypointShape::Line { start, end, degree: 1 }.keypoints()?`.
    pub fn keypoints(&self) -> Result<Vec<[f64; 3]>, String> {
        let (frame, has_middle) = match *self {
            Self::Line { start, end, .. } => {
                let middle = vec3::scale(vec3::add(start, end), 0.5);
                return Ok(vec![start, end, middle]);
            }
            Self::Arc { start, middle, end } => (arc_turn(start, middle, end)?, true),
            Self::Circle {
                center,
                normal,
                radius,
            } => (circle_turn(center, normal, radius)?, false),
            Self::Ellipse { sweep, .. } => (self.ellipse_turn(sweep)?, false),
        };
        Ok(turn_keypoints(&frame, has_middle))
    }

    fn ellipse_turn(&self, sweep: f64) -> Result<TurnFrame, String> {
        let [center, start, quarter] = self.half_axes()?;
        Ok(TurnFrame {
            center,
            start,
            quarter,
            sweep: sweep.to_radians(),
        })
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

fn turn_keypoints(frame: &TurnFrame, has_middle: bool) -> Vec<[f64; 3]> {
    let at = |angle: f64| {
        let along = vec3::scale(frame.start, angle.cos());
        let across = vec3::scale(frame.quarter, angle.sin());
        vec3::add(frame.center, vec3::add(along, across))
    };
    let on_curve = turn_angles(frame, has_middle).into_iter().map(at);
    [frame.center].into_iter().chain(on_curve).collect()
}

/// The middle and a quarter can be the same place; it is one keypoint.
fn turn_angles(frame: &TurnFrame, has_middle: bool) -> Vec<f64> {
    let is_closed = TAU - frame.sweep <= PART_POLICY_ANGULAR_TOL;
    let end = (!is_closed).then_some(frame.sweep);
    let mut angles: Vec<f64> = [0.0].into_iter().chain(end).collect();
    let quarters = (1..=3).map(|quarter| f64::from(quarter) * FRAC_PI_2);
    let passed = quarters.filter(|angle| *angle < frame.sweep - PART_POLICY_ANGULAR_TOL);
    let middle = has_middle.then_some(frame.sweep / 2.0);
    for angle in middle.into_iter().chain(passed) {
        let is_new = |other: &f64| (other - angle).abs() > PART_POLICY_ANGULAR_TOL;
        if angles.iter().all(is_new) {
            angles.push(angle);
        }
    }
    angles
}

/// The minor axis is square to the major axis, thus the normal gives only its side.
fn minor_axis(normal: [f64; 3], major: [f64; 3], ratio: f64) -> Result<[f64; 3], String> {
    let across = vec3::normalize(vec3::cross(normal, major), DIRECTION_TOL);
    let across = across.ok_or_else(|| {
        format!("normal {normal:?} with the major axis {major:?}: expected two directions")
    })?;
    Ok(vec3::scale(across, ratio * vec3::norm(major)))
}

#[cfg(test)]
#[path = "curve_shapes_tests.rs"]
mod tests;
