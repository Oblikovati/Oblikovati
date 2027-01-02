// SPDX-License-Identifier: GPL-2.0-only
//! Movements with known places.
use super::*;
use std::f64::consts::FRAC_PI_2;

const PLACES: [Vec3; 4] = [[0.0; 3], [8.0, 0.0, 0.0], [0.0, 5.0, 1.0], [2.0, 2.0, -3.0]];

fn gap(one: Vec3, other: Vec3) -> f64 {
    vec3::dist(one, other)
}

#[test]
fn a_quarter_turn_goes_around_its_centre() {
    let quarter = RigidPose::around([1.0, 0.0, 0.0], [0.0, 0.0, FRAC_PI_2], [0.0, 0.0, 2.0]);
    assert!(gap(quarter.apply([2.0, 0.0, 0.0]), [1.0, 1.0, 2.0]) < 1e-15);
    let twice = quarter.then(&quarter);
    assert!(gap(twice.apply([2.0, 0.0, 0.0]), [0.0, 0.0, 4.0]) < 1e-15);
    assert_eq!(RigidPose::NONE.then(&RigidPose::NONE), RigidPose::NONE);
}

#[test]
fn pairs_give_the_movement_between_them() {
    let moved = RigidPose::around([3.0, 1.0, 2.0], [0.4, -2.0, 1.1], [20.0, 3.0, 1.0]);
    let pairs = PLACES.map(|at| [at, moved.apply(at)]);
    let found = RigidPose::of_pairs(&pairs).unwrap();
    for at in PLACES {
        assert!(gap(found.apply(at), moved.apply(at)) < 1e-12, "{at:?}");
    }
}

/// A mirror is no rigid movement, thus the fit keeps the hand of the points.
#[test]
fn a_fit_makes_no_mirror() {
    let pairs = PLACES.map(|[x, y, z]| [[x, y, z], [x, y, -z]]);
    let rows = RigidPose::of_pairs(&pairs).unwrap().rows;
    let volume = vec3::dot(rows[0], vec3::cross(rows[1], rows[2]));
    assert!((volume - 1.0).abs() < 1e-12, "{volume}");
}

#[test]
fn points_on_a_line_and_two_pairs_are_refused() {
    let line = [0.0, 2.0, 8.0].map(|at| [[at, at, 0.01 * (at - 2.0)], [at, 0.0, 0.0]]);
    let cause = RigidPose::of_pairs(&line).unwrap_err();
    assert!(cause.contains("collinear"), "{cause}");
    let place = [[[1.0; 3], [2.0; 3]]; 3];
    assert!(
        RigidPose::of_pairs(&place)
            .unwrap_err()
            .contains("collinear")
    );
    let cause = RigidPose::of_pairs(&line[..2]).unwrap_err();
    assert!(cause.contains("got 2"), "{cause}");
}
