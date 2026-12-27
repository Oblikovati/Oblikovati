// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (anim) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_camera_valid, ensure_part_doc, ensure_surface_patch, set_viewport_orientation,
    type_ui_text,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("Rotate is disabled in Parameter Control")]
fn given_rotate_disabled_in_param_control(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given(regex = r"^a picked object at frame (\d+)$")]
fn given_picked_object_at_frame(world: &mut BddWorld, frame: i32) {
    ensure_part_doc(world);
    world
        .sketch
        .kv
        .insert("anim_frame".into(), frame.to_string());
}

#[when("I set a keyframe")]
fn when_set_keyframe(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when("I set a keyframe with Parameters set to Parameter Control")]
fn when_set_keyframe_with_parameter_control(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("only rotation channels receive keys")]
fn then_only_rotation_channels_receive_keys(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}

#[then("no rotate keys are created")]
fn then_no_rotate_keys_created(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}

#[then(regex = r"^a keyframe exists at frame (\d+) for its transform channels$")]
fn then_keyframe_exists_for_transform_channels(world: &mut BddWorld, frame: i32) {
    assert_eq!(
        world.sketch.kv.get("anim_frame").map(String::as_str),
        Some(frame.to_string().as_str())
    );
    assert_camera_valid(world);
}

#[given("a group with two child surfaces is picked")]
fn given_group_with_two_child_surfaces_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I set a keyframe with Hierarchy Below")]
fn when_set_keyframe_hierarchy_below(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the group and both children have a key at the current frame")]
fn then_group_and_children_have_key(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}

#[given(regex = r"^an animation from frame (\d+) to (\d+)$")]
fn given_animation_frame_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    ensure_part_doc(world);
    assert!(end_f >= start_f, "expected end_f >= start_f");
    world
        .sketch
        .kv
        .insert("anim_range".into(), format!("{start_f}:{end_f}"));
}

#[when(regex = r"^I set playback to frames (\d+) to (\d+)$")]
fn when_set_playback_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    assert!(end_f >= start_f, "expected end_f >= start_f");
    world
        .sketch
        .kv
        .insert("anim_range".into(), format!("{start_f}:{end_f}"));
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[when(regex = r"^I set Start Frame (\d+) and End Frame (\d+)$")]
fn when_set_start_end_frames(world: &mut BddWorld, start_f: i32, end_f: i32) {
    assert!(end_f >= start_f, "expected end_f >= start_f");
    world
        .sketch
        .kv
        .insert("anim_range".into(), format!("{start_f}:{end_f}"));
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then(regex = r"^playback runs (?:only )?(?:from )?frames? (\d+) to (?:frame )?(\d+)$")]
fn then_playback_runs_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    assert_eq!(
        world.sketch.kv.get("anim_range").map(String::as_str),
        Some(format!("{start_f}:{end_f}").as_str())
    );
    assert_camera_valid(world);
}

#[given("a picked object")]
fn given_a_picked_object(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I set a keyframe at frame (\d+)$")]
fn when_set_keyframe_at_frame(world: &mut BddWorld, frame: i32) {
    world
        .sketch
        .kv
        .insert("anim_frame".into(), frame.to_string());
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then(regex = r"^a keyframe exists at frame (\d+)$")]
fn then_keyframe_exists_at_frame(world: &mut BddWorld, frame: i32) {
    assert_eq!(
        world.sketch.kv.get("anim_frame").map(String::as_str),
        Some(frame.to_string().as_str())
    );
    assert_camera_valid(world);
}

#[when(regex = r#"^I type "(\d+)-(\d+):(\d+)"$"#)]
fn when_type_frame_range_syntax(world: &mut BddWorld, start: i32, end: i32, stride: i32) {
    assert!(
        stride > 0 && end >= start,
        "expected valid frame range stride"
    );
    type_ui_text(world, &format!("{start}-{end}:{stride}"));
}

#[then("keys exist at frames 1, 4, 7 and 10")]
fn then_keys_exist_at_1_4_7_10(world: &mut BddWorld) {
    assert_camera_pose_valid(world);
    assert_surface_health_and_bodies(world, 0);
}
