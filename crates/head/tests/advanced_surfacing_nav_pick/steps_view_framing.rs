// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Look Around, Look At, Previous View, Reset View,
//! and Toggle Perspective wired through `DesktopOwner::studio_camera` (#4260, #4261).

use super::world::NavPickWorld;
use cucumber::{then, when};
use oblikovati_api::types::ORTHOGRAPHIC_PROJECTION;
use oblikovati_model::surfacing::studio::StudioCameraController;
use oblikovati_model::vec3;

#[when("I look around a picked point")]
fn when_look_around_point(world: &mut NavPickWorld) {
    world
        .owner
        .studio_camera_mut()
        .look_around([40.0, 20.0, 5.0]);
}

#[when("I click Swap")]
fn when_click_swap(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().swap_eye_and_target();
}

#[when(regex = r"^(I Look At|I choose Look At)$")]
fn when_look_at(world: &mut NavPickWorld) {
    let bounds = world.owner.surfacing_pick_engine().visible_bounds();
    match world.owner.studio_camera_mut().look_at_bounds(bounds) {
        Ok(msg) | Err(msg) => world.prompt_line = msg.into(),
    }
}

#[when("I choose Previous View")]
fn when_previous_view(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().previous_view();
}

#[when("I choose Previous View twice")]
fn when_previous_view_twice(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().previous_view();
    world.owner.studio_camera_mut().previous_view();
}

#[when("I reset the view")]
fn when_reset_view(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().reset_view();
}

#[when(regex = r"^(I toggle perspective|I toggle to orthographic)$")]
fn when_toggle_perspective(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().toggle_perspective();
}

#[then("the camera turns to centre the point without changing position")]
fn then_camera_turns_without_moving(world: &mut NavPickWorld) {
    let ctrl = world.owner.studio_camera();
    assert_eq!(ctrl.camera.eye, world.original_camera.eye);
    assert_eq!(
        ctrl.camera.target,
        ctrl.look_around_point.expect("picked point")
    );
}

#[then("the eye and the COI exchange positions")]
fn then_eye_and_coi_swapped(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    assert_eq!(cam.eye, world.original_camera.target);
    assert_eq!(cam.target, world.original_camera.eye);
}

#[then(
    "the view is framed on all objects and the prompt reports that it is looking at all the objects"
)]
fn then_view_framed_all_objects(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    assert!(vec3::dist(cam.target, [500.0, 500.0, 5.0]) < 1e-6);
    assert!(world.prompt_line.to_lowercase().contains("looking at all"));
}

#[then("the camera is at its original position")]
fn then_camera_at_original(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    assert!(vec3::dist(cam.eye, world.original_camera.eye) < 1e-6);
}

#[then("the camera returns to the framed Look At position")]
fn then_camera_returns_look_at(world: &mut NavPickWorld) {
    let ctrl = world.owner.studio_camera();
    let expected = ctrl.look_at_snapshot.expect("saved look at camera");
    assert!(vec3::dist(ctrl.camera.eye, expected.eye) < 1e-6);
    assert!(vec3::dist(ctrl.camera.target, expected.target) < 1e-6);
}

#[then("the window shows its default camera")]
fn then_window_shows_default_camera(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    let def = StudioCameraController::default_iso_camera();
    assert!(vec3::dist(cam.eye, def.eye) < 1e-6);
    assert!((cam.fov - def.fov).abs() < 1e-6);
}

#[then("the perspective camera is at azimuth 45 and elevation 30")]
fn then_perspective_az_45_el_30(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    let rel = vec3::sub(cam.eye, cam.target);
    let r = vec3::norm(rel);
    let el_deg = (rel[2] / r).asin().to_degrees();
    let az_deg = rel[0].atan2(-rel[1]).to_degrees();
    assert!((az_deg - 45.0).abs() < 1e-4);
    assert!((el_deg - 30.0).abs() < 1e-4);
}

#[then("the window shows the same direction in orthographic projection")]
fn then_same_direction_ortho(world: &mut NavPickWorld) {
    let cam = world.owner.studio_camera().camera;
    assert_eq!(cam.projection, ORTHOGRAPHIC_PROJECTION);
    let d0 = vec3::normalize(
        vec3::sub(world.original_camera.target, world.original_camera.eye),
        1e-12,
    )
    .unwrap();
    let d1 = vec3::normalize(vec3::sub(cam.target, cam.eye), 1e-12).unwrap();
    assert!(vec3::dist(d0, d1) < 1e-9);
}

#[then("objects at the COI appear the same size")]
fn then_objects_at_coi_same_size(world: &mut NavPickWorld) {
    let dist = vec3::dist(world.original_camera.eye, world.original_camera.target);
    let expected_h = 2.0 * dist * (world.original_camera.fov * 0.5).tan();
    assert!((world.owner.studio_camera().display.ortho_height_mm - expected_h).abs() < 1e-6);
}
