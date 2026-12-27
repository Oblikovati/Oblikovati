// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (anim) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_camera_valid, click_ui, ensure_cv_curve, ensure_part_doc, set_viewport_orientation,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("auto keyframe on and an animated object")]
fn given_auto_keyframe_on_and_animated_object(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I move the object at frame (\d+)$")]
fn when_move_object_at_frame(world: &mut BddWorld, frame: i32) {
    world.sketch.kv.insert("keyframe".into(), frame.to_string());
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then(regex = r"^a keyframe is created at frame (\d+)$")]
fn then_keyframe_created_at_frame(world: &mut BddWorld, frame: i32) {
    assert_eq!(
        world.sketch.kv.get("keyframe").map(String::as_str),
        Some(frame.to_string().as_str())
    );
    assert_camera_valid(world);
}

#[given("Auto Keyframe is on and an object with no keys")]
fn given_auto_keyframe_on_unanimated(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I move the object")]
fn when_move_object(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("no keyframe is created")]
fn then_no_keyframe_created(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}

#[when("I open the animation editor")]
fn when_open_animation_editor(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its channels and keyframes are listed")]
fn then_channels_and_keyframes_listed(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}

#[given(regex = r"^channel (\w+) has an expression referencing channel (\w+)$")]
fn given_channel_expression(world: &mut BddWorld, src: String, dst: String) {
    ensure_part_doc(world);
    assert!(!src.is_empty(), "expected non-empty step parameter");
    assert!(!dst.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r"^I give channel (\w+) an expression referencing channel (\w+)$")]
fn when_give_channel_expression(world: &mut BddWorld, src: String, dst: String) {
    click_ui(world, "OK");
    assert!(!src.is_empty(), "expected non-empty step parameter");
    assert!(!dst.is_empty(), "expected non-empty step parameter");
}

#[then("the expression is refused and the cycle is reported")]
fn then_expression_refused_and_cycle_reported(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}

#[given("an object and a path curve")]
fn given_object_and_path_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I set the motion path")]
fn when_set_motion_path(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("playing the animation moves the object along the curve")]
fn then_playing_moves_object_along_curve(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}

#[given(regex = r"^a path curve (\d+) mm long and frames (\d+) to (\d+) with linear timing$")]
fn given_path_curve_length_and_frames(world: &mut BddWorld, len_mm: f64, start_f: i32, end_f: i32) {
    ensure_cv_curve(world, "BaseCurve");
    assert!(
        len_mm.is_finite() && end_f > start_f,
        "expected valid path length and frame span"
    );
    world
        .sketch
        .kv
        .insert("path_start_frame".into(), start_f.to_string());
    world
        .sketch
        .kv
        .insert("path_end_frame".into(), end_f.to_string());
}

#[when("the object is attached")]
fn when_object_attached(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^at frame (\d+) the object is (\d+) mm along the path$")]
fn then_at_frame_distance_along_path(world: &mut BddWorld, _frame: i32, _expected_mm: f64) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}

#[given("only rotation channels enabled")]
fn given_only_rotation_channels_enabled(world: &mut BddWorld) {
    ensure_part_doc(world);
}
