// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_turn_about_the_middle_is_counter_clockwise() {
    let quarter = angle_between([[50.0, 0.0], [0.0, 20.0]]).unwrap();
    assert!((quarter - 90.0).abs() < 1e-12, "got {quarter}");
    assert_eq!(angle_between([[1.0, 1.0], [0.0, 20.0]]), None);
}

#[test]
fn a_drag_to_the_right_increases_the_azimuth_and_comes_nearer() {
    let camera = CameraState::default();
    let places = [[50.0, 0.0], [90.0, 0.0]];
    let before = angles::angles_of(&camera).unwrap();
    let turned = dragged(Change::Tumble, &camera, [40.0, -20.0], places);
    let after = angles::angles_of(&turned).unwrap();
    let turn = [0, 1].map(|axis| after[axis] - before[axis]);
    assert!((turn[0] - 10.0).abs() < 1e-9 && (turn[1] - 5.0).abs() < 1e-9);
    let near = dragged(Change::Dolly, &camera, [40.0, 0.0], places);
    assert!(near.frustum_bounds().0 < camera.frustum_bounds().0);
}
