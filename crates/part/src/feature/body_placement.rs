// SPDX-License-Identifier: GPL-2.0-only
//! The motion of a body since its zero position (#4405).
use super::move_body::ResolvedBodyMotion;
use crate::{
    tolerances::DIRECTION_TOL,
    vec3::{dot, sub},
};

const ORIGIN: [f64; 3] = [0.0; 3];

/// The rotation and the translation that rigid tools gave to a body. The geometry already has
/// them, thus a change of this value moves nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BodyPlacement {
    /// The images of the X, Y, and Z directions.
    axes: [[f64; 3]; 3],
    /// The image of the origin.
    translation: [f64; 3],
}

impl Default for BodyPlacement {
    fn default() -> Self {
        Self {
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: ORIGIN,
        }
    }
}

impl BodyPlacement {
    /// Add a motion after the present ones.
    /// Example: `BodyPlacement::default().moved(&ResolvedBodyMotion::Translation([1.0, 0.0, 0.0]))`.
    pub(crate) fn moved(self, motion: &ResolvedBodyMotion) -> Self {
        // A direction turns about the origin, thus a far axis takes no digits from it.
        let base = motion.moved(ORIGIN);
        Self {
            axes: self.axes.map(|axis| sub(motion.moved(axis), base)),
            translation: motion.moved(self.translation),
        }
    }

    /// The image of the origin in centimeters.
    /// Example: `assert_eq!(BodyPlacement::default().translation(), [0.0; 3])`.
    pub(crate) fn translation(&self) -> [f64; 3] {
        self.translation
    }

    /// The angles about X, then Y, then Z. At Y = 90 degrees, X and Z turn about the same line,
    /// thus Z is 0 and X has the complete angle.
    /// Example: `assert_eq!(BodyPlacement::default().rotation_deg(), [0.0; 3])`.
    pub(crate) fn rotation_deg(&self) -> [f64; 3] {
        let [x_axis, y_axis, z_axis] = self.axes;
        let level = x_axis[0].hypot(x_axis[1]);
        let y = (-x_axis[2]).atan2(level);
        let (x, z) = if level < DIRECTION_TOL {
            ((-z_axis[1]).atan2(y_axis[1]), 0.0)
        } else {
            (y_axis[2].atan2(z_axis[2]), x_axis[1].atan2(x_axis[0]))
        };
        // The sum changes a negative zero to zero.
        [x, y, z].map(|angle| angle.to_degrees() + 0.0)
    }

    /// Where a point of the zero position is now.
    /// Example: `placement.placed([1.0, 0.0, 0.0])`.
    pub(crate) fn placed(&self, point: [f64; 3]) -> [f64; 3] {
        let parts = [0, 1, 2].map(|at| self.axes[at].map(|part| part * point[at]));
        parts.into_iter().fold(self.translation, crate::vec3::add)
    }

    /// Where a point of the present position was at the zero position.
    /// Example: `placement.unplaced([1.0, 0.0, 0.0])`.
    pub(crate) fn unplaced(&self, point: [f64; 3]) -> [f64; 3] {
        let from_origin = sub(point, self.translation);
        self.axes.map(|axis| dot(axis, from_origin))
    }
}

#[cfg(test)]
#[path = "body_placement_tests.rs"]
mod tests;
