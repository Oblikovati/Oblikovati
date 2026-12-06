// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn camera_tumble_dolly_and_history_roundtrip() {
    let mut ctrl = StudioCameraController::default();
    let orig = ctrl.camera;
    ctrl.tumble(30.0).expect("tumble perspective");
    assert!(vec3::dist(ctrl.camera.eye, orig.eye) > 1.0);
    ctrl.dolly(0.00001);
    assert!((vec3::dist(ctrl.camera.eye, ctrl.camera.target) - MIN_DOLLY_DISTANCE_MM).abs() < 1e-9);
    assert!(ctrl.previous_view());
    assert!(ctrl.previous_view());
    assert!(vec3::dist(ctrl.camera.eye, orig.eye) < 1e-9);
}

#[test]
fn ortho_tumble_rejected_and_clip_clamped() {
    let mut ctrl = StudioCameraController::default();
    ctrl.set_top_ortho();
    assert!(ctrl.tumble(15.0).is_err());
    ctrl.display.set_near_clip_mm(0.0);
    assert!((ctrl.display.near_clip_mm - MIN_NEAR_CLIP_MM).abs() < 1e-9);
}

#[test]
fn true_scale_and_non_prop_display_settings() {
    let mut d = ViewportDisplaySettings::default();
    assert!(d.set_non_proportional_scale(false, 1.0, 5.0).is_err());
    d.set_non_proportional_scale(true, 1.0, 5.0).unwrap();
    assert!(!d.toggle_non_proportional().unwrap());
    d.calibrate_display(4.0);
    assert!(d.toggle_true_scale(270.0).unwrap());
    assert!((d.ortho_height_mm - 270.0).abs() < 1e-9);
    assert!(!d.toggle_true_scale(270.0).unwrap());
    assert!((d.ortho_height_mm - 500.0).abs() < 1e-9);
    assert!(d.switch_display("B").is_err());
}
