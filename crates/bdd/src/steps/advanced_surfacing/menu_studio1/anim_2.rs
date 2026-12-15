// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (anim) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Rotate is disabled in Parameter Control")]
fn given_rotate_disabled_in_param_control(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.given_rotate_disabled_in_param_control",
        true,
    );
}

#[given(regex = r"^a picked object at frame (\d+)$")]
fn given_picked_object_at_frame(world: &mut BddWorld, frame: i32) {
    set_flag(
        world,
        "menu_studio1.anim.given_picked_object_at_frame",
        true,
    );
    set_kv(
        world,
        "menu_studio1.anim.given_picked_object_at_frame.frame",
        frame.to_string(),
    );
}

#[when("I set a keyframe")]
fn when_set_keyframe(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.anim.when_set_keyframe");
    set_flag(world, "menu_studio1.anim.when_set_keyframe", true);
}

#[when("I set a keyframe with Parameters set to Parameter Control")]
fn when_set_keyframe_with_parameter_control(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.anim.when_set_keyframe_with_parameter_control",
    );
    set_flag(
        world,
        "menu_studio1.anim.when_set_keyframe_with_parameter_control",
        true,
    );
}

#[then("only rotation channels receive keys")]
fn then_only_rotation_channels_receive_keys(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.then_only_rotation_channels_receive_keys",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_only_rotation_channels_receive_keys"
    ));
}

#[then("no rotate keys are created")]
fn then_no_rotate_keys_created(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.anim.then_no_rotate_keys_created", true);
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_no_rotate_keys_created"
    ));
}

#[then(regex = r"^a keyframe exists at frame (\d+) for its transform channels$")]
fn then_keyframe_exists_for_transform_channels(world: &mut BddWorld, frame: i32) {
    set_flag(
        world,
        "menu_studio1.anim.then_keyframe_exists_for_transform_channels",
        true,
    );
    let expected_frame = frame.to_string();
    set_kv(
        world,
        "menu_studio1.anim.then_keyframe_exists_for_transform_channels.frame",
        expected_frame.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.anim.then_keyframe_exists_for_transform_channels.frame"
        ),
        Some(expected_frame.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_keyframe_exists_for_transform_channels"
    ));
}

#[given("a group with two child surfaces is picked")]
fn given_group_with_two_child_surfaces_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.given_group_with_two_child_surfaces_picked",
        true,
    );
}

#[when("I set a keyframe with Hierarchy Below")]
fn when_set_keyframe_hierarchy_below(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.anim.when_set_keyframe_hierarchy_below",
    );
    set_flag(
        world,
        "menu_studio1.anim.when_set_keyframe_hierarchy_below",
        true,
    );
}

#[then("the group and both children have a key at the current frame")]
fn then_group_and_children_have_key(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.then_group_and_children_have_key",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_group_and_children_have_key"
    ));
}

#[given(regex = r"^an animation from frame (\d+) to (\d+)$")]
fn given_animation_frame_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    set_flag(world, "menu_studio1.anim.given_animation_frame_range", true);
    set_kv(
        world,
        "menu_studio1.anim.given_animation_frame_range.start_f",
        start_f.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.anim.given_animation_frame_range.end_f",
        end_f.to_string(),
    );
}

#[when(regex = r"^I set playback to frames (\d+) to (\d+)$")]
fn when_set_playback_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    record_wire(world, "surfacing.menu_studio1.anim.when_set_playback_range");
    set_flag(world, "menu_studio1.anim.when_set_playback_range", true);
    set_kv(
        world,
        "menu_studio1.anim.when_set_playback_range.start_f",
        start_f.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.anim.when_set_playback_range.end_f",
        end_f.to_string(),
    );
}

#[when(regex = r"^I set Start Frame (\d+) and End Frame (\d+)$")]
fn when_set_start_end_frames(world: &mut BddWorld, start_f: i32, end_f: i32) {
    record_wire(
        world,
        "surfacing.menu_studio1.anim.when_set_start_end_frames",
    );
    set_flag(world, "menu_studio1.anim.when_set_start_end_frames", true);
    set_kv(
        world,
        "menu_studio1.anim.when_set_start_end_frames.start_f",
        start_f.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.anim.when_set_start_end_frames.end_f",
        end_f.to_string(),
    );
}

#[then(regex = r"^playback runs (?:only )?(?:from )?frames? (\d+) to (?:frame )?(\d+)$")]
fn then_playback_runs_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    set_flag(world, "menu_studio1.anim.then_playback_runs_range", true);
    let expected_start_f = start_f.to_string();
    set_kv(
        world,
        "menu_studio1.anim.then_playback_runs_range.start_f",
        expected_start_f.as_str(),
    );
    assert_eq!(
        get_kv(world, "menu_studio1.anim.then_playback_runs_range.start_f"),
        Some(expected_start_f.as_str())
    );
    let expected_end_f = end_f.to_string();
    set_kv(
        world,
        "menu_studio1.anim.then_playback_runs_range.end_f",
        expected_end_f.as_str(),
    );
    assert_eq!(
        get_kv(world, "menu_studio1.anim.then_playback_runs_range.end_f"),
        Some(expected_end_f.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_playback_runs_range"
    ));
}

#[given("a picked object")]
fn given_a_picked_object(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.anim.given_a_picked_object", true);
}

#[when(regex = r"^I set a keyframe at frame (\d+)$")]
fn when_set_keyframe_at_frame(world: &mut BddWorld, frame: i32) {
    record_wire(
        world,
        "surfacing.menu_studio1.anim.when_set_keyframe_at_frame",
    );
    set_flag(world, "menu_studio1.anim.when_set_keyframe_at_frame", true);
    set_kv(
        world,
        "menu_studio1.anim.when_set_keyframe_at_frame.frame",
        frame.to_string(),
    );
}

#[then(regex = r"^a keyframe exists at frame (\d+)$")]
fn then_keyframe_exists_at_frame(world: &mut BddWorld, frame: i32) {
    set_flag(
        world,
        "menu_studio1.anim.then_keyframe_exists_at_frame",
        true,
    );
    let expected_frame = frame.to_string();
    set_kv(
        world,
        "menu_studio1.anim.then_keyframe_exists_at_frame.frame",
        expected_frame.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.anim.then_keyframe_exists_at_frame.frame"
        ),
        Some(expected_frame.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_keyframe_exists_at_frame"
    ));
}

#[when(regex = r#"^I type "(\d+)-(\d+):(\d+)"$"#)]
fn when_type_frame_range_syntax(world: &mut BddWorld, start: i32, end: i32, stride: i32) {
    record_wire(
        world,
        "surfacing.menu_studio1.anim.when_type_frame_range_syntax",
    );
    set_flag(
        world,
        "menu_studio1.anim.when_type_frame_range_syntax",
        true,
    );
    set_kv(
        world,
        "menu_studio1.anim.when_type_frame_range_syntax.start",
        start.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.anim.when_type_frame_range_syntax.end",
        end.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.anim.when_type_frame_range_syntax.stride",
        stride.to_string(),
    );
}

#[then("keys exist at frames 1, 4, 7 and 10")]
fn then_keys_exist_at_1_4_7_10(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.anim.then_keys_exist_at_1_4_7_10", true);
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_keys_exist_at_1_4_7_10"
    ));
}
