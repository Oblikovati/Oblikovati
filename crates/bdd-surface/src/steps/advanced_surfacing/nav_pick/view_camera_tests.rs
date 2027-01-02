// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the horizon tilt measurement used by the surfacing view-camera steps.

use super::view_camera::horizon_tilt_deg;

#[test]
fn horizon_tilt_is_zero_for_a_level_iso_camera() {
    let tilt = horizon_tilt_deg([-1.0, -1.0, -1.0], [0.0, 1.0, 0.0]).unwrap();
    assert!(tilt.abs() < 1e-9, "got {tilt}");
}

#[test]
fn horizon_tilt_measures_a_twist_about_the_view_direction() {
    // Looking down -Z, the level up is +Y; twisting by 15 degrees tilts up toward +X.
    let (s, c) = 15f64.to_radians().sin_cos();
    let tilt = horizon_tilt_deg([0.0, 0.0, -1.0], [s, c, 0.0]).unwrap();
    assert!((tilt - 15.0).abs() < 1e-9, "got {tilt}");
}

#[test]
fn horizon_tilt_is_undefined_when_looking_straight_down_the_world_up() {
    assert_eq!(horizon_tilt_deg([0.0, -1.0, 0.0], [0.0, 0.0, 1.0]), None);
    assert_eq!(horizon_tilt_deg([0.0; 3], [0.0, 1.0, 0.0]), None);
}
