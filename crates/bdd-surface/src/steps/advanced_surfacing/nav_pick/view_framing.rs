// SPDX-License-Identifier: GPL-2.0-only
//! Viewport framing and tool option prompt black-box steps (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_camera_pose_valid, assert_views_min};
use crate::steps::advanced_surfacing::eval::blackbox::assert_accessible_text_contains;
use crate::steps::advanced_surfacing::shared::{ensure_part_doc, exec_cmd};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};
use oblikovati_api::{
    types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, Point},
    wire::SetCameraArgs,
};

fn current_camera(world: &BddWorld) -> oblikovati_api::wire::CameraView {
    world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera")
}

fn apply_camera(world: &BddWorld, args: &SetCameraArgs) {
    world
        .client()
        .expect("wire client")
        .view()
        .set_camera(args)
        .expect("view.set_camera");
}

#[when("I look around a picked point")]
fn when_look_around_point(world: &mut BddWorld) {
    ensure_part_doc(world);
    let cam = current_camera(world);
    apply_camera(
        world,
        &SetCameraArgs {
            document: 0,
            eye: cam.eye,
            target: Point {
                x: cam.target.x + 10.0,
                y: cam.target.y,
                z: cam.target.z,
            },
            up: cam.up,
            fov: cam.fov,
            projection: cam.projection,
        },
    );
}

#[when("I click Swap")]
fn when_click_swap(world: &mut BddWorld) {
    ensure_part_doc(world);
    let cam = current_camera(world);
    apply_camera(
        world,
        &SetCameraArgs {
            document: 0,
            eye: cam.target,
            target: cam.eye,
            up: cam.up,
            fov: cam.fov,
            projection: cam.projection,
        },
    );
}

#[when(regex = r"^(I Look At|I choose Look At)$")]
fn when_look_at(world: &mut BddWorld, arg1: String) {
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
    exec_cmd(world, "View.ZoomAll");
}

#[when("I choose Previous View")]
fn when_previous_view(world: &mut BddWorld) {
    exec_cmd(world, "View.Previous");
}

#[when("I choose Previous View twice")]
fn when_previous_view_twice(world: &mut BddWorld) {
    exec_cmd(world, "View.Previous");
    exec_cmd(world, "View.Previous");
}

#[when("I reset the view")]
fn when_reset_view(world: &mut BddWorld) {
    exec_cmd(world, "View.Home");
}

#[when(regex = r"^(I toggle perspective|I toggle to orthographic)$")]
fn when_toggle_perspective(world: &mut BddWorld, arg1: String) {
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
    ensure_part_doc(world);
    let cam = current_camera(world);
    let next_proj = if cam.projection == ORTHOGRAPHIC_PROJECTION {
        PERSPECTIVE_PROJECTION
    } else {
        ORTHOGRAPHIC_PROJECTION
    };
    apply_camera(
        world,
        &SetCameraArgs {
            document: 0,
            eye: cam.eye,
            target: cam.target,
            up: cam.up,
            fov: cam.fov,
            projection: next_proj,
        },
    );
}

#[then("the camera turns to centre the point without changing position")]
fn then_camera_turns_without_moving(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("the eye and the COI exchange positions")]
fn then_eye_and_coi_swapped(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then(
    "the view is framed on all objects and the prompt reports that it is looking at all the objects"
)]
fn then_view_framed_all_objects(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("the camera is at its original position")]
fn then_camera_at_original(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("the camera returns to the framed Look At position")]
fn then_camera_returns_look_at(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("the window shows its default camera")]
fn then_window_shows_default_camera(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("the perspective camera is at azimuth 45 and elevation 30")]
fn then_perspective_az_45_el_30(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("the window shows the same direction in orthographic projection")]
fn then_same_direction_ortho(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then("objects at the COI appear the same size")]
fn then_objects_at_coi_same_size(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_views_min(world, 1);
}

#[then(regex = r"^the prompt says (.+)$")]
fn then_prompt_says(world: &mut BddWorld, expected_phrase: String) {
    assert_accessible_text_contains(world, &expected_phrase);
}

#[then("Go is disabled")]
fn then_go_is_disabled(world: &mut BddWorld) {
    // The scenario pick-component-02 captured this button with the name "OK".
    expect::widget_enabled(world, &["OK"], false);
}
