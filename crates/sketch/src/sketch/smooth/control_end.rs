// SPDX-License-Identifier: GPL-2.0-only
//! The tangent and the curvature at an end of a control-vertex spline (#4430).
//!
//! The curve goes only through the first and the last vertex. A Smooth relation that read the
//! vertices as points on the curve was satisfied while the two curves had different curvatures.

use super::{
    super::{line_residual::unit_direction, residual::point},
    orient_kinematics,
};
use oblikovati_solve::{
    ad::{DualNumber, DualVector},
    residual::ResidualError,
};

const LARGEST_DEGREE: usize = 3;

/// One end of an open control polygon with uniform knots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::sketch) struct ControlEnd {
    at_end: bool,
    degree: u8,
    /// The length of the second knot interval from the end, divided by the length of the first.
    second_knot: u8,
}

impl ControlEnd {
    /// The end of the curve with `vertices` control vertices.
    pub(super) fn of_polygon(vertices: usize, at_end: bool) -> Self {
        let degree = vertices.saturating_sub(1).clamp(1, LARGEST_DEGREE);
        // A curve with one span has both knots at its other end.
        let has_more_spans = vertices > degree + 1;
        Self {
            at_end,
            degree: degree as u8,
            second_knot: if has_more_spans { 2 } else { 1 },
        }
    }

    /// The direction and the signed curvature at the end, from its three vertices. With the first
    /// legs `a` and `b` of the polygon and the knots `u` and `v` of a curve of the degree `p`,
    /// the curvature is `(p - 1) / p * u / v * (a x b) / |a|^3`.
    pub(super) fn kinematics(
        self,
        vars: &[DualNumber],
        arriving: bool,
    ) -> Result<(DualVector<2>, DualNumber), ResidualError> {
        let places = [point(vars, 0)?, point(vars, 2)?, point(vars, 4)?];
        let legs = [places[1].minus(&places[0])?, places[2].minus(&places[1])?];
        let degree = f64::from(self.degree);
        let share = (degree - 1.0) / (degree * f64::from(self.second_knot));
        let leg = &legs[usize::from(self.at_end)];
        let (tangent, curvature) = polygon_shape(&legs, leg, &DualNumber::constant(share)?)?;
        orient_kinematics(tangent, curvature, self.at_end == arriving)
    }
}

/// The direction of `leg`, which is the one at the end of the curve, and the curvature there:
/// `share * (a x b) / |leg|^3` for the two legs `a` and `b` of the control polygon.
pub(super) fn polygon_shape(
    legs: &[DualVector<2>; 2],
    leg: &DualVector<2>,
    share: &DualNumber,
) -> Result<(DualVector<2>, DualNumber), ResidualError> {
    // The turn from the first leg to the second one is the same in the direction of the curve.
    let turn = legs[0].cross(&legs[1])?;
    let length = leg.length()?;
    let cube = length.product(&length)?.product(&length)?;
    let curvature = turn.quotient(&cube)?.product(share)?;
    Ok((unit_direction(leg)?, curvature))
}

#[cfg(test)]
#[path = "control_end_tests.rs"]
mod tests;
