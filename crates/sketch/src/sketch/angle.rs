// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError,
    line_residual::unit_direction, residual::point,
};
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};
use std::f64::consts::{PI, TAU};
/// Authored angle direction from the first ray to the second; retained after edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AngleTurn {
    CounterClockwise,
    Clockwise,
}
impl Sketch2D {
    /// Retain the seed turn between oriented lines (CCW wins collinear ties); example: `sketch.add_angle(id, [a, b], parameter)?`.
    pub fn add_angle(
        &mut self,
        id: SketchConstraintId,
        lines: [SketchEntityId; 2],
        parameter: u64,
    ) -> Result<(), SketchError> {
        self.add_sector_angle(id, lines, false, parameter)
    }
    /// The angle of one sector: with `supplement` the second line counts in its other direction.
    /// Example: `sketch.add_sector_angle(id, [a, b], true, parameter)?`.
    pub fn add_sector_angle(
        &mut self,
        id: SketchConstraintId,
        lines: [SketchEntityId; 2],
        supplement: bool,
        parameter: u64,
    ) -> Result<(), SketchError> {
        let turn = self.angle_seed_turn(id, self.angle_points(lines, supplement)?)?;
        self.add_constraint(
            id,
            PlanarConstraint::Angle {
                lines,
                parameter,
                turn,
                supplement,
            },
        )
    }
    /// The start and the end of the two directions between which the angle is.
    pub(super) fn angle_points(
        &self,
        lines: [SketchEntityId; 2],
        supplement: bool,
    ) -> Result<[SketchEntityId; 4], SketchError> {
        let [a, b] = self.line(lines[0])?.endpoints;
        let [c, d] = self.line(lines[1])?.endpoints;
        Ok(if supplement {
            [a, b, d, c]
        } else {
            [a, b, c, d]
        })
    }
    /// Retain the turn around a shared vertex; example: `sketch.add_three_point_angle(id, vertex, [a, b], parameter)?`.
    pub fn add_three_point_angle(
        &mut self,
        id: SketchConstraintId,
        vertex: SketchEntityId,
        points: [SketchEntityId; 2],
        parameter: u64,
    ) -> Result<(), SketchError> {
        let turn = self.angle_seed_turn(id, [vertex, points[0], vertex, points[1]])?;
        self.add_constraint(
            id,
            PlanarConstraint::ThreePointAngle {
                vertex,
                points,
                parameter,
                turn,
            },
        )
    }
    fn angle_seed_turn(
        &self,
        id: SketchConstraintId,
        points: [SketchEntityId; 4],
    ) -> Result<AngleTurn, SketchError> {
        let variables =
            self.point_constants(&points, |cause| angle_selection_failure(id, cause))?;
        let angle =
            angle_measure(&variables).map_err(|cause| angle_selection_failure(id, cause))?;
        Ok(if angle.value() < 0.0 && angle.value() > -PI {
            AngleTurn::Clockwise
        } else {
            AngleTurn::CounterClockwise
        })
    }
}
pub(super) fn angle_residual(
    variables: &[DualNumber],
    target: f64,
    turn: AngleTurn,
) -> Result<Vec<DualNumber>, ResidualError> {
    let sign = if turn == AngleTurn::CounterClockwise {
        1.0
    } else {
        -1.0
    };
    let difference = angle_measure(variables)?.shifted(-sign * target)?;
    // A signed row keeps rank at parallel/straight angles where Go's abs(cross) is stationary.
    Ok(vec![wrap_angle_difference(difference)?])
}
pub(super) fn angle_measure(variables: &[DualNumber]) -> Result<DualNumber, ResidualError> {
    let first = unit_direction(&point(variables, 2)?.minus(&point(variables, 0)?)?)?;
    let second = unit_direction(&point(variables, 6)?.minus(&point(variables, 4)?)?)?;
    Ok(first.cross(&second)?.atan2(&first.dot(&second)?)?)
}
/// The direction measured from +x, one row so the rank holds at every direction.
pub(super) fn line_angle_residual(
    variables: &[DualNumber],
    target: f64,
) -> Result<Vec<DualNumber>, ResidualError> {
    let difference = line_angle_measure(variables)?.shifted(-target)?;
    Ok(vec![wrap_to_half_turn(difference)?])
}
pub(super) fn line_angle_measure(variables: &[DualNumber]) -> Result<DualNumber, ResidualError> {
    let direction = unit_direction(&point(variables, 2)?.minus(&point(variables, 0)?)?)?;
    let [x, y] = direction.components();
    Ok(y.atan2(x)?)
}
/// A target can sit a full turn from the principal value, as a typed 229.88 does from -130.12.
fn wrap_to_half_turn(difference: DualNumber) -> Result<DualNumber, ResidualError> {
    let turns = (difference.value() / TAU).round();
    Ok(difference.shifted(-turns * TAU)?)
}
fn wrap_angle_difference(difference: DualNumber) -> Result<DualNumber, ResidualError> {
    if difference.value() > PI {
        return Ok(difference.shifted(-TAU)?);
    }
    if difference.value() < -PI {
        return Ok(difference.shifted(TAU)?);
    }
    Ok(difference)
}
#[cfg(test)]
#[path = "angle_tests.rs"]
mod tests;

fn angle_selection_failure(constraint: SketchConstraintId, cause: ResidualError) -> SketchError {
    SketchError::AngleSelection { constraint, cause }
}
