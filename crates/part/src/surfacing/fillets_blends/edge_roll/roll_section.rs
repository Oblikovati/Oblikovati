// SPDX-License-Identifier: GPL-2.0-only
//! The section of a roll and of its flange at one place of the curve (#4405).

use super::{
    super::{
        edge_eval::clamped_bezier_knots,
        surface_fillet::{SurfaceFilletMode, support_bend},
    },
    RollEnd, RollFlange, RollMeasure,
    ball_place::{BallPlace, BallSolver},
    roll_rail::at_position,
};
use crate::{
    surfacing::{
        BlendEndpointState, ContinuityOrder, NurbsCurve3D,
        blend_curve::{BlendCurveSpec, build_blend_curve},
    },
    tolerances::{FINE_NUMERIC_TOL, SINGULARITY_TOL},
    vec3,
};
use std::f64::consts::PI;

type Vec3 = [f64; 3];

/// Attempts to find the ball that gives the size of the section.
const SIZE_STEPS: usize = 48;
/// A rational arc of degree 2 cannot have a turn of 180 degrees, thus a large turn has two arcs.
const ONE_ARC: f64 = 2.0 * PI / 3.0;
/// The smallest turn of a roll: 0.5 degrees.
const MIN_TURN: f64 = 0.5 * PI / 180.0; // tol:angular
/// A section with one span and free tangents folds near a turn of 180 degrees.
const MAX_BLEND_TURN: f64 = 150.0 * PI / 180.0;

/// A roll and the line where its flange starts.
#[derive(Clone, Debug)]
pub(super) struct RolledSection {
    pub(super) curve: NurbsCurve3D,
    pub(super) ball: BallPlace,
    pub(super) end: Vec3,
    /// The unit direction of the flange.
    pub(super) direction: Vec3,
}

/// Makes the sections of one side. Each section has the same number of arcs.
pub(super) struct SectionMaker<'a> {
    pub(super) balls: BallSolver<'a>,
    arcs: usize,
}

impl<'a> SectionMaker<'a> {
    pub(super) fn new(balls: BallSolver<'a>) -> Result<Self, String> {
        let mut maker = Self { balls, arcs: 1 };
        for part in maker.balls.rail.first_parts() {
            let (_, turn) = maker.sized(part)?;
            maker.arcs = maker.arcs.max(1 + usize::from(turn.abs() > ONE_ARC));
        }
        Ok(maker)
    }

    /// The section at a part (0 to 1) of the range.
    pub(super) fn section(&self, part: f64) -> Result<RolledSection, String> {
        let (ball, turn) = self.sized(part)?;
        self.section_of(ball, turn)
            .map_err(|cause| at_position(self.balls.rail.position(part), cause))
    }

    /// The length of the flange at a part of the range.
    pub(super) fn flange_length(&self, part: f64) -> f64 {
        let rail = &self.balls.rail;
        rail.side.flange.length.eval(rail.position(part))
    }

    /// The ball that gives the size of the section, and the turn of the roll. The size grows with
    /// the radius, and on a flat panel it is proportional to the radius.
    fn sized(&self, part: f64) -> Result<(BallPlace, f64), String> {
        let position = self.balls.rail.position(part);
        let (measure, wanted) = self.wanted(position);
        let mut radius = wanted;
        for _ in 0..SIZE_STEPS {
            let ball = self.balls.ball(part, radius)?;
            let (turn, size) = self.turn_and_size(ball, position)?;
            if (size - wanted).abs() < FINE_NUMERIC_TOL {
                return Ok((ball, turn));
            }
            if !size.is_finite() || size < SINGULARITY_TOL {
                break;
            }
            radius *= wanted / size;
        }
        let cause =
            format!("no ball gives a {measure:?} of {wanted} cm, expected a different size");
        Err(at_position(position, cause))
    }

    /// What the size measures, and its value at this place of the curve.
    fn wanted(&self, position: f64) -> (RollMeasure, f64) {
        let section = &self.balls.rail.side.section;
        (section.measure, section.size.eval(position))
    }

    fn turn_and_size(&self, ball: BallPlace, position: f64) -> Result<(f64, f64), String> {
        let named = |cause| at_position(position, cause);
        let turn = self.turn(&ball, position).map_err(named)?;
        Ok((turn, self.measured(ball, turn).map_err(named)?))
    }

    fn measured(&self, ball: BallPlace, turn: f64) -> Result<f64, String> {
        match self.balls.rail.side.section.measure {
            RollMeasure::Radius => Ok(ball.radius),
            RollMeasure::TangentOffset => Ok(ball.radius * (0.5 * turn.abs()).tan()),
            RollMeasure::CenterRadius => {
                let (start, end) = (0.0, 1.0);
                let curve = self.section_of(ball, turn)?.curve;
                Ok(1.0 / vec3::norm(curve.curvature_vector(0.5 * (start + end))))
            }
        }
    }

