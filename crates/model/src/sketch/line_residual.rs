// SPDX-License-Identifier: GPL-2.0-only
use super::{
    LineRelation, Sketch2D, SketchEntityId, SketchError,
    residual::{PlanarEquation, point},
};
use oblikovati_solve::{
    ad::{DualNumber, DualVector},
    residual::ResidualError,
};

pub(super) fn line_equation(
    sketch: &Sketch2D,
    lines: [SketchEntityId; 2],
    relation: LineRelation,
) -> Result<PlanarEquation, SketchError> {
    let first = sketch.line(lines[0])?.endpoints;
    let second = sketch.line(lines[1])?.endpoints;
    // #3837: identity supplies incidence exactly; never normalize its cancelled AD row.
    let shared_endpoints = first
        .iter()
        .filter(|endpoint| second.contains(endpoint))
        .count();
    Ok(PlanarEquation::Lines {
        relation,
        shared_endpoints,
    })
}

pub(super) fn point_on_line(variables: &[DualNumber]) -> Result<Vec<DualNumber>, ResidualError> {
    Ok(vec![signed_offset(variables, 2, 0)?])
}
pub(super) fn signed_offset(
    variables: &[DualNumber],
    line_start: usize,
    query_start: usize,
) -> Result<DualNumber, ResidualError> {
    let anchor = point(variables, line_start)?;
    let direction = unit_direction(&point(variables, line_start + 2)?.minus(&anchor)?)?;
    Ok(direction.cross(&point(variables, query_start)?.minus(&anchor)?)?)
}
pub(super) fn line_relation(
    variables: &[DualNumber],
    relation: LineRelation,
    shared_endpoints: usize,
) -> Result<Vec<DualNumber>, ResidualError> {
    let first = point(variables, 2)?.minus(&point(variables, 0)?)?;
    let second = point(variables, 6)?.minus(&point(variables, 4)?)?;
    match relation {
        LineRelation::EqualLength => Ok(vec![first.length()?.minus(&second.length()?)?]),
        LineRelation::Parallel => {
            let (first, second) = oriented_directions(&first, &second)?;
            Ok(vec![first.cross(&second)?])
        }
        LineRelation::Perpendicular => {
            let (first, second) = oriented_directions(&first, &second)?;
            Ok(vec![first.dot(&second)?])
        }
        LineRelation::Collinear => collinear(variables, &first, &second, shared_endpoints),
    }
}
fn oriented_directions(
    first: &DualVector<2>,
    second: &DualVector<2>,
) -> Result<(DualVector<2>, DualVector<2>), ResidualError> {
    Ok((unit_direction(first)?, unit_direction(second)?))
}
fn collinear(
    variables: &[DualNumber],
    first: &DualVector<2>,
    second: &DualVector<2>,
    shared_endpoints: usize,
) -> Result<Vec<DualNumber>, ResidualError> {
    let (first, second) = oriented_directions(first, second)?;
    if shared_endpoints == 2 {
        return Ok(vec![]);
    }
    if shared_endpoints == 1 {
        return Ok(vec![first.cross(&second)?]);
    }
    let offset = point(variables, 4)?.minus(&point(variables, 0)?)?;
    Ok(vec![first.cross(&second)?, first.cross(&offset)?])
}

pub(super) fn unit_direction(direction: &DualVector<2>) -> Result<DualVector<2>, ResidualError> {
    let length = direction.length()?;
    if length.value() == 0.0 {
        let values: Vec<f64> = direction
            .components()
            .iter()
            .map(DualNumber::value)
            .collect();
        return Err(ResidualError::Domain(format!(
            "line direction {values:?}: expected a nonzero direction with a defined orientation"
        )));
    }
    // Normalize each component before products; |a|*|b| can overflow or underflow (#3705).
    Ok(DualVector::new([
        direction.components()[0].quotient(&length)?,
        direction.components()[1].quotient(&length)?,
    ])?)
}

#[cfg(test)]
#[path = "../../tests/sketch/line_residuals.rs"]
mod tests;
