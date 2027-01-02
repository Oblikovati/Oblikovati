// SPDX-License-Identifier: GPL-2.0-only
//! Measures how a new surface joins the surfaces around it. A step that reads the continuity which
//! the panel requested does not prove the continuity that the surface has (review of #4453).

use super::{
    assertions::live_bodies,
    geometry_probe::{
        Point3, SAME_POINT_CM, body_edges, distance, dot, feature_body, minus, nearest_on_face,
    },
};
use crate::world::BddWorld;
use oblikovati_api::wire::BodyInfo;

/// Largest angle in radians between two surfaces that are tangent (0.1 degrees).
const TANGENT_RAD: f64 = 1.7e-3;
/// Distance in cm over which the turn of the normal gives the curvature.
const STEP_CM: f64 = 0.02;
/// Largest difference, in 1/cm, between two equal curvatures. The steps cause most of it.
const SAME_CURVATURE: f64 = 0.02;

/// One face of the live model.
struct Sheet {
    feature: String,
    body: String,
    face: String,
}

/// How a face passes through a place: its unit normal, and its curvature across the joint.
#[derive(Debug)]
struct Passage {
    normal: Point3,
    curvature: Option<f64>,
}

fn sheets(world: &BddWorld) -> Vec<Sheet> {
    let mut found = Vec::new();
    for body in live_bodies(world) {
        for face in body.face_keys.unwrap_or_default() {
            found.push(Sheet {
                feature: body.feature_name.clone(),
                body: body.key.clone(),
                face,
            });
        }
    }
    found
}

fn cross(a: Point3, b: Point3) -> Point3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: Point3) -> Point3 {
    let length = dot(v, v).sqrt();
    v.map(|part| part / length)
}

/// Turn of the normal for each cm from `from` to `to`, along the line between them.
fn turn_of_normal(from: (Point3, Point3), to: (Point3, Point3)) -> Option<f64> {
    let step = minus(to.0, from.0);
    let length = dot(step, step).sqrt();
    // The face ends at the joint, thus this side of the joint has no part of it.
    if length < STEP_CM / 4.0 {
        return None;
    }
    let sign = dot(from.1, to.1).signum();
    let turn = minus(to.1.map(|part| part * sign), from.1);
    Some(dot(turn, step) / (length * length))
}

/// The curvature at the joint, from the mean curvature of a step and of a step with twice its length.
/// The curvature of a short blend changes much in one step.
fn at_joint(near: f64, far: f64) -> f64 {
    2.0 * near - far
}

/// How `sheet` passes through `at`, or `None` when the face is not there.
fn passage(world: &BddWorld, sheet: &Sheet, at: Point3, along: Point3) -> Option<Passage> {
    let closest = |place| nearest_on_face(world, &sheet.body, &sheet.face, place);
    let here = closest(at);
    if distance(here.0, at) > SAME_POINT_CM {
        return None;
    }
    let across = unit(cross(here.1, along));
    let turn = |step: f64| {
        let beside = std::array::from_fn(|i| at[i] + across[i] * step);
        turn_of_normal(here, closest(beside))
    };
    let curvature = |side: f64| {
        let [near, far] = [0.5, 1.0].map(|part| turn(part * side * STEP_CM));
        near.zip(far).map(|(near, far)| at_joint(near, far))
    };
    Some(Passage {
        normal: here.1,
        curvature: curvature(1.0).or_else(|| curvature(-1.0)),
    })
}

/// The middle of each edge of `body`, and the direction of the edge there.
fn edge_middles(world: &BddWorld, body: BodyInfo) -> Vec<(Point3, Point3)> {
    let edges = body_edges(world, body, 101).into_iter();
    let middle = |samples: Vec<Point3>| (samples[50], unit(minus(samples[51], samples[49])));
    edges.map(middle).collect()
}

/// The two faces that meet at the middle of each edge of `name` where another face starts.
fn joints(world: &BddWorld, name: &str, inside: bool) -> Vec<[Passage; 2]> {
    let body = feature_body(world, name);
    joints_of(world, body, |sheet| sheet.feature == name, inside)
}

/// As `joints`, for the edges of `body`. The faces that `is_own` accepts are not another face.
fn joints_of(
    world: &BddWorld,
    body: BodyInfo,
    is_own: impl Fn(&Sheet) -> bool,
    inside: bool,
) -> Vec<[Passage; 2]> {
    let (own, others): (Vec<_>, Vec<_>) = sheets(world).into_iter().partition(is_own);
    let mut found = Vec::new();
    for (at, along) in edge_middles(world, body) {
        let through = |list: &[Sheet]| -> Vec<Passage> {
            let passages = list.iter().map(|sheet| passage(world, sheet, at, along));
            passages.flatten().collect()
        };
        let mut mine = through(&own);
        let other = if inside { None } else { through(&others).pop() };
        let first = mine.pop();
        let second = if inside { mine.pop() } else { other };
        found.extend(first.zip(second).map(|(a, b)| [a, b]));
    }
    found
}

