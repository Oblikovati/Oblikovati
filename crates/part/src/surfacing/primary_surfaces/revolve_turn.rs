// SPDX-License-Identifier: GPL-2.0-only
//! A surface of revolution with a start angle, a number of segments, a degree, and a pitch (#4405).
use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    revolve::{RevolveArcs, revolve_arcs, validate_revolve_params},
};
use crate::{
    surfacing::NurbsCurve3D,
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
};
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The degrees that a turn can have around the axis.
const DEGREES: std::ops::RangeInclusive<usize> = 2..=9;
/// More segments than this make a surface that no tool can show.
const MOST_SEGMENTS: usize = 1000;
/// Places in one arc where the height of a helix is compared with its angle.
const HEIGHT_PROBES: u32 = 16;

/// How a profile turns about its axis.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RevolveTurn {
    /// The angle from the profile to the first side of the surface.
    pub start_rad: f64,
    pub segments: usize,
    pub degree: usize,
    /// The distance in cm along the axis for one full turn.
    pub pitch: f64,
    /// A side glass: one exact arc between two angles.
    pub barrel: bool,
    /// The surface has no start and no end. Only a full turn without a pitch can be periodic.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub periodic: bool,
}

impl RevolveTurn {
    fn can_be_periodic(&self, angle: f64) -> bool {
        !self.barrel && self.pitch == 0.0 && (angle - TAU).abs() <= DIRECTION_TOL
    }
}

/// Turn `profile` about the axis `(origin, direction)` through `angle_rad`.
///
/// Each segment is an exact circle of any degree. A turn with a pitch is a helix, which no NURBS
/// surface has exactly: its segments get more arcs until the height is in the tolerance.
///
/// Example: `turned_surface(&line, ([0.0; 3], [0.0, 0.0, 1.0]), PI, &turn)?`
pub fn turned_surface(
    profile: &NurbsCurve3D,
    (origin, direction): ([f64; 3], [f64; 3]),
    angle_rad: f64,
    turn: &RevolveTurn,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_turn(angle_rad, turn)?;
    let one_turn = if turn.pitch == 0.0 { angle_rad } else { TAU };
    let (axis, _) = validate_revolve_params(origin, direction, one_turn)?;
    let arcs = RevolveArcs {
        start: turn.start_rad,
        angle: angle_rad,
        rise: turn.pitch * angle_rad / TAU,
        count: turn.segments * arcs_in_segment(angle_rad / turn.segments as f64, turn.pitch),
    };
    revolve_arcs(profile, (origin, axis), &arcs, turn.degree)
}

fn validate_turn(angle: f64, turn: &RevolveTurn) -> Result<(), PrimarySurfaceError> {
    let refuse = |reason: String| Err(PrimarySurfaceError::InvalidInput(reason));
    if !(1..=MOST_SEGMENTS).contains(&turn.segments) {
        let count = turn.segments;
        return refuse(format!(
            "revolve segments {count} must be 1 to {MOST_SEGMENTS}"
        ));
    }
    if !DEGREES.contains(&turn.degree) {
        return refuse(format!("revolve degree {} must be 2 to 9", turn.degree));
    }
    validate_angle(angle, turn)
}

fn validate_angle(angle: f64, turn: &RevolveTurn) -> Result<(), PrimarySurfaceError> {
    let (start, pitch) = (turn.start_rad, turn.pitch);
    let is_number = [angle, start, pitch].into_iter().all(f64::is_finite);
    let reason = if !is_number || angle <= DIRECTION_TOL {
        format!("revolve angle {angle} rad from {start} rad: expected a turn of more than 0")
    } else if turn.barrel && angle > PI + DIRECTION_TOL {
        let degrees = angle.to_degrees();
        format!("side glass turn {degrees} deg must be 180 deg or less")
    } else if turn.periodic && !turn.can_be_periodic(angle) {
        let degrees = angle.to_degrees();
        format!(
            "periodic turn of {degrees} deg with a pitch of {pitch} cm: expected a freeform turn \
             of 360 deg without a pitch"
        )
    } else {
        return Ok(());
    };
    Err(PrimarySurfaceError::InvalidInput(reason))
}

/// One arc is at most a quarter of a circle, and small enough for the height of a helix.
fn arcs_in_segment(segment: f64, pitch: f64) -> usize {
    let mut arcs = ((segment - DIRECTION_TOL) / FRAC_PI_2).ceil().max(1.0) as usize;
    while height_error(segment / arcs as f64, pitch) > GEOMETRIC_COINCIDENCE_TOL {
        arcs += 1 + arcs / 8;
    }
    arcs
}

/// The largest distance in cm along the axis between one rational arc and the helix.
fn height_error(arc: f64, pitch: f64) -> f64 {
    let (half, weight) = (arc / 2.0, (arc / 2.0).cos());
    let error = |step: u32| {
        let t = f64::from(step) / f64::from(HEIGHT_PROBES);
        let [first, middle, last] = [(1.0 - t) * (1.0 - t), 2.0 * weight * t * (1.0 - t), t * t];
        let height = (0.5 * middle + last) / (first + middle + last);
        let angle = half + 2.0 * ((2.0 * t - 1.0) * (half / 2.0).tan()).atan();
        ((height - angle / arc) * arc * pitch / TAU).abs()
    };
    (0..=HEIGHT_PROBES).map(error).fold(0.0, f64::max)
}

#[cfg(test)]
#[path = "revolve_turn_tests.rs"]
mod tests;
