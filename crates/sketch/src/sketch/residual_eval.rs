// SPDX-License-Identifier: GPL-2.0-only
//! Residual evaluation dispatch for compiled planar sketch equations.
use super::{PlanarEquation, distance, midpoint};
use crate::sketch::{
    angle, arc_length, arc_midpoint, arc_residual, arc_sweep, axis_collinear, circle_residual,
    corner_setback, ellipse_axis, equal_offset, ground_constraint, line_residual, linear_equations,
    offset_dimension, scalar_length, smooth, symmetric_residual, tangent_distance_residual,
    tangent_residual,
};
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};

macro_rules! dispatch_residual {
    ($equation:expr, $vars:expr) => {{
        use PlanarEquation as E;
        let vars = $vars;
        match $equation {
            E::Coincident => linear_equations::coincident(vars),
            E::Coordinate(axis) => linear_equations::coordinate(vars, *axis),
            E::Fix(pos) => ground_constraint::coordinate_residuals(vars, &[*pos]),
            E::FixCircle { center, radius } => eval_fix_circle(vars, *center, *radius),
            E::Ground(pos) => ground_constraint::coordinate_residuals(vars, pos),
            E::Midpoint => midpoint(vars),
            E::PatternPointLink(offset) => eval_pattern_point_link(vars, *offset),
            E::PointOnLine => line_residual::point_on_line(vars),
            E::Lines {
                relation,
                shared_endpoints,
            } => line_residual::line_relation(vars, *relation, *shared_endpoints),
            E::Angle { target, turn } => angle::angle_residual(vars, *target, *turn),
            E::LineAngle { target } => angle::line_angle_residual(vars, *target),
            E::Offset { target, side } => offset_dimension::offset_residual(vars, *target, *side),
            E::ArcCircularity => arc_residual::circularity(vars),
            E::ArcMidpoint(ccw) => arc_midpoint::midpoint_residual(vars, *ccw),
            E::ArcLength {
                target,
                counter_clockwise,
            } => arc_length::length_residual(vars, *target, *counter_clockwise),
            E::ArcSweep {
                target,
                counter_clockwise,
            } => arc_sweep::sweep_residual(vars, *target, *counter_clockwise),
            E::PointOnCircle => circle_residual::point_on_circle(vars),
            E::EqualRadius => circle_residual::equal_radius(vars),
            E::CircleOffset { target, inward } => eval_circle_offset(vars, *target, *inward),
            E::EqualOffset { opposite } => equal_offset::equal_offset_residual(vars, *opposite),
            E::LineTangent(side) => tangent_residual::line_tangent(vars, *side),
            E::LineEllipseTangent(side) => tangent_residual::line_ellipse_tangent(vars, *side),
            E::CircleTangent(c) => tangent_residual::circle_tangent(vars, *c),
            E::PinnedLineTangent { at_b, side } => {
                tangent_residual::pinned_line_tangent(vars, *at_b, *side)
            }
            E::PinnedCircularTangent(c) => tangent_residual::pinned_circular_tangent(vars, *c),
            E::CornerTangent {
                side,
                trimmed_first,
            } => corner_setback::tangent(vars, *side, *trimmed_first),
            E::CornerLine {
                trimmed_first,
                may_extend,
            } => corner_setback::bounded_line(vars, *trimmed_first, *may_extend),
            E::CornerSetback { target } => {
                corner_setback::measure(vars).and_then(|m| Ok(vec![m.shifted(-*target)?]))
            }
            E::ScalarLength { target, domain } => {
                scalar_length::scalar_length_target(&vars[0], *target, *domain)
            }
            E::Distance { measure, target } => {
                distance(vars, *measure).and_then(|d| Ok(vec![d.shifted(-*target)?]))
            }
            E::TangentDistance {
                target,
                far_side,
                contact,
                at_b,
            } => tangent_distance_residual::distance_residual(
                vars, *target, *far_side, *contact, *at_b,
            ),
            E::PinnedTangentDistance { target, at_b, side } => {
                tangent_distance_residual::angular_residual(vars, *target, *at_b, *side)
            }
            E::AxisCollinear { layouts } => axis_collinear::collinear_residual(vars, *layouts),
            E::AxisRelation {
                layouts,
                perpendicular,
            } => ellipse_axis::pair_residual(vars, *layouts, *perpendicular),
            E::AxisAlignment { quarter_turn } => {
                ellipse_axis::alignment_residual(&vars[0], *quarter_turn)
            }
            E::PointSymmetric => symmetric_residual::point_symmetric(vars),
            E::LineSymmetric => symmetric_residual::line_symmetric(vars),
            E::PointLineSymmetric => symmetric_residual::point_line_symmetric(vars),
            E::Smooth {
                kinds,
                include_curvature,
                gap,
            } => smooth::smooth_residual(vars, *kinds, *include_curvature, *gap),
        }
    }};
}

pub(super) fn evaluate_equation(
    equation: &PlanarEquation,
    variables: &[DualNumber],
) -> Result<Vec<DualNumber>, ResidualError> {
    dispatch_residual!(equation, variables)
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
