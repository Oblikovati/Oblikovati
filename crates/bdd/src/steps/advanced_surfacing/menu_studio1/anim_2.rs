// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (anim) (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::create_set_of_panels,
            shared::{click_ui_widget, create_nurbs_primitive, start_named_tool},
            tool_windows::{
                assert_channels, assert_playback_range, choose_in_tool, enter, fill_tool, open_tool,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn create_picked_object(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "PickedObj");
    click_ui_widget(world, "PickedObj");
}

fn set_playback_range(world: &mut BddWorld, start: i32, end: i32) {
    let [start, end] = [start, end].map(|frame| frame.to_string());
    let range = [("Start Frame", &*start), ("End Frame", &*end)];
    fill_tool(world, "Playback Options", &range);
}

#[given("Rotate is disabled in Parameter Control")]
fn given_rotate_disabled_in_param_control(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ParamCtrlObj");
    open_tool(world, "Parameter Control");
    click_ui_widget(world, "Rotate");
    expect::widget_checked(world, &["Rotate"], false);
    click_ui_widget(world, "OK");
}

#[given(regex = r"^a picked object at frame (\d+)$")]
fn given_picked_object_at_frame(world: &mut BddWorld, frame: i32) {
    create_picked_object(world);
    enter(world, "Current Frame", &frame.to_string());
}

#[when("I set a keyframe")]
fn when_set_keyframe(world: &mut BddWorld) {
    start_named_tool(world, "Set Keyframe");
}

#[when("I set a keyframe with Parameters set to Parameter Control")]
fn when_set_keyframe_with_parameter_control(world: &mut BddWorld) {
    choose_in_tool(world, "Set Keyframe", "Parameters", "Parameter Control");
}

#[then("only rotation channels receive keys")]
fn then_only_rotation_channels_receive_keys(world: &mut BddWorld) {
    assert_channels(world, &["Rotate X"], &["Translate X", "Scale X"]);
}

#[then("no rotate keys are created")]
fn then_no_rotate_keys_created(world: &mut BddWorld) {
    assert_channels(
        world,
        &["Translate X"],
        &["Rotate X", "Rotate Y", "Rotate Z"],
    );
}

#[then(regex = r"^a keyframe exists at frame (\d+) for its transform channels$")]
fn then_keyframe_exists_for_transform_channels(world: &mut BddWorld, frame: i32) {
    let key = format!("Frame {frame}");
    assert_channels(world, &[&key, "Translate X", "Rotate X", "Scale X"], &[]);
}

#[given("a group with two child surfaces is picked")]
fn given_group_with_two_child_surfaces_picked(world: &mut BddWorld) {
    let children = ["GroupChildA", "GroupChildB"];
    create_set_of_panels(world, "AnimatedGroup", &children);
    click_ui_widget(world, "AnimatedGroup");
}

#[when("I set a keyframe with Hierarchy Below")]
fn when_set_keyframe_hierarchy_below(world: &mut BddWorld) {
    choose_in_tool(world, "Set Keyframe", "Hierarchy", "Below");
}

#[then("the group and both children have a key at the current frame")]
fn then_group_and_children_have_key(world: &mut BddWorld) {
    assert_channels(world, &["AnimatedGroup", "GroupChildA", "GroupChildB"], &[]);
}

#[given(regex = r"^an animation from frame (\d+) to (\d+)$")]
fn given_animation_frame_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    set_playback_range(world, start_f, end_f);
}

#[when(regex = r"^I set playback to frames (\d+) to (\d+)$")]
fn when_set_playback_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    set_playback_range(world, start_f, end_f);
}

#[when(regex = r"^I set Start Frame (\d+) and End Frame (\d+)$")]
fn when_set_start_end_frames(world: &mut BddWorld, start_f: i32, end_f: i32) {
    set_playback_range(world, start_f, end_f);
}

#[then(regex = r"^playback runs (?:only )?(?:from )?frames? (\d+) to (?:frame )?(\d+)$")]
fn then_playback_runs_range(world: &mut BddWorld, start_f: i32, end_f: i32) {
    assert_playback_range(world, f64::from(start_f), f64::from(end_f));
}

#[given("a picked object")]
fn given_a_picked_object(world: &mut BddWorld) {
    create_picked_object(world);
}

#[when(regex = r"^I set a keyframe at frame (\d+)$")]
fn when_set_keyframe_at_frame(world: &mut BddWorld, frame: i32) {
    fill_tool(world, "Set Keyframe At", &[("Frames", &frame.to_string())]);
}

#[then(regex = r"^a keyframe exists at frame (\d+)$")]
fn then_keyframe_exists_at_frame(world: &mut BddWorld, frame: i32) {
    assert_channels(world, &[&format!("Frame {frame}")], &[]);
}

#[when(regex = r#"^I type "(\d+)-(\d+):(\d+)"$"#)]
fn when_type_frame_range_syntax(world: &mut BddWorld, start: i32, end: i32, stride: i32) {
    let frames = format!("{start}-{end}:{stride}");
    fill_tool(world, "Set Keyframe At", &[("Frames", &frames)]);
}

#[then("keys exist at frames 1, 4, 7 and 10")]
fn then_keys_exist_at_1_4_7_10(world: &mut BddWorld) {
    let keys = ["Frame 1", "Frame 4", "Frame 7", "Frame 10"];
    assert_channels(world, &keys, &["Frame 2", "Frame 5"]);
}
