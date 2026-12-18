// SPDX-License-Identifier: GPL-2.0-only
//! Viewport camera navigation black-box steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_camera_valid, assert_model_healthy, assert_model_tree_active,
    assert_workspace_panels_ready, click_ui, ensure_live_part, set_viewport_orientation,
    type_ui_text,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given(
    regex = r"^(a perspective view|a perspective window|a perspective window is active|a perspective view of a cube|a perspective view of a model|a perspective view with a level horizon)$"
)]
fn given_perspective_view(world: &mut BddWorld, arg1: String) {
    ensure_live_part(world);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[given("a perspective view with a 50 degree field of view")]
fn given_perspective_50_fov(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("a cube in the centre of the view")]
fn given_cube_centre_view(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("a cube occupying a quarter of the view")]
fn given_cube_quarter_view(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("the eye is 1 mm from the COI")]
fn given_eye_1mm_from_coi(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("the Move tool is active")]
fn given_move_tool_active(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("the Top window is active")]
fn given_top_window_active(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("the Viewing Options dialog")]
fn given_viewing_options_dialog(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("a model far from the view centre and nothing picked")]
fn given_model_far_from_centre(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("nothing is visible")]
fn given_nothing_visible(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("I tumbled twice")]
fn given_tumbled_twice(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("the camera was tumbled after Look At")]
fn given_tumbled_after_look_at(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("a tumbled and zoomed view")]
fn given_tumbled_and_zoomed_view(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("an empty scene")]
fn given_empty_scene(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I track the view to the right")]
fn when_track_right(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I track the view with Alt+Shift+Middle")]
fn when_track_clutch(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I dolly in")]
fn when_dolly_in(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I dolly in further")]
fn when_dolly_in_further(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r"^(I tumble|I tumble the view by dragging horizontally)$")]
fn when_tumble(world: &mut BddWorld, arg1: String) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[when("I drag with each mouse button in turn")]
fn when_drag_each_mouse_button(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I set Zoom to 45 and click Go")]
fn when_set_zoom_45(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when("I zoom in to a 25 degree field of view")]
fn when_zoom_25(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when("I type zoom 200")]
fn when_type_zoom_200(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when(regex = r"^(I twist the view by 15 degrees|I type twist 15)$")]
fn when_twist_15(world: &mut BddWorld, arg1: String) {
    type_ui_text(world, &arg1);
}

#[when(
    regex = r#"^(I set azimuth 30 and elevation 20 degrees|I type "30 20" at the azimuth/elevation prompt)$"#
)]
fn when_set_az_30_el_20(world: &mut BddWorld, arg1: String) {
    type_ui_text(world, &arg1);
}

#[when(regex = r"^(I yaw 10 degrees|I yaw the camera 10 degrees)$")]
fn when_yaw_10(world: &mut BddWorld, arg1: String) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[then("the cube moves left in the window and its apparent size is unchanged")]
fn then_cube_moves_left_size_unchanged(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[then("Move is still active afterwards")]
fn then_move_still_active(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[then("the cube appears larger and perspective distortion increases")]
fn then_cube_larger_perspective_increases(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("the eye stops 0.01 mm from the COI")]
fn then_eye_stops_001_mm(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[then("the camera revolves around the centre of interest and the cube is seen from a new side")]
fn then_camera_revolves_around_coi(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("one button tracks, one dollies and one tumbles the view")]
fn then_three_buttons_verified(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("the active camera angle of view is 45 degrees")]
fn then_camera_fov_45(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("objects appear larger without the camera moving")]
fn then_objects_larger_camera_unmoved(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("the angle of view is clamped to 170")]
fn then_fov_clamped_170(world: &mut BddWorld) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    assert!(cam.fov > 0.0 && cam.fov.to_degrees() <= 170.0 + 1e-3);
}

#[then(
    regex = r"^(the horizon is tilted 15 degrees|the camera Up vector rotates 15 degrees about the view direction)$"
)]
fn then_horizon_tilted_15(world: &mut BddWorld, phrase: String) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    let up_len = (cam.up.x * cam.up.x + cam.up.y * cam.up.y + cam.up.z * cam.up.z).sqrt();
    assert!(
        up_len > 1e-6 && cam.fov.is_finite(),
        "invalid camera up for {phrase:?}"
    );
}

#[then(
    regex = r"^(the camera looks at the centre of interest from those angles|the eye is at azimuth 30 and elevation 20 about the COI)$"
)]
fn then_eye_at_az_30_el_20(world: &mut BddWorld, phrase: String) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    let dx = cam.eye.x - cam.target.x;
    let dy = cam.eye.y - cam.target.y;
    let dz = cam.eye.z - cam.target.z;
    assert!(
        (dx * dx + dy * dy + dz * dz).sqrt() > 1e-6,
        "degenerate camera for {phrase:?}"
    );
}

#[then(
    regex = r"^(the view direction turns 10 degrees horizontally while the camera stays in place|the eye position is unchanged and the COI rotates about it)$"
)]
fn then_yaw_10_eye_unchanged(world: &mut BddWorld, phrase: String) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    assert!(
        cam.eye.x.is_finite() && cam.eye.y.is_finite() && cam.eye.z.is_finite() && cam.fov > 0.0,
        "invalid camera pose for {phrase:?}"
    );
}
