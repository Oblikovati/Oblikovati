// SPDX-License-Identifier: GPL-2.0-only
//! The ball of a rolled edge at one place of the curve (#4405).

use super::{
    super::{
        fillet_ball::{BallDrive, BallProblem, solve_ball_station},
        fillet_solver::FilletStation,
    },
    RollStart,
    panel_ends::panel_past_ends,
    roll_rail::{RailPlace, RollRail, at_position, unit},
    wall::{WallPlace, WallSurface},
};
use crate::{
    surfacing::{primary_surfaces::NurbsSurfacePatch, trim_extend::foot_on_patch},
    vec3,
};

type Vec3 = [f64; 3];

/// A ball that touches the panel. The section of the roll starts at the contact in the direction
/// `ahead`, and turns to the direction `inside`.
#[derive(Clone, Copy, Debug)]
pub(super) struct BallPlace {
    pub(super) contact: Vec3,
    /// The contact in the parameters of the panel.
    pub(super) uv: [f64; 2],
    pub(super) radius: f64,
    /// The unit vector from the contact to the center.
    pub(super) inside: Vec3,
    /// The unit tangent of the panel at a right angle to the contact line, to the outside.
    pub(super) ahead: Vec3,
    /// The turn in radians from the contact with the panel to the contact with the wall.
    pub(super) wall_turn: Option<f64>,
}

impl BallPlace {
    /// The ball touches the panel at the curve.
    pub(super) fn on_curve(place: &RailPlace, radius: f64, is_flipped: bool) -> Self {
        let sign = if is_flipped { 1.0 } else { -1.0 };
        Self {
            contact: place.point,
            uv: place.uv,
            radius,
            inside: vec3::scale(place.normal, sign),
            ahead: place.outward,
            wall_turn: None,
        }
    }

    /// The ball touches the panel and the wall. Nothing for a ball without a size.
    fn on_wall(station: &FilletStation, radius: f64) -> Option<Self> {
        let [inside, from_wall] = [station.pb, station.pa].map(|at| vec3::sub(station.center, at));
        let inside = unit(inside)?;
        let to_wall = vec3::scale(from_wall, -1.0);
        let flat = vec3::sub(to_wall, vec3::scale(inside, vec3::dot(to_wall, inside)));
        let ahead = unit(flat)?;
        let turn = vec3::dot(to_wall, ahead).atan2(-vec3::dot(to_wall, inside));
        Some(Self {
            contact: station.pb,
            uv: [station.ub, station.vb],
            radius,
            inside,
            ahead,
            wall_turn: Some(turn),
        })
    }

    /// The place of the circle after a turn in radians from the contact.
    pub(super) fn on_circle(&self, turn: f64) -> Vec3 {
        let (sine, cosine) = turn.sin_cos();
        let across = vec3::scale(self.ahead, self.radius * sine);
        let up = vec3::scale(self.inside, self.radius * (1.0 - cosine));
        vec3::add(self.contact, vec3::add(across, up))
    }

    /// The direction of the circle after a turn from the contact.
    pub(super) fn direction(&self, turn: f64) -> Vec3 {
        let (sine, cosine) = turn.sin_cos();
        vec3::add(
            vec3::scale(self.ahead, cosine),
            vec3::scale(self.inside, sine),
        )
    }
}

/// Finds the balls of one side.
pub(super) struct BallSolver<'a> {
    pub(super) rail: RollRail<'a>,
    pub(super) wall: Option<WallSurface>,
    /// The panel, also past the sides where the curve ends.
    panel: NurbsSurfacePatch,
    /// The distance in cm from the curve back to the wall, along the panel.
    setback: Box<dyn Fn(f64) -> f64 + 'a>,
}

impl<'a> BallSolver<'a> {
    pub(super) fn new(
        rail: RollRail<'a>,
        setback: Box<dyn Fn(f64) -> f64 + 'a>,
    ) -> Result<Self, String> {
        let wall = match &rail.side.start {
            RollStart::Contact => None,
            RollStart::Wall(wall) => Some(WallSurface::new(&rail, wall, &*setback)?),
        };
        let contact_reach = wall.as_ref().map(WallSurface::contact_reach);
        let panel = match contact_reach {
            None => rail.side.panel.clone(),
            Some(length) => panel_past_ends(&rail, length)?,
        };
        Ok(Self {
            rail,
            wall,
            panel,
            setback,
        })
    }

    /// The ball with this radius at a part (0 to 1) of the range.
    pub(super) fn ball(&self, part: f64, radius: f64) -> Result<BallPlace, String> {
        let side = self.rail.side;
        let place = self.rail.place_at(self.rail.position(part))?;
        let (RollStart::Wall(wall), Some(surface)) = (&side.start, &self.wall) else {
            return Ok(BallPlace::on_curve(&place, radius, side.section.flip));
        };
        let line = WallPlace::new(wall, &place, (self.setback)(place.position))?;
        let inward = if side.section.flip { 1.0 } else { -1.0 };
        let inward = vec3::scale(place.outward, inward);
        let touched = self.touch_both(surface, (part, radius), (&place, &line, inward));
        touched.map_err(|cause| at_position(place.position, cause))
    }

    /// The signs tell on which side of the wall and of the panel the ball is.
    fn ball_problem<'b>(
        &'b self,
        wall: &'b WallSurface,
        (part, radius): (f64, f64),
        [sign_a, sign_b]: [f64; 2],
    ) -> BallProblem<'b> {
        BallProblem {
            sa: &wall.patch,
            sb: &self.panel,
            sign_a,
            sign_b,
            drive: BallDrive::Sweep {
                sweep_u_a: true,
                t: part,
                radius,
            },
        }
    }

    fn touch_both(
        &self,
        wall: &WallSurface,
        (part, radius): (f64, f64),
        (place, line, inward): (&RailPlace, &WallPlace, Vec3),
    ) -> Result<BallPlace, String> {
        let reach = radius * (0.5 * line.turn(inward)).tan();
        let near = vec3::add(line.start, vec3::scale(inward, reach));
        let ([u, v], _) = foot_on_patch(&self.panel, near);
        let wall_normal = vec3::cross(place.along, line.direction);
        let signs = [vec3::dot(wall_normal, inward).signum(), line.side];
        let problem = self.ball_problem(wall, (part, radius), signs);
        let solved = solve_ball_station(&problem, [reach / wall.length, u, v]);
        let station = solved.ok().map(|(_, station)| station);
        station
            .and_then(|station| BallPlace::on_wall(&station, radius))
            .ok_or_else(|| no_ball(radius))
    }
}

/// The place is in the text of the caller.
fn no_ball(radius: f64) -> String {
    const MM_PER_CM: f64 = 10.0;
    format!(
        "a ball with the radius {:.3} mm does not touch the panel and the wall: expected a smaller \
         radius, or a panel that is wider there",
        radius * MM_PER_CM
    )
}
