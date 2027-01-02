// SPDX-License-Identifier: GPL-2.0-only
//! Transform Curve: put a profile curve on two rails (#4405).
use super::{
    open_ends,
    similarity::{Similarity, turn_between},
    with_moved_points,
};
use crate::{
    surfacing::{
        align_rebuild::closest_param_on_curve_norm, curve_tools::plane_with_locked_ends,
        curves::NurbsCurve3D,
    },
    tolerances::{CONFUSION_TOL, DIRECTION_TOL},
    vec3,
};
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, PI};

const NO_TWIST: &str = "Twist is undefined for these rails: expected tangents that together give a \
                        direction across the chord of the curve";

/// How the profile goes to its rails. Each of them puts the start on the first rail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RailTransform {
    #[default]
    Translate,
    /// Also turn the end to the second rail.
    Rotate,
    /// Also give the profile the size that puts its end on the second rail.
    RotateScale,
}

/// A place on a rail, and the direction of the rail there.
struct RailPlace {
    at: [f64; 3],
    along: [f64; 3],
}

/// Move `curve` to `rails`. The places on the rails are the fractions `params` of their ranges,
/// or the places nearest to the two ends of the curve.
///
/// # Example
/// `let moved = transform_to_rails(&profile, [&a, &b], [None; 2], RailTransform::Rotate)?;`
pub(crate) fn transform_to_rails(
    curve: &NurbsCurve3D,
    rails: [&NurbsCurve3D; 2],
    params: [Option<f64>; 2],
    transform: RailTransform,
) -> Result<NurbsCurve3D, String> {
    let [start, end] = open_ends(curve)?;
    let first = rail_place(rails[0], params[0], start)?;
    let second = rail_place(rails[1], params[1], end)?;
    let change = rail_change([start, end], [first.at, second.at], transform)?;
    let moved = with_moved_points(curve, |point| change.place(point));
    twisted(&moved, vec3::add(first.along, second.along))
}

/// The change that moves the two `ends` of a profile to `places`.
fn rail_change(
    ends: [[f64; 3]; 2],
    places: [[f64; 3]; 2],
    transform: RailTransform,
) -> Result<Similarity, String> {
    let [chord, wanted] = [ends, places].map(|[from, to]| vec3::sub(to, from));
    if vec3::norm(chord) <= CONFUSION_TOL || vec3::norm(wanted) <= CONFUSION_TOL {
        return Err(format!(
            "rail places {places:?}: expected two different places"
        ));
    }
    let mut change = Similarity::shift(ends[0], places[0]);
    if transform != RailTransform::Translate {
        change.turn = turn_between(chord, wanted);
    }
    if transform == RailTransform::RotateScale {
        change.scale = vec3::norm(wanted) / vec3::norm(chord);
    }
    Ok(change)
}

fn rail_place(
    rail: &NurbsCurve3D,
    fraction: Option<f64>,
    near: [f64; 3],
) -> Result<RailPlace, String> {
    let fraction = fraction.unwrap_or_else(|| closest_param_on_curve_norm(rail, near));
    if !(0.0..=1.0).contains(&fraction) {
        return Err(format!(
            "rail parameter {fraction}: expected a value from 0 to 1"
        ));
    }
    let (start, end) = rail.domain();
    let at = start + fraction * (end - start);
    let along = rail.unit_tangent(at);
    Ok(RailPlace {
        at: rail.eval(at),
        along: along
            .ok_or_else(|| format!("rail parameter {fraction}: the rail has no tangent"))?,
    })
}

/// Turn the plane of `curve` about its chord until it contains `along`.
fn twisted(curve: &NurbsCurve3D, along: [f64; 3]) -> Result<NurbsCurve3D, String> {
    let [start, end] = open_ends(curve)?;
    let chord = vec3::normalize(vec3::sub(end, start), CONFUSION_TOL).ok_or(NO_TWIST)?;
    let across = vec3::sub(along, vec3::scale(chord, vec3::dot(along, chord)));
    let wanted = vec3::normalize(across, DIRECTION_TOL).ok_or(NO_TWIST)?;
    if is_straight(curve, start, chord) {
        return Ok(curve.clone());
    }
    let (_, normal) = plane_with_locked_ends(&curve.control_points)?;
    let side = vec3::cross(normal, chord);
    let turn = (chord, turn_about(chord, side, wanted));
    let change = Similarity {
        turn,
        ..Similarity::shift(start, start)
    };
    Ok(with_moved_points(curve, |point| change.place(point)))
}

/// All planes contain a straight curve, thus it has no plane to turn.
fn is_straight(curve: &NurbsCurve3D, start: [f64; 3], chord: [f64; 3]) -> bool {
    let offset = |point: &[f64; 3]| vec3::norm(vec3::cross(vec3::sub(*point, start), chord));
    curve
        .control_points
        .iter()
        .all(|point| offset(point) <= CONFUSION_TOL)
}

/// The turn between two planes that contain `axis`. A plane has two sides, thus a turn is not
/// larger than a right angle, and a right angle goes by the right-hand rule.
fn turn_about(axis: [f64; 3], from: [f64; 3], to: [f64; 3]) -> f64 {
    let sine = vec3::dot(vec3::cross(from, to), axis);
    let angle = sine.atan2(vec3::dot(from, to));
    if angle > FRAC_PI_2 + DIRECTION_TOL {
        angle - PI
    } else if angle <= -FRAC_PI_2 + DIRECTION_TOL {
        angle + PI
    } else {
        angle
    }
}

#[cfg(test)]
#[path = "rails_tests.rs"]
mod tests;
