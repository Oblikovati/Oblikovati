// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::SketchEntityId;
pub(super) fn corner_tangent_source(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
) -> Result<Option<PreparedConstraint>, SketchError> {
    let Some(owner) = sketch.owned_relations.get(&constraint.id) else {
        return Ok(None);
    };
    let PlanarConstraint::LineTangent { line, curve, side } = constraint.relation else {
        return Ok(None);
    };
    if curve != *owner {
        return Err(SketchError::Definition(format!(
            "owned tangent {constraint:?}: expected its curve to own the relation"
        )));
    }
    let corner = find_owned_virtual_corner(sketch, constraint, *owner, line)?;
    build_corner_tangent_constraint(sketch, *owner, line, curve, side, corner).map(Some)
}

fn find_owned_virtual_corner(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    owner: SketchEntityId,
    line: SketchEntityId,
) -> Result<SketchEntityId, SketchError> {
    sketch
        .constraints
        .iter()
        .find_map(|row| owned_corner_point(sketch, row, owner, line))
        .ok_or_else(|| {
            SketchError::Definition(format!(
                "owned tangent {constraint:?}: expected a corresponding virtual corner"
            ))
        })
}

fn owned_corner_point(
    sketch: &Sketch2D,
    row: &SketchConstraint,
    owner: SketchEntityId,
    line: SketchEntityId,
) -> Option<SketchEntityId> {
    if sketch.owned_relations.get(&row.id) != Some(&owner) {
        return None;
    }
    match row.relation {
        PlanarConstraint::PointOnLine { point, line: src } if src == line => Some(point),
        _ => None,
    }
}

fn build_corner_tangent_constraint(
    sketch: &Sketch2D,
    owner: SketchEntityId,
    line: SketchEntityId,
    curve: SketchEntityId,
    side: super::super::LineContactSide,
    corner: SketchEntityId,
) -> Result<PreparedConstraint, SketchError> {
    let first = corner_trimmed_first(sketch, line, owner)?;
    let (trim, far) = ordered_line_endpoints(sketch, line, first)?;
    let center = sketch.arc(curve)?.center;
    let variables = point_columns(sketch, &[corner, far, trim, center])?;
    let equation = PlanarEquation::CornerTangent {
        side,
        trimmed_first: first,
    };
    Ok(PreparedConstraint {
        equation,
        projection: None,
        variables,
    })
}

fn ordered_line_endpoints(
    sketch: &Sketch2D,
    line: SketchEntityId,
    first: bool,
) -> Result<(SketchEntityId, SketchEntityId), SketchError> {
    let [a, b] = sketch.line(line)?.endpoints;
    Ok(if first { (a, b) } else { (b, a) })
}

fn point_columns(sketch: &Sketch2D, points: &[SketchEntityId]) -> Result<Vec<usize>, SketchError> {
    sketch
        .point_variables(points)
        .into_iter()
        .map(|v| sketch.variable_column(v))
        .collect()
}
pub(super) fn corner_trimmed_first(
    sketch: &Sketch2D,
    line: SketchEntityId,
    owner: SketchEntityId,
) -> Result<bool, SketchError> {
    let endpoints = sketch.line(line)?.endpoints;
    let blend = if let Ok(arc) = sketch.arc(owner) {
        [arc.start, arc.end]
    } else {
        sketch.line(owner)?.endpoints
    };
    match [blend.contains(&endpoints[0]), blend.contains(&endpoints[1])] {
        [true, false] => Ok(true),
        [false, true] => Ok(false),
        _ => Err(SketchError::Definition(format!(
            "corner line {line:?}, owner {owner:?}: expected exactly one shared blend endpoint"
        ))),
    }
}
