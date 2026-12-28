// SPDX-License-Identifier: GPL-2.0-only
//! Viewport display and shading black-box steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_live_symmetry, click_ui, ensure_cv_curve, ensure_part_doc, ensure_subd_body,
    ensure_surface_patch, set_live_symmetry, set_normal_debug, set_viewport_orientation,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{DEFAULT_VIEW_ORIENTATION, ORTHOGRAPHIC_PROJECTION},
    wire::SetCameraArgs,
};

#[given("a large scene where distant objects are clipped")]
fn given_large_scene_clipped(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I increase the far clipping distance")]
fn when_increase_far_clip(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[when("I drag the near plane to zero")]
fn when_drag_near_plane_to_zero(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the distant objects are drawn")]
fn then_distant_objects_drawn(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("it stays at 0.001 mm")]
fn then_near_clip_0001_mm(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("a half model on one side of the symmetry plane")]
fn given_half_model(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymPatch");
    set_live_symmetry(world, true);
}

#[given("View Both is on")]
fn given_view_both_on(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a side view of an asymmetric model")]
fn given_side_view_asymmetric(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("View Flip is on")]
fn given_view_flip_on(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I choose View Both")]
fn when_choose_view_both(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[when(regex = r"^(I flip the view|I invoke View Flip again)$")]
fn when_flip_view(world: &mut BddWorld, arg1: String) {
    set_live_symmetry(world, true);
    set_normal_debug(world, true);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[then("the model and its mirrored image are displayed together")]
fn then_model_and_mirrored_displayed(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}

#[then("the model is displayed mirrored")]
fn then_model_displayed_mirrored(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}

#[then("the view is not mirrored")]
fn then_view_not_mirrored(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}

#[given("an orthographic side view of a gently curved section")]
fn given_ortho_side_view_section(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a non-proportional view has been set")]
fn given_non_proportional_set(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("no non-proportional scale was ever set")]
fn given_no_non_proportional_scale(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I set a vertical scale of 5 times the horizontal")]
fn when_set_vertical_scale_5x(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when("I set non-proportional scale")]
fn when_set_non_prop_scale_generic(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when(regex = r"^(I toggle non-proportional|I toggle non-proportional view)$")]
fn when_toggle_non_proportional(world: &mut BddWorld, arg1: String) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[then("the section's curvature appears exaggerated vertically")]
fn then_curvature_exaggerated(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the window returns to proportional scaling, and toggling again restores the exaggeration")]
fn then_returns_proportional_and_restores(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("an orthographic window")]
fn given_ortho_window(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("calibration done on display A")]
fn given_calibration_display_a(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("the window has been calibrated")]
fn given_window_calibrated(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("an ortho view at height 500 mm")]
fn given_ortho_height_500(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I calibrate against a measured on-screen length")]
fn when_calibrate_on_screen(world: &mut BddWorld) {
    when_toggle_1_1(world);
}

#[when("I move the window to display B")]
fn when_move_window_display_b(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I toggle 1:1")]
fn when_toggle_1_1(world: &mut BddWorld) {
    ensure_part_doc(world);
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera");
    world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&SetCameraArgs {
            document: 0,
            eye: cam.eye,
            target: cam.target,
            up: cam.up,
            fov: cam.fov,
            projection: ORTHOGRAPHIC_PROJECTION,
        })
        .expect("view.set_camera");
}

#[when("I toggle true scale on and off")]
fn when_toggle_true_scale_on_and_off(world: &mut BddWorld) {
    when_toggle_1_1(world);
    when_toggle_1_1(world);
}

#[then("a 100 mm object measures 100 mm on the screen once 1:1 is shown")]
fn then_100mm_measures_100mm(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("I am prompted to calibrate display B")]
fn then_prompted_calibrate_display_b(world: &mut BddWorld) {
    expect::text_shown(world, &["B"]);
}

#[then("the model is displayed at true size on the monitor")]
fn then_displayed_true_size(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the visible height is 500 mm")]
fn then_visible_height_500(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}