fn angle(a: Point3, b: Point3) -> f64 {
    let turn = cross(a, b);
    dot(turn, turn).sqrt().atan2(dot(a, b).abs())
}

fn is_tangent([a, b]: &[Passage; 2]) -> bool {
    angle(a.normal, b.normal) <= TANGENT_RAD
}

/// The normals of the two faces can point to opposite sides, and then the signs are opposite.
fn is_curvature_equal([a, b]: &[Passage; 2]) -> bool {
    let side = dot(a.normal, b.normal).signum();
    let pair = a.curvature.zip(b.curvature);
    pair.is_some_and(|(a, b)| (a - side * b).abs() <= SAME_CURVATURE)
}

fn assert_joints(joints: &[[Passage; 2]], count: usize, fits: impl Fn(&[Passage; 2]) -> bool) {
    let good = joints.iter().filter(|joint| fits(joint)).count();
    assert_eq!(good, count, "joints with the continuity, from {joints:?}");
}

/// The feature `name` is tangent to the faces of other features at `count` of its edges.
///
/// # Example
/// `assert_tangent_to_others(world, "Fill1", 5);`
pub(crate) fn assert_tangent_to_others(world: &BddWorld, name: &str, count: usize) {
    assert_joints(&joints(world, name, false), count, is_tangent);
}

/// The one surface `body` is tangent to other surfaces at `count` of its edges. The other surfaces
/// of the same feature count also.
///
/// # Example
/// `assert_body_tangent(world, &fillet, 2);`
pub(crate) fn assert_body_tangent(world: &BddWorld, body: &BodyInfo, count: usize) {
    let is_own = |sheet: &Sheet| sheet.body == body.key;
    let joints = joints_of(world, body.clone(), is_own, false);
    assert_joints(&joints, count, is_tangent);
}

/// The feature `name` has the tangent plane and the curvature of other features at `count` of
/// its edges.
///
/// # Example
/// `assert_curvature_with_others(world, "Blend1", 2);`
pub(crate) fn assert_curvature_with_others(world: &BddWorld, name: &str, count: usize) {
    let fits = |joint: &[Passage; 2]| is_tangent(joint) && is_curvature_equal(joint);
    assert_joints(&joints(world, name, false), count, fits);
}

/// All faces of the feature `name` that meet have one tangent plane there, and also one
/// curvature when `curved`.
///
/// # Example
/// `assert_smooth_seams(world, "Fill1", true);`
pub(crate) fn assert_smooth_seams(world: &BddWorld, name: &str, curved: bool) {
    let seams = joints(world, name, true);
    assert!(!seams.is_empty(), "{name:?}: expected faces that meet");
    let fits = |joint: &[Passage; 2]| is_tangent(joint) && (!curved || is_curvature_equal(joint));
    assert_joints(&seams, seams.len(), fits);
}

/// The faces of the feature `name` are tangent where they meet, but not at `sharp` edges.
///
/// # Example
/// `assert_smooth_but(world, "Fillet1", 12);`
pub(crate) fn assert_smooth_but(world: &BddWorld, name: &str, sharp: usize) {
    let seams = joints(world, name, true);
    let is_sharp = |joint: &[Passage; 2]| !is_tangent(joint);
    assert_joints(&seams, sharp, is_sharp);
    assert!(seams.len() > sharp, "{name:?}: expected smooth edges also");
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Point3 = [0.0, 0.0, 1.0];

    #[test]
    fn a_circle_turns_its_normal_by_one_over_its_radius() {
        let at = |angle: f64| {
            let (sin, cos) = angle.sin_cos();
            ([5.0 * sin, 0.0, 5.0 * cos], [sin, 0.0, cos])
        };
        let curvature = turn_of_normal(at(0.0), at(0.004)).expect("a step on the circle");
        assert!((curvature - 0.2).abs() < 1e-6, "{curvature}");
        assert_eq!(turn_of_normal(at(0.0), at(0.0)), None);
    }

    #[test]
    fn the_curvature_at_a_joint_has_no_part_from_its_change() {
        let mean = |step: f64| 0.3 + 1.7 * step / 2.0;
        assert!((at_joint(mean(0.01), mean(0.02)) - 0.3).abs() < 1e-12);
    }

    #[test]
    fn opposite_normals_of_one_plane_are_tangent() {
        let flat = |normal, curvature| Passage { normal, curvature };
        let down = UP.map(|part| -part);
        assert!(is_tangent(&[flat(UP, None), flat(down, None)]));
        assert!(!is_tangent(&[flat(UP, None), flat([0.0, 1.0, 0.0], None)]));
        assert!(is_curvature_equal(&[
            flat(UP, Some(0.2)),
            flat(down, Some(-0.2))
        ]));
        assert!(!is_curvature_equal(&[flat(UP, Some(0.2)), flat(UP, None)]));
    }
}
