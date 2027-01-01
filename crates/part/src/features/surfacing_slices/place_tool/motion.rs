// SPDX-License-Identifier: GPL-2.0-only
//! The rigid motion that puts the points of an object on the target points.
use crate::{tolerances::SPATIAL_CLOSURE_TOL_CM, vec3};
use serde_json::{Value, json};

type Point = [f64; 3];

const AXES: [Point; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// Smallest sine of the angle between the two lines that three points make.
const LEAST_SINE: f64 = 1e-6; // tol:angular

/// Why these points do not give a place. One or two points that are different give one.
pub(super) fn wrong_points(points: &[Point]) -> Option<&'static str> {
    let [first, second, rest @ ..] = points else {
        return None;
    };
    let line = vec3::sub(*second, *first);
    if vec3::norm(line) <= SPATIAL_CLOSURE_TOL_CM {
        return Some("two points are coincident; expected points at different places");
    }
    let third = vec3::sub(*rest.first()?, *first);
    let is_straight =
        vec3::norm(vec3::cross(line, third)) <= LEAST_SINE * vec3::norm(line) * vec3::norm(third);
    is_straight.then_some("the three points are collinear; expected points that make a triangle")
}

/// The steps of Move Bodies that take `from` to `to`. The first points then are the same. The
/// second points give a direction, and the third ones the turn about it.
pub(super) fn steps(from: &[Point], to: &[Point]) -> Vec<Value> {
    let turns = turns(from, to).into_iter();
    let turns = turns.filter(|(_, angle)| *angle != 0.0);
    let turns = turns.map(|(axis, angle)| {
        let angle = format!("{} deg", angle.to_degrees());
        json!({ "type": "rotateAboutLine", "point": from[0], "dir": axis, "angle": angle })
    });
    let [x, y, z] = vec3::sub(to[0], from[0]).map(|cm| format!("{cm} cm"));
    let shift = json!({ "type": "freeDrag", "x": x, "y": y, "z": z });
    turns.chain([shift]).collect()
}

/// The turns about the first point: an axis and an angle each.
fn turns(from: &[Point], to: &[Point]) -> Vec<(Point, f64)> {
    let arms = |points: &[Point]| -> Vec<Point> {
        let rest = points.iter().skip(1);
        rest.map(|point| vec3::sub(*point, points[0])).collect()
    };
    let (source, target) = (arms(from), arms(to));
    let mut turns = Vec::new();
    if let (Some(a), Some(b)) = (source.first(), target.first()) {
        let first = least_turn(*a, *b);
        turns.push(first);
        if let (Some(c), Some(d)) = (source.get(1), target.get(1)) {
            turns.push(turn_about(*b, turned(*c, first), *d));
        }
    }
    turns
}

/// The smallest turn from the direction `a` to the direction `b`: its axis and its angle.
fn least_turn(a: Point, b: Point) -> (Point, f64) {
    let normal = vec3::cross(a, b);
    let angle = vec3::norm(normal).atan2(vec3::dot(a, b));
    if vec3::norm(normal) > LEAST_SINE * vec3::norm(a) * vec3::norm(b) {
        return (unit(normal), angle);
    }
    // Each axis that is square to opposite directions is correct. The main axis that is most
    // square to them gives the same one at all times.
    let along = |axis: &Point| vec3::dot(*axis, a).abs();
    let main = AXES
        .into_iter()
        .min_by(|a, b| along(a).total_cmp(&along(b)));
    (unit(vec3::cross(a, main.unwrap_or(AXES[2]))), angle)
}

/// The turn about `axis` that puts `from` into the half plane of `to`.
fn turn_about(axis: Point, from: Point, to: Point) -> (Point, f64) {
    let axis = unit(axis);
    let across = |arm: Point| vec3::sub(arm, vec3::scale(axis, vec3::dot(arm, axis)));
    let (from, to) = (across(from), across(to));
    let sine = vec3::dot(vec3::cross(from, to), axis);
    (axis, sine.atan2(vec3::dot(from, to)))
}

/// `arm` after a turn about a unit axis (formula of Rodrigues).
fn turned(arm: Point, (axis, angle): (Point, f64)) -> Point {
    let (sine, cosine) = angle.sin_cos();
    let along = vec3::scale(axis, vec3::dot(axis, arm) * (1.0 - cosine));
    let side = vec3::scale(vec3::cross(axis, arm), sine);
    vec3::add(vec3::add(vec3::scale(arm, cosine), side), along)
}

fn unit(vector: Point) -> Point {
    vec3::scale(vector, 1.0 / vec3::norm(vector))
}
