// SPDX-License-Identifier: GPL-2.0-only
use super::{line_residual::unit_direction, residual::point};
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};

pub(super) fn measure(variables: &[DualNumber]) -> Result<DualNumber, ResidualError> {
    let (projection, length) = projection_on_ray(variables)?;
    if projection.value() <= 0.0 || projection.value() >= length {
        return Err(ResidualError::Domain(format!(
            "corner setback {} on segment {length}: expected the trim point strictly between the corner and far endpoint",
            projection.value()
        )));
    }
    Ok(projection)
}

/// How far the trim point is from the corner along the ray to the far end, and the length of the
/// ray.
fn projection_on_ray(variables: &[DualNumber]) -> Result<(DualNumber, f64), ResidualError> {
    let corner = point(variables, 0)?;
    let trim = point(variables, 2)?.minus(&corner)?;
    let ray = point(variables, 4)?.minus(&corner)?;
    let length = ray.length()?;
    Ok((unit_direction(&ray)?.dot(&trim)?, length.value()))
}

/// The trim point of a chamfer can be past the far end, but not on the other side of the corner.
fn require_far_side(variables: &[DualNumber]) -> Result<(), ResidualError> {
    let (projection, _) = projection_on_ray(variables)?;
    if projection.value() > 0.0 {
        return Ok(());
    }
    Err(ResidualError::Domain(format!(
        "chamfer setback {}: expected the trim point on the side of the far endpoint",
        projection.value()
    )))
}

pub(super) fn bounded_line(
    variables: &[DualNumber],
    trimmed_first: bool,
    may_extend: bool,
) -> Result<Vec<DualNumber>, ResidualError> {
    let order = if trimmed_first {
        [0, 1, 2, 3, 4, 5]
    } else {
        [0, 1, 4, 5, 2, 3]
    };
    let oriented: Vec<_> = order
        .into_iter()
        .map(|index| variables[index].clone())
        .collect();
    match may_extend {
        true => require_far_side(&oriented)?,
        false => drop(measure(&oriented)?),
    }
    super::line_residual::point_on_line(variables)
}

pub(super) fn tangent(
    variables: &[DualNumber],
    side: super::LineContactSide,
    trimmed_first: bool,
) -> Result<Vec<DualNumber>, ResidualError> {
    let corner = point(variables, 0)?;
    let ray = unit_direction(&point(variables, 2)?.minus(&corner)?)?;
    let trim = point(variables, 4)?;
    let center = point(variables, 6)?;
    let line_side = ray.cross(&center.minus(&corner)?)?.value();
    require_corner_tangent_side(line_side, side, trimmed_first)?;
    Ok(vec![ray.dot(&center.minus(&trim)?)?])
}

fn require_corner_tangent_side(
    line_side: f64,
    side: super::LineContactSide,
    trimmed_first: bool,
) -> Result<(), ResidualError> {
    let orientation = if trimmed_first { 1.0 } else { -1.0 };
    let desired = if side == super::LineContactSide::Left {
        1.0
    } else {
        -1.0
    };
    if line_side * orientation * desired <= 0.0 {
        return Err(ResidualError::Domain(format!(
            "corner tangent side {line_side}: expected the recorded nonzero side {side:?}"
        )));
    }
    Ok(())
}
