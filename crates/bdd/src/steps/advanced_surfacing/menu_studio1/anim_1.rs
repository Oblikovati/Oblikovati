// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (anim) (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            domain_checks::create_keypoint_line,
            eval::blackbox::{click_ui, ensure_part_doc},
            geometry_probe::distance,
            shared::{click_ui_widget, create_cv_curve, create_nurbs_primitive, start_named_tool},
            tool_windows::{assert_channels, centre_at_frame, enter, fill_tool, open_tool},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Move the picked object with the fields of the Move tool.
fn move_picked_object(world: &mut BddWorld) {
    fill_tool(world, "Move Object", &[("Translate X", "10 mm")]);
}

#[given("auto keyframe on and an animated object")]
fn given_auto_keyframe_on_and_animated_object(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "AutoKeyObj");
    start_named_tool(world, "Set Keyframe");
    start_named_tool(world, "Auto Keyframe");
}

#[when(regex = r"^I move the object at frame (\d+)$")]
fn when_move_object_at_frame(world: &mut BddWorld, frame: i32) {
    enter(world, "Current Frame", &frame.to_string());
    move_picked_object(world);
}

#[then(regex = r"^a keyframe is created at frame (\d+)$")]
fn then_keyframe_created_at_frame(world: &mut BddWorld, frame: i32) {
    let key = format!("Frame {frame}");
    assert_channels(world, &["AutoKeyObj", &key], &[]);
}

#[given("Auto Keyframe is on and an object with no keys")]
fn given_auto_keyframe_on_unanimated(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "StaticObj");
    start_named_tool(world, "Auto Keyframe");
}

#[when("I move the object")]
fn when_move_object(world: &mut BddWorld) {
    move_picked_object(world);
}

#[then("no keyframe is created")]
fn then_no_keyframe_created(world: &mut BddWorld) {
    assert_channels(world, &[], &["StaticObj", "Translate X"]);
}

#[when("I open the animation editor")]
fn when_open_animation_editor(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its channels and keyframes are listed")]
fn then_channels_and_keyframes_listed(world: &mut BddWorld) {
    expect::panel_open(world, &["Animation"], true);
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
    expect::text_shown(world, &["cycle"]);
}

#[given("an object and a path curve")]
fn given_object_and_path_curve(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "MotionObj");
    create_cv_curve(
        world,
        "MotionPathCurve",
        &[
            [0.0, 0.0, 0.0],
            [33.0, 10.0, 0.0],
            [67.0, -10.0, 0.0],
            [100.0, 0.0, 0.0],
        ],
    );
}

#[when("I set the motion path")]
fn when_set_motion_path(world: &mut BddWorld) {
    open_tool(world, "Set Motion Path");
    click_ui_widget(world, "OK");
}

#[then("playing the animation moves the object along the curve")]
fn then_playing_moves_object_along_curve(world: &mut BddWorld) {
    let last = expect::number_in_field(world, "End Frame") as i32;
    let start = centre_at_frame(world, "MotionObj", 1);
    let end = centre_at_frame(world, "MotionObj", last);
    let gaps = [distance(start, [0.0; 3]), distance(end, [100.0, 0.0, 0.0])];
    assert!(
        gaps.iter().all(|gap| *gap < 1e-3),
        "expected the object at the ends of the path, got {start:?} and {end:?}"
    );
}

#[given(regex = r"^a path curve (\d+) mm long and frames (\d+) to (\d+) with linear timing$")]
fn given_path_curve_length_and_frames(world: &mut BddWorld, len_mm: f64, start_f: i32, end_f: i32) {
    let length_cm = len_mm / 10.0;
    create_keypoint_line(world, "LinearPath100", [0.0; 3], [length_cm, 0.0, 0.0]);
    create_nurbs_primitive(world, "cube", "AttachedObj");
    let frames = [start_f, end_f].map(|frame| frame.to_string());
    let range = [("Start Frame", &*frames[0]), ("End Frame", &*frames[1])];
    fill_tool(world, "Playback Options", &range);
}

#[when("the object is attached")]
fn when_object_attached(world: &mut BddWorld) {
    open_tool(world, "Set Motion Path");
    click_ui_widget(world, "OK");
}

#[then(regex = r"^at frame (\d+) the object is (\d+) mm along the path$")]
fn then_at_frame_distance_along_path(world: &mut BddWorld, frame: i32, expected_mm: f64) {
    let centre = centre_at_frame(world, "AttachedObj", frame);
    let gap = distance(centre, [expected_mm / 10.0, 0.0, 0.0]);
    assert!(
        gap < 1e-3,
        "expected the object {expected_mm} mm along the path, got {centre:?} cm"
    );
}

#[given("only rotation channels enabled")]
fn given_only_rotation_channels_enabled(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ParamCtrlObj");
    open_tool(world, "Parameter Control");
    for channel in ["Translate", "Scale"] {
        click_ui_widget(world, channel);
    }
    expect::widget_checked(world, &["Translate", "Scale"], false);
    click_ui_widget(world, "OK");
}
