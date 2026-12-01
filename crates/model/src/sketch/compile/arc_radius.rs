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

pub(super) fn arc_fully_grounded(sketch: &Sketch2D, arc: &SketchArc2D) -> bool {
    let grounded = |id: SketchEntityId| {
        sketch.constraints().iter().any(|c| match &c.relation {
            PlanarConstraint::Ground { points } => points.iter().any(|pt| pt.id == id),
            _ => false,
        })
    };
    grounded(arc.center) && grounded(arc.start) && grounded(arc.end)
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

/// True when `arc` is the construction centerline of an intact concentric 4-arc slot whose
/// circularity `|start - center| == |end - center|` is already implied by the 4 boundary arcs
/// and their 4 `CircularTangent` relations.
pub(super) fn is_redundant_slot_centerline_arc(sketch: &Sketch2D, arc: &SketchArc2D) -> bool {
    if !sketch.is_construction(arc.id).unwrap_or(false) {
        return false;
    }
    let has_tangent = |a: SketchEntityId, b: SketchEntityId| {
        sketch.constraints().iter().any(|c| {
            matches!(
                c.relation,
                PlanarConstraint::CircularTangent { curves: [c0, c1], .. }
                    if (c0 == a && c1 == b) || (c0 == b && c1 == a)
            )
        })
    };
    let sides: Vec<SketchEntityId> = sketch
        .arcs()
        .iter()
        .filter(|other| {
            other.id != arc.id
                && other.center == arc.center
                && !sketch.is_construction(other.id).unwrap_or(false)
        })
        .map(|other| other.id)
        .collect();
    if sides.len() < 2 {
        return false;
    }
    let cap_at = |center: SketchEntityId| {
        sketch
            .arcs()
            .iter()
            .filter(|other| {
                other.id != arc.id
                    && other.center == center
                    && !sketch.is_construction(other.id).unwrap_or(false)
            })
            .map(|other| other.id)
            .collect::<Vec<_>>()
    };
    let start_caps = cap_at(arc.start);
    let end_caps = cap_at(arc.end);
    for (i, &s0) in sides.iter().enumerate() {
        for &s1 in &sides[i + 1..] {
            let start_ok = start_caps
                .iter()
                .any(|&cap| has_tangent(s0, cap) && has_tangent(s1, cap));
            let end_ok = end_caps
                .iter()
                .any(|&cap| has_tangent(s0, cap) && has_tangent(s1, cap));
            if start_ok && end_ok {
                return true;
            }
        }
    }
    false
}
