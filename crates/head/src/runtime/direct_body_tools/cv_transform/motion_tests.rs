// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn assert_near(found: Place, expected: Place) {
    assert!(
        Vec3::dist(found, expected) < 1e-12,
        "expected {expected:?}, got {found:?}"
    );
}

const AT: Place = [3.0, 1.0, 0.0];
const PIVOT: Place = [1.0, 1.0, 0.0];

#[test]
fn each_motion_uses_its_numbers() {
    let moved = Motion::Step.apply(AT, WORLD, PIVOT, [1.0, -2.0, 3.0]);
    assert_near(moved, [4.0, -1.0, 3.0]);
    let turned = Motion::Turn.apply(AT, WORLD, PIVOT, [0.0, 0.0, 90.0]);
    assert_near(turned, [1.0, 3.0, 0.0]);
    let scaled = Motion::Stretch.apply(AT, WORLD, PIVOT, [2.0, 5.0, 1.0]);
    assert_near(scaled, [5.0, 1.0, 0.0]);
}

#[test]
fn a_turn_goes_about_x_before_z() {
    let turned = Motion::Turn.apply([0.0, 1.0, 0.0], WORLD, [0.0; 3], [90.0, 0.0, 90.0]);
    assert_near(turned, [0.0, 0.0, 1.0]);
}

/// A step follows the two skew directions, and a scale does not move a place with the factor 1.
#[test]
fn skew_axes_are_squared_only_for_turns_and_scales() {
    let skew = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.6, 0.8, 0.0]];
    let stepped = Motion::Step.apply([0.0; 3], skew, PIVOT, [0.0, 0.0, 5.0]);
    assert_near(stepped, [3.0, 4.0, 0.0]);
    assert_eq!(Motion::Stretch.apply(AT, skew, PIVOT, [1.0; 3]), AT);
    let turned = Motion::Turn.apply(AT, skew, PIVOT, [0.0, 0.0, 90.0]);
    assert!((Vec3::dist(turned, PIVOT) - 2.0).abs() < 1e-12);
}

#[test]
fn the_view_gives_right_up_and_toward_the_eye() {
    let front = view_axes([0.0, -9.0, 0.0], [0.0; 3], [0.0, 0.0, 2.0]).unwrap();
    assert_eq!(front, [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]);
    assert_eq!(view_axes([0.0; 3], [0.0; 3], [0.0, 0.0, 1.0]), None);
}

#[test]
fn the_share_falls_to_nothing_at_the_radius() {
    assert_eq!(
        [0.0, 5.0, 10.0, 12.0].map(|d| share(d, 10.0)),
        [1.0, 0.25, 0.0, 0.0]
    );
}

#[test]
fn the_nearest_of_two_hits_counts() {
    let hits = [[0.0, 0.0, 9.0], [0.0, 0.0, -2.0]];
    assert_eq!(nearest([0.0; 3], hits.into_iter()), Some(hits[1]));
    assert_eq!(centroid(&hits), [0.0, 0.0, 3.5]);
}
