// SPDX-License-Identifier: GPL-2.0-only
//! The crown of a chamfer: its section is a curve that bows out of the straight line (#4405).

use super::super::curves::NurbsCurve3D;
use super::edge_eval::clamped_bezier_knots;
use crate::vec3;
use serde::{Deserialize, Serialize};

/// tol:chamfer - 1e-9 cm; the corner of a flatter section has no direction.
const FLAT_CM: f64 = 1e-9;
/// tol:round-off - a crown at the limit is permitted.
const ROUND_OFF: f64 = 1.0 + 1e-9;

/// What the value of a crown measures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CrownMode {
    /// A fraction of the width of the section.
    #[default]
    Proportional,
    /// A height in cm.
    Absolute,
}

/// The height of the middle of the section above the straight line between the contact lines. More
/// than 0 is toward the intersection of the two surfaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilletCrown {
    pub mode: CrownMode,
    pub value: f64,
}

impl FilletCrown {
    /// Take the value of a parameter, which is `number` without a unit and `cm` as a length.
    pub(crate) fn follow(&mut self, number: f64, cm: f64) {
        self.value = match self.mode {
            CrownMode::Proportional => number,
            CrownMode::Absolute => cm,
        };
    }

    /// The section between the two contact points; `corner` is where their tangents meet.
    pub(super) fn section(
        self,
        [start, end]: [[f64; 3]; 2],
        corner: [f64; 3],
    ) -> Result<NurbsCurve3D, String> {
        if self.value == 0.0 {
            return Ok(NurbsCurve3D::line(start, end));
        }
        let height = match self.mode {
            CrownMode::Proportional => self.value * vec3::dist(start, end),
            CrownMode::Absolute => self.value,
        };
        let middle = vec3::scale(vec3::add(start, end), 0.5);
        let to_corner = vec3::sub(corner, middle);
        self.check(height, vec3::norm(to_corner))?;
        // The middle of a parabola is halfway between its chord and its control point.
        let share = 2.0 * height / vec3::norm(to_corner);
        let pole = vec3::add(middle, vec3::scale(to_corner, share));
        NurbsCurve3D::from_explicit(2, vec![start, pole, end], None, clamped_bezier_knots(2))
    }

    /// At half of the depth the section is tangent to the two surfaces. A higher crown cuts them.
    fn check(self, height: f64, depth: f64) -> Result<(), String> {
        let largest = 0.5 * depth;
        if depth > FLAT_CM && height.abs() <= largest * ROUND_OFF {
            return Ok(());
        }
        Err(format!(
            "crown {:?} {}: expected a height of at most {largest:.4} cm, where the chamfer is \
             tangent to its surfaces, got {height:.4} cm",
            self.mode, self.value
        ))
    }
}

#[cfg(test)]
#[path = "fillet_crown_tests.rs"]
mod tests;
