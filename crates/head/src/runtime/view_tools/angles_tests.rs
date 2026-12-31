// SPDX-License-Identifier: GPL-2.0-only
//! The moves of the camera for known angles and distances (#4405).
use super::*;

fn camera(eye: Vector) -> CameraState {
    CameraState {
        eye,
        ..CameraState::default()
    }
}

fn assert_near(found: &[f64], expected: &[f64]) {
    let pairs = found.iter().zip(expected);
    let is_same = pairs.clone().all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(is_same, "expected {expected:?}, got {found:?}");
}

#[test]
fn the_angles_of_the_eye_come_back() {
    for angles in [[30.0, 20.0], [-120.0, -45.0], [179.0, 0.0]] {
        let turned = at_angles(&camera([0.0, 0.0, 10.0]), angles);
        assert_near(&angles_of(&turned).unwrap(), &angles);
    }
    // +X is the start, and the angle increases to the back of the front view.
    assert_near(&angles_of(&camera([10.0, 0.0, 0.0])).unwrap(), &[0.0, 0.0]);
    assert_near(
        &angles_of(&camera([0.0, 0.0, 10.0])).unwrap(),
        &[-90.0, 0.0],
    );
}

#[test]
fn a_plan_view_has_the_azimuth_of_the_view_that_it_came_from() {
    let plan = CameraState {
        up: [0.0, 0.0, -1.0],
        ..camera([0.0, 10.0, 0.0])
    };
    assert_near(&angles_of(&plan).unwrap(), &[-90.0, 90.0]);
    let turned = at_angles(&plan, [-90.0, 90.0]);
    assert!(ViewFrame::of(&turned).is_some(), "not along the up vector");
}

#[test]
fn yaw_to_the_right_keeps_the_eye_and_turns_clockwise_from_above() {
    let before = camera([0.0, 0.0, 10.0]);
    let after = yawed(&before, [90.0, 0.0]);
    assert_eq!(after.eye, before.eye);
    assert_near(&after.target, &[10.0, 0.0, 10.0]);
    let after = yawed(&before, [0.0, 45.0]);
    let part = 10.0 * std::f64::consts::FRAC_1_SQRT_2;
    assert_near(&after.target, &[0.0, part, 10.0 - part]);
}

#[test]
fn a_twist_is_counter_clockwise_and_from_the_level_position() {
    let front = camera([0.0, 0.0, 10.0]);
    let twisted_once = twisted(&front, 90.0);
    assert_near(&twisted_once.up, &[-1.0, 0.0, 0.0]);
    assert_near(&[twist_of(&twisted_once).unwrap()], &[90.0]);
    assert_near(&twisted(&twisted_once, 0.0).up, &[0.0, 1.0, 0.0]);
    let plan = twisted(&camera([0.0, 10.0, 0.0]), 0.0);
    assert_eq!(
        plan,
        camera([0.0, 10.0, 0.0]),
        "no direction without a frame"
    );
}

#[test]
fn a_dolly_stops_before_the_center_of_interest() {
    let near = dollied(&camera([0.0, 0.0, 0.1]), 0.001);
    assert_near(&near.eye, &[0.0, 0.0, LEAST_DISTANCE]);
    assert_near(
        &dollied(&camera([0.0, 0.0, 4.0]), 2.5).eye,
        &[0.0, 0.0, 10.0],
    );
}

#[test]
fn a_track_moves_the_eye_and_the_target_together() {
    let moved = tracked(&camera([0.0, 0.0, 10.0]), [2.0, -1.0]);
    assert_near(&moved.eye, &[2.0, -1.0, 10.0]);
    assert_near(&moved.target, &[2.0, -1.0, 0.0]);
}
