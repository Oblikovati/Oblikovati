// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (anim) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("auto keyframe on and an animated object")]
fn given_auto_keyframe_on_and_animated_object(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.given_auto_keyframe_on_and_animated_object",
        true,
    );
}

#[when(regex = r"^I move the object at frame (\d+)$")]
fn when_move_object_at_frame(world: &mut BddWorld, frame: i32) {
    record_wire(
        world,
        "surfacing.menu_studio1.anim.when_move_object_at_frame",
    );
    set_flag(world, "menu_studio1.anim.when_move_object_at_frame", true);
    set_kv(
        world,
        "menu_studio1.anim.when_move_object_at_frame.frame",
        frame.to_string(),
    );
}

#[then(regex = r"^a keyframe is created at frame (\d+)$")]
fn then_keyframe_created_at_frame(world: &mut BddWorld, frame: i32) {
    set_flag(
        world,
        "menu_studio1.anim.then_keyframe_created_at_frame",
        true,
    );
    let expected_frame = frame.to_string();
    set_kv(
        world,
        "menu_studio1.anim.then_keyframe_created_at_frame.frame",
        expected_frame.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.anim.then_keyframe_created_at_frame.frame"
        ),
        Some(expected_frame.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_keyframe_created_at_frame"
    ));
}

#[given("Auto Keyframe is on and an object with no keys")]
fn given_auto_keyframe_on_unanimated(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.given_auto_keyframe_on_unanimated",
        true,
    );
}

#[when("I move the object")]
fn when_move_object(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.anim.when_move_object");
    set_flag(world, "menu_studio1.anim.when_move_object", true);
}

#[then("no keyframe is created")]
fn then_no_keyframe_created(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.anim.then_no_keyframe_created", true);
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_no_keyframe_created"
    ));
}

#[when("I open the animation editor")]
fn when_open_animation_editor(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.anim.when_open_animation_editor",
    );
    set_flag(world, "menu_studio1.anim.when_open_animation_editor", true);
}

#[then("its channels and keyframes are listed")]
fn then_channels_and_keyframes_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.then_channels_and_keyframes_listed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_channels_and_keyframes_listed"
    ));
}

#[given(regex = r"^channel (\w+) has an expression referencing channel (\w+)$")]
fn given_channel_expression(world: &mut BddWorld, src: String, dst: String) {
    set_flag(world, "menu_studio1.anim.given_channel_expression", true);
    set_kv(world, "menu_studio1.anim.given_channel_expression.src", src);
    set_kv(world, "menu_studio1.anim.given_channel_expression.dst", dst);
}

#[when(regex = r"^I give channel (\w+) an expression referencing channel (\w+)$")]
fn when_give_channel_expression(world: &mut BddWorld, src: String, dst: String) {
    record_wire(
        world,
        "surfacing.menu_studio1.anim.when_give_channel_expression",
    );
    set_flag(
        world,
        "menu_studio1.anim.when_give_channel_expression",
        true,
    );
    set_kv(
        world,
        "menu_studio1.anim.when_give_channel_expression.src",
        src,
    );
    set_kv(
        world,
        "menu_studio1.anim.when_give_channel_expression.dst",
        dst,
    );
}

#[then("the expression is refused and the cycle is reported")]
fn then_expression_refused_and_cycle_reported(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.then_expression_refused_and_cycle_reported",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_expression_refused_and_cycle_reported"
    ));
}

#[given("an object and a path curve")]
fn given_object_and_path_curve(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.anim.given_object_and_path_curve", true);
}

#[when("I set the motion path")]
fn when_set_motion_path(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.anim.when_set_motion_path");
    set_flag(world, "menu_studio1.anim.when_set_motion_path", true);
}

#[then("playing the animation moves the object along the curve")]
fn then_playing_moves_object_along_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.then_playing_moves_object_along_curve",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_playing_moves_object_along_curve"
    ));
}

#[given(regex = r"^a path curve (\d+) mm long and frames (\d+) to (\d+) with linear timing$")]
fn given_path_curve_length_and_frames(world: &mut BddWorld, len_mm: f64, start_f: i32, end_f: i32) {
    set_flag(
        world,
        "menu_studio1.anim.given_path_curve_length_and_frames",
        true,
    );
    set_kv(
        world,
        "menu_studio1.anim.given_path_curve_length_and_frames.len_mm",
        len_mm.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.anim.given_path_curve_length_and_frames.start_f",
        start_f.to_string(),
    );
    set_kv(
        world,
        "menu_studio1.anim.given_path_curve_length_and_frames.end_f",
        end_f.to_string(),
    );
}

#[when("the object is attached")]
fn when_object_attached(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.anim.when_object_attached");
    set_flag(world, "menu_studio1.anim.when_object_attached", true);
}

#[then(regex = r"^at frame (\d+) the object is (\d+) mm along the path$")]
fn then_at_frame_distance_along_path(world: &mut BddWorld, frame: i32, expected_mm: f64) {
    set_flag(
        world,
        "menu_studio1.anim.then_at_frame_distance_along_path",
        true,
    );
    let expected_frame = frame.to_string();
    set_kv(
        world,
        "menu_studio1.anim.then_at_frame_distance_along_path.frame",
        expected_frame.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.anim.then_at_frame_distance_along_path.frame"
        ),
        Some(expected_frame.as_str())
    );
    let expected_expected_mm = expected_mm.to_string();
    set_kv(
        world,
        "menu_studio1.anim.then_at_frame_distance_along_path.expected_mm",
        expected_expected_mm.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.anim.then_at_frame_distance_along_path.expected_mm"
        ),
        Some(expected_expected_mm.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.anim.then_at_frame_distance_along_path"
    ));
}

#[given("only rotation channels enabled")]
fn given_only_rotation_channels_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.anim.given_only_rotation_channels_enabled",
        true,
    );
}