    fn turn(&self, ball: &BallPlace, position: f64) -> Result<f64, String> {
        let side = self.balls.rail.side;
        let turn = turn_of(&side.flange, ball, position)?;
        let most = match side.section.mode {
            SurfaceFilletMode::Circular => PI,
            _ => MAX_BLEND_TURN,
        };
        // An angle of exactly 180 degrees can have an error in its last digit.
        if (MIN_TURN..=most + FINE_NUMERIC_TOL).contains(&turn.abs()) {
            return Ok(turn);
        }
        Err(format!(
            "the {:?} section turns {:.2} degrees, expected {:.1} to {:.0} degrees",
            side.section.mode,
            turn.to_degrees(),
            MIN_TURN.to_degrees(),
            most.to_degrees()
        ))
    }

    fn section_of(&self, ball: BallPlace, turn: f64) -> Result<RolledSection, String> {
        let way = turn.signum();
        let end = ball.on_circle(turn);
        let direction = vec3::scale(ball.direction(turn), way);
        let start = vec3::scale(ball.ahead, way);
        let curve = match free_order(self.balls.rail.side.section.mode) {
            Some(order) => self.free_section(&ball, [start, direction], end, order)?,
            None => circular_section(&ball, turn, self.arcs)?,
        };
        Ok(RolledSection {
            curve,
            ball,
            end,
            direction,
        })
    }

    /// The flange is straight across, thus the section ends without a curvature.
    fn free_section(
        &self,
        ball: &BallPlace,
        [start, direction]: [Vec3; 2],
        end: Vec3,
        order: ContinuityOrder,
    ) -> Result<NurbsCurve3D, String> {
        let side = self.balls.rail.side;
        let [curvature, _] = support_bend(&side.panel, ball.uv, start)?;
        let factor = side.section.form_factor;
        build_blend_curve(&BlendCurveSpec {
            start: end_state(ball.contact, start, curvature),
            end: end_state(end, direction, [0.0; 3]),
            continuity_a: order,
            continuity_b: order,
            scale_a: factor,
            scale_b: factor,
        })
    }
}

/// The continuity of a section with free tangents; an arc has none.
const fn free_order(mode: SurfaceFilletMode) -> Option<ContinuityOrder> {
    match mode {
        SurfaceFilletMode::G1Tangent => Some(ContinuityOrder::G1Tangent),
        SurfaceFilletMode::G2Curvature => Some(ContinuityOrder::G2Curvature),
        _ => None,
    }
}

const fn end_state(point: Vec3, tangent: Vec3, curvature: Vec3) -> BlendEndpointState {
    BlendEndpointState {
        point,
        tangent,
        curvature,
        d3: None,
    }
}

/// The turn of the roll in radians. A negative turn goes back across the curve.
fn turn_of(flange: &RollFlange, ball: &BallPlace, position: f64) -> Result<f64, String> {
    let angle = flange.angle.eval(position).to_radians();
    let turn = match flange.end {
        RollEnd::Sweep => angle,
        RollEnd::Tangent => ball.wall_turn.ok_or("the end Tangent: expected a wall")?,
        RollEnd::Draft(pull) => drafted_turn(ball, pull, angle)?,
    };
    Ok(if flange.flip { -turn } else { turn })
}

/// The turn after which the flange has `angle` to the pull direction, and leans to the outside.
fn drafted_turn(ball: &BallPlace, pull: Vec3, angle: f64) -> Result<f64, String> {
    let (up, across) = (vec3::dot(pull, ball.inside), vec3::dot(pull, ball.ahead));
    let (up, across) = if up < 0.0 {
        (-up, -across)
    } else {
        (up, across)
    };
    let in_section = up.hypot(across);
    let sine = angle.sin() * vec3::norm(pull) / in_section;
    match sine.abs() <= 1.0 {
        true => Ok(up.atan2(across) - sine.asin()),
        false => Err(format!(
            "no flange along the curve has a draft of {:.2} degrees from the pull direction \
             {pull:?}: expected a smaller angle or a different direction",
            angle.to_degrees()
        )),
    }
}

/// The exact circle as one rational arc, or as two equal ones.
fn circular_section(ball: &BallPlace, turn: f64, arcs: usize) -> Result<NurbsCurve3D, String> {
    let half = 0.5 * turn / arcs as f64;
    let center = vec3::add(ball.contact, vec3::scale(ball.inside, ball.radius));
    let corner = |arc: usize| {
        let on_circle = ball.on_circle((2 * arc + 1) as f64 * half);
        let out = vec3::scale(vec3::sub(on_circle, center), 1.0 / half.cos());
        vec3::add(center, out)
    };
    let (mut poles, mut weights) = (vec![ball.contact], vec![1.0]);
    for arc in 0..arcs {
        poles.extend([corner(arc), ball.on_circle((2 * arc + 2) as f64 * half)]);
        weights.extend([half.cos(), 1.0]);
    }
    let knots = match arcs {
        1 => clamped_bezier_knots(2),
        _ => vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
    };
    NurbsCurve3D::from_explicit(2, poles, Some(weights), knots)
}
