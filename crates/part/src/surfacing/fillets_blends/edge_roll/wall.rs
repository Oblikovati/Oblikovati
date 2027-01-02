// SPDX-License-Identifier: GPL-2.0-only
//! The temporary wall of a fillet flange: a ruled surface through the curve (#4405).

use super::{
    RollWall, WallDirection,
    roll_rail::{RailPlace, RollRail, at_position, unit},
};
use crate::{
    surfacing::{
        fit_axis::FitAxis,
        primary_surfaces::NurbsSurfacePatch,
        section_along_rail::{plain_pole, section_along_rail},
    },
    tolerances::CONTACT_FIT_TOL_CM,
    vec3,
};
use std::f64::consts::PI;

type Vec3 = [f64; 3];

/// The wall must be longer than the distance from the curve to the contact of the ball.
const LENGTHS: f64 = 8.0;
/// Places where the length of the wall is measured.
const PLACES: usize = 16;
/// The smallest angle between a wall and the panel, as a sine: 1 degree.
const MIN_SINE: f64 = 0.0175; // tol:angular

/// The line of the wall at one place of the curve.
#[derive(Clone, Copy, Debug)]
pub(super) struct WallPlace {
    pub(super) start: Vec3,
    /// A unit vector away from the panel.
    pub(super) direction: Vec3,
    /// 1 when the wall goes to the side of the normal of the panel.
    pub(super) side: f64,
}

impl WallPlace {
    pub(super) fn new(wall: &RollWall, place: &RailPlace, setback: f64) -> Result<Self, String> {
        let reference = reference_direction(wall, place)?;
        let side = vec3::dot(reference, place.normal).signum();
        let axis = vec3::cross(vec3::scale(place.normal, side), place.outward);
        let angle = wall.angle.eval(place.position).to_radians();
        let direction = turned(reference, axis, angle);
        let sine = vec3::dot(direction, place.normal) * side;
        if sine < MIN_SINE {
            return Err(at_position(place.position, flat_wall(sine)));
        }
        Ok(Self {
            start: vec3::sub(place.point, vec3::scale(place.outward, setback)),
            direction,
            side,
        })
    }

    /// The place of the wall at a distance from the curve.
    fn at(&self, length: f64) -> Vec3 {
        vec3::add(self.start, vec3::scale(self.direction, length))
    }

    /// The turn from the panel on the side `inward` of the wall to the wall, in radians.
    pub(super) fn turn(&self, inward: Vec3) -> f64 {
        PI - vec3::dot(self.direction, inward).clamp(-1.0, 1.0).acos()
    }
}

/// The unit direction of the wall before its turn.
fn reference_direction(wall: &RollWall, place: &RailPlace) -> Result<Vec3, String> {
    let given = match wall.direction {
        WallDirection::Normal => Some(place.normal),
        WallDirection::Draft(vector) => unit(vector),
    };
    let given =
        given.ok_or_else(|| format!("{:?}: expected a vector that is not zero", wall.direction))?;
    Ok(vec3::scale(given, if wall.flip { -1.0 } else { 1.0 }))
}

fn flat_wall(sine: f64) -> String {
    format!(
        "the wall is {:.1} degrees from the panel, expected 1 degree or more: change the draft \
         vector or the wall angle",
        sine.asin().to_degrees()
    )
}

/// `vector` after a turn about the unit vector `axis`.
fn turned(vector: Vec3, axis: Vec3, angle: f64) -> Vec3 {
    let (sine, cosine) = angle.sin_cos();
    let along = vec3::scale(axis, vec3::dot(axis, vector) * (1.0 - cosine));
    let across = vec3::scale(vec3::cross(axis, vector), sine);
    vec3::add(vec3::add(vec3::scale(vector, cosine), across), along)
}

/// The wall as a surface, with the fraction of the length of the curve along U.
#[derive(Debug)]
pub(super) struct WallSurface {
    pub(super) patch: NurbsSurfacePatch,
    pub(super) length: f64,
}

impl WallSurface {
    pub(super) fn new(
        rail: &RollRail<'_>,
        wall: &RollWall,
        setback: &dyn Fn(f64) -> f64,
    ) -> Result<Self, String> {
        let at = |part: f64| {
            let place = rail.place_at(rail.position(part))?;
            WallPlace::new(wall, &place, setback(place.position)).map(|line| (place, line))
        };
        let length = needed_length(rail, &at)?;
        let ends = |part: f64| {
            let (_, line) = at(part)?;
            Ok([line.start, line.at(length)].map(plain_pole).to_vec())
        };
        let parts = FitAxis::through(rail.first_parts());
        let straight = FitAxis::uniform(1, 1);
        let patch = section_along_rail(parts, &straight, CONTACT_FIT_TOL_CM, &ends)?.patch;
        Ok(Self { patch, length })
    }

    /// The largest distance in cm from the curve to the contact of the ball with the panel.
    pub(super) fn contact_reach(&self) -> f64 {
        self.length / LENGTHS
    }
}

fn needed_length(
    rail: &RollRail<'_>,
    at: &dyn Fn(f64) -> Result<(RailPlace, WallPlace), String>,
) -> Result<f64, String> {
    let mut length = 0.0_f64;
    for step in 0..=PLACES {
        let (place, line) = at(step as f64 / PLACES as f64)?;
        let half = 0.5 * line.turn(vec3::scale(place.outward, -1.0));
        let size = rail.side.section.size.eval(place.position);
        // The ball can be on the other side of the wall, where the turn is the rest of 180 degrees.
        length = length.max(size * half.tan().max(1.0 / half.tan()));
    }
    Ok(LENGTHS * length)
}

#[cfg(test)]
#[path = "wall_tests.rs"]
mod tests;
