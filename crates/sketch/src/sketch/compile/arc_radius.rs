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
    match constraint.relation {
        PlanarConstraint::ArcLength { arc, parameter } => {
            collapsed_arc_length_source(sketch, constraint, arc, parameter, parameters)
        }
        PlanarConstraint::Radius { curve, parameter } => {
            positive_arc_radius_source(sketch, constraint, curve, parameter, parameters)
        }
        PlanarConstraint::Diameter { curve, parameter } => {
            collapsed_arc_diameter_source(sketch, constraint, curve, parameter, parameters)
        }
        _ => Ok(None),
    }
}

fn collapsed_arc_length_source(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    arc_id: SketchEntityId,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PreparedConstraint>, SketchError> {
    let Ok(arc) = sketch.arc(arc_id) else {
        return Ok(None);
    };
    let target = super::signed_length_target(constraint, parameter, parameters)?;
    if target != 0.0 {
        return Ok(None);
    }
    coincident_pair(sketch, [arc.center, arc.start]).map(Some)
}

fn collapsed_arc_diameter_source(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    curve: SketchEntityId,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PreparedConstraint>, SketchError> {
    let Ok(arc) = sketch.arc(curve) else {
        return Ok(None);
    };
    let target = super::signed_length_target(constraint, parameter, parameters)?;
    if target != 0.0 {
        return Ok(None);
    }
    coincident_pair(sketch, [arc.center, arc.start]).map(Some)
}

fn positive_arc_radius_source(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    curve: SketchEntityId,
    parameter: u64,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<PreparedConstraint>, SketchError> {
    let Ok(arc) = sketch.arc(curve) else {
        return Ok(None);
    };
    let target = super::signed_length_target(constraint, parameter, parameters)?.abs();
    if target == 0.0 {
        return coincident_pair(sketch, [arc.center, arc.start]).map(Some);
    }
    prepare_positive_length(sketch, constraint, target).map(Some)
}

fn prepare_positive_length(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    target: f64,
) -> Result<PreparedConstraint, SketchError> {
    let eq = PlanarEquation::ScalarLength {
        target,
        domain: LengthVariableDomain::Positive,
    };
    super::super::circular_compile::prepare_relation(sketch, &constraint.relation, eq)
}

fn coincident_pair(
    sketch: &Sketch2D,
    points: [SketchEntityId; 2],
) -> Result<PreparedConstraint, SketchError> {
    Ok(PreparedConstraint {
        equation: PlanarEquation::Coincident,
        projection: None,
        variables: point_pair_columns(sketch, points)?,
    })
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
    let collapsed = sketch
        .constraints()
        .iter()
        .any(|c| is_zero_arc_dimension(sketch, c, parameters, arc.id));
    if !collapsed {
        return Ok(None);
    }
    coincident_pair(sketch, [arc.center, arc.end]).map(Some)
}

fn is_zero_arc_dimension(
    sketch: &Sketch2D,
    constraint: &SketchConstraint,
    parameters: &ParameterCollection<u64>,
    arc_id: SketchEntityId,
) -> bool {
    if sketch.owned_relations.contains_key(&constraint.id)
        || sketch
            .dimension_is_reference(constraint.id)
            .unwrap_or(false)
    {
        return false;
    }
    let param = match constraint.relation {
        PlanarConstraint::Radius { curve, parameter }
        | PlanarConstraint::Diameter { curve, parameter }
            if curve == arc_id =>
        {
            parameter
        }
        PlanarConstraint::ArcLength { arc, parameter } if arc == arc_id => parameter,
        _ => return false,
    };
    super::signed_length_target(constraint, param, parameters).is_ok_and(|value| value == 0.0)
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
    let sides = solid_arcs_centered_at(sketch, arc.id, arc.center);
    if sides.len() < 2 {
        return false;
    }
    let start_caps = solid_arcs_centered_at(sketch, arc.id, arc.start);
    let end_caps = solid_arcs_centered_at(sketch, arc.id, arc.end);
    sides.iter().enumerate().any(|(i, &s0)| {
        sides[i + 1..].iter().any(|&s1| {
            has_shared_cap_tangent(sketch, &start_caps, s0, s1)
                && has_shared_cap_tangent(sketch, &end_caps, s0, s1)
        })
    })
}

fn solid_arcs_centered_at(
    sketch: &Sketch2D,
    exclude: SketchEntityId,
    center: SketchEntityId,
) -> Vec<SketchEntityId> {
    sketch
        .arcs()
        .iter()
        .filter(|other| {
            other.id != exclude
                && other.center == center
                && !sketch.is_construction(other.id).unwrap_or(false)
        })
        .map(|other| other.id)
        .collect()
}

fn has_shared_cap_tangent(
    sketch: &Sketch2D,
    caps: &[SketchEntityId],
    s0: SketchEntityId,
    s1: SketchEntityId,
) -> bool {
    caps.iter()
        .any(|&cap| has_circular_tangent(sketch, s0, cap) && has_circular_tangent(sketch, s1, cap))
}

fn has_circular_tangent(sketch: &Sketch2D, a: SketchEntityId, b: SketchEntityId) -> bool {
    sketch.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::CircularTangent { curves: [c0, c1], .. }
                if (c0 == a && c1 == b) || (c0 == b && c1 == a)
        )
    })
}
