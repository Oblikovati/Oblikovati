// SPDX-License-Identifier: GPL-2.0-only
//! Residual evaluation dispatch for compiled planar sketch equations.
use super::{PlanarEquation, distance, midpoint};
use crate::sketch::{
    angle, arc_length, arc_midpoint, arc_residual, arc_sweep, axis_collinear, circle_residual,
    corner_setback, ellipse_axis, ground_constraint, line_residual, linear_equations,
    offset_dimension, scalar_length, smooth, symmetric_residual, tangent_distance_residual,
    tangent_residual,
};
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};

pub(super) fn evaluate_equation(
    equation: &PlanarEquation,
    variables: &[DualNumber],
) -> Result<Vec<DualNumber>, ResidualError> {
    eval_linear_and_ground(equation, variables)
        .or_else(|| eval_line_and_angle(equation, variables))
        .or_else(|| eval_circle_and_arc(equation, variables))
        .or_else(|| eval_tangent(equation, variables))
        .or_else(|| eval_corner(equation, variables))
        .or_else(|| eval_distance_and_tangent_dist(equation, variables))
        .or_else(|| eval_axis(equation, variables))
        .unwrap_or_else(|| eval_symmetry_and_smooth(equation, variables))
}

fn eval_linear_and_ground(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    Some(match equation {
        PlanarEquation::Coincident => linear_equations::coincident(vars),
        PlanarEquation::Coordinate(axis) => linear_equations::coordinate(vars, *axis),
        PlanarEquation::Fix(pos) => ground_constraint::coordinate_residuals(vars, &[*pos]),
        PlanarEquation::FixCircle { center, radius } => eval_fix_circle(vars, *center, *radius),
        PlanarEquation::Ground(pos) => ground_constraint::coordinate_residuals(vars, pos),
        PlanarEquation::Midpoint => midpoint(vars),
        PlanarEquation::PatternPointLink(offset) => eval_pattern_point_link(vars, *offset),
        _ => return None,
    })
}

fn eval_fix_circle(
    vars: &[DualNumber],
    center: [f64; 2],
    radius: f64,
) -> Result<Vec<DualNumber>, ResidualError> {
    Ok(vec![
        vars[0].shifted(-center[0])?,
        vars[1].shifted(-center[1])?,
        vars[2].shifted(-radius)?,
    ])
}

fn eval_pattern_point_link(
    vars: &[DualNumber],
    offset: [f64; 2],
) -> Result<Vec<DualNumber>, ResidualError> {
    Ok(vec![
        vars[2].minus(&vars[0])?.shifted(-offset[0])?,
        vars[3].minus(&vars[1])?.shifted(-offset[1])?,
    ])
}

fn eval_line_and_angle(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    Some(match equation {
        PlanarEquation::PointOnLine => line_residual::point_on_line(vars),
        PlanarEquation::Lines {
            relation,
            shared_endpoints,
        } => line_residual::line_relation(vars, *relation, *shared_endpoints),
        PlanarEquation::Angle { target, turn } => angle::angle_residual(vars, *target, *turn),
        PlanarEquation::LineAngle { target } => angle::line_angle_residual(vars, *target),
        PlanarEquation::Offset { target, side } => {
            offset_dimension::offset_residual(vars, *target, *side)
        }
        _ => return None,
    })
}

fn eval_circle_and_arc(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    use PlanarEquation as E;
    match equation {
        E::ArcCircularity => Some(arc_residual::circularity(vars)),
        E::ArcMidpoint(ccw) => Some(arc_midpoint::midpoint_residual(vars, *ccw)),
        E::ArcLength {
            target,
            counter_clockwise,
        } => Some(arc_length::length_residual(
            vars,
            *target,
            *counter_clockwise,
        )),
        E::ArcSweep {
            target,
            counter_clockwise,
        } => Some(arc_sweep::sweep_residual(vars, *target, *counter_clockwise)),
        other => eval_circle_only(other, vars),
    }
}

