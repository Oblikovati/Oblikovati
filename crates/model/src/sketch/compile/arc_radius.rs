// SPDX-License-Identifier: GPL-2.0-only
//! Arc-radius compilation supporting zero (collapsed) and signed-expression arc radii.
use super::super::{
    PlanarConstraint, Sketch2D, SketchArc2D, SketchConstraint, SketchEntityId, SketchError,
    residual::{PlanarEquation, PreparedConstraint},
    scalar_length::LengthVariableDomain,
};
use crate::parameter::ParameterCollection;

pub(super) fn arc_radius_source(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PreparedConstraint>, SketchError> {
    if sketch.owned_relations.contains_key(&constraint.id) {
        return Ok(None);
    }
    if let PlanarConstraint::ArcLength { arc, parameter } = constraint.relation {
        let Ok(arc) = sketch.arc(arc) else {
            return Ok(None);
        };
        let target = super::signed_length_target(constraint, parameter, parameters)?;
        if target == 0.0 {
            return Ok(Some(PreparedConstraint {
                equation: PlanarEquation::Coincident,
                projection: None,
                variables: point_pair_columns(sketch, [arc.center, arc.start])?,
            }));
        }
        return Ok(None);
    }
    let PlanarConstraint::Radius { curve, parameter } = constraint.relation else {
        return Ok(None);
    };
    let Ok(arc) = sketch.arc(curve) else {
        return Ok(None);
    };
    let target = super::signed_length_target(constraint, parameter, parameters)?.abs();
    if target == 0.0 {
        return Ok(Some(PreparedConstraint {
            equation: PlanarEquation::Coincident,
            projection: None,
            variables: point_pair_columns(sketch, [arc.center, arc.start])?,
        }));
    }
    let equation = PlanarEquation::ScalarLength {
        target,
        domain: LengthVariableDomain::Positive,
    };
    super::super::circular_compile::prepare_relation(sketch, &constraint.relation, equation)
        .map(Some)
}

pub(super) fn collapsed_arc_source(
    sketch: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    arc: &SketchArc2D,
) -> Result<Option<PreparedConstraint>, SketchError> {
    let collapsed = sketch.constraints().iter().any(|constraint| {
        !sketch.owned_relations.contains_key(&constraint.id)
            && !sketch
                .dimension_is_reference(constraint.id)
                .unwrap_or(false)
            && match constraint.relation {
                PlanarConstraint::Radius { curve, parameter } if curve == arc.id => {
                    super::signed_length_target(constraint, parameter, parameters)
                        .is_ok_and(|value| value == 0.0)
                }
                PlanarConstraint::ArcLength { arc: id, parameter } if id == arc.id => {
                    super::signed_length_target(constraint, parameter, parameters)
                        .is_ok_and(|value| value == 0.0)
                }
                _ => false,
            }
    });
    if !collapsed {
        return Ok(None);
    }
    Ok(Some(PreparedConstraint {
        equation: PlanarEquation::Coincident,
        projection: None,
        variables: point_pair_columns(sketch, [arc.center, arc.end])?,
    }))
}

fn point_pair_columns(
    sketch: &Sketch2D,
    points: [SketchEntityId; 2],
) -> Result<Vec<usize>, SketchError> {
    sketch
        .point_variables(&points)
        .into_iter()
        .map(|variable| sketch.variable_column(variable))
        .collect()
}