fn eval_circle_only(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    Some(match equation {
        PlanarEquation::PointOnCircle => circle_residual::point_on_circle(vars),
        PlanarEquation::EqualRadius => circle_residual::equal_radius(vars),
        PlanarEquation::CircleOffset { target, inward } => {
            eval_circle_offset(vars, *target, *inward)
        }
        _ => return None,
    })
}

fn eval_circle_offset(
    vars: &[DualNumber],
    target: f64,
    inward: bool,
) -> Result<Vec<DualNumber>, ResidualError> {
    let diff = if inward {
        vars[0].minus(&vars[1])?
    } else {
        vars[1].minus(&vars[0])?
    };
    Ok(vec![diff.shifted(-target)?])
}

fn eval_tangent(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    Some(match equation {
        PlanarEquation::LineTangent(side) => tangent_residual::line_tangent(vars, *side),
        PlanarEquation::LineEllipseTangent(side) => {
            tangent_residual::line_ellipse_tangent(vars, *side)
        }
        PlanarEquation::CircleTangent(c) => tangent_residual::circle_tangent(vars, *c),
        PlanarEquation::PinnedLineTangent { at_b, side } => {
            tangent_residual::pinned_line_tangent(vars, *at_b, *side)
        }
        PlanarEquation::PinnedCircularTangent(c) => {
            tangent_residual::pinned_circular_tangent(vars, *c)
        }
        _ => return None,
    })
}

fn eval_corner(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    Some(match equation {
        PlanarEquation::CornerTangent {
            side,
            trimmed_first,
        } => corner_setback::tangent(vars, *side, *trimmed_first),
        PlanarEquation::CornerLine { trimmed_first } => {
            corner_setback::bounded_line(vars, *trimmed_first)
        }
        PlanarEquation::CornerSetback { target } => {
            corner_setback::measure(vars).and_then(|m| Ok(vec![m.shifted(-*target)?]))
        }
        _ => return None,
    })
}

fn eval_distance_and_tangent_dist(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    match equation {
        PlanarEquation::ScalarLength { target, domain } => Some(
            scalar_length::scalar_length_target(&vars[0], *target, *domain),
        ),
        PlanarEquation::Distance { measure, target } => {
            Some(distance(vars, *measure).and_then(|d| Ok(vec![d.shifted(-*target)?])))
        }
        other => eval_tangent_distance(other, vars),
    }
}

fn eval_tangent_distance(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    Some(match equation {
        PlanarEquation::TangentDistance {
            target,
            far_side,
            contact,
            at_b,
        } => {
            tangent_distance_residual::distance_residual(vars, *target, *far_side, *contact, *at_b)
        }
        PlanarEquation::PinnedTangentDistance { target, at_b, side } => {
            tangent_distance_residual::angular_residual(vars, *target, *at_b, *side)
        }
        _ => return None,
    })
}

fn eval_axis(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Option<Result<Vec<DualNumber>, ResidualError>> {
    Some(match equation {
        PlanarEquation::AxisCollinear { layouts } => {
            axis_collinear::collinear_residual(vars, *layouts)
        }
        PlanarEquation::AxisRelation {
            layouts,
            perpendicular,
        } => ellipse_axis::pair_residual(vars, *layouts, *perpendicular),
        PlanarEquation::AxisAlignment { quarter_turn } => {
            ellipse_axis::alignment_residual(&vars[0], *quarter_turn)
        }
        _ => return None,
    })
}

fn eval_symmetry_and_smooth(
    equation: &PlanarEquation,
    vars: &[DualNumber],
) -> Result<Vec<DualNumber>, ResidualError> {
    match equation {
        PlanarEquation::PointSymmetric => symmetric_residual::point_symmetric(vars),
        PlanarEquation::LineSymmetric => symmetric_residual::line_symmetric(vars),
        PlanarEquation::PointLineSymmetric => symmetric_residual::point_line_symmetric(vars),
        PlanarEquation::Smooth {
            kinds,
            include_curvature,
        } => smooth::smooth_residual(vars, *kinds, *include_curvature),
        _ => unreachable!("all PlanarEquation variants handled across dispatch helpers"),
    }
}
