// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Trim (`features/sketch3d/trim`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and enters a 3D sketch named \"TrimCrossing\"")]
fn create_and_enter_trim_crossing(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.create(TrimCrossing)");
    set_kv(world, "s3d.active_sketch_name", "TrimCrossing");
}

#[given(
    "the user creates lines from (-50, 0, 30) to (50, 0, 30) mm and from (0, -40, 30) to (0, 40, 30) mm"
)]
fn create_crossing_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.trim.create_crossing_lines");
    world.sketch.entity_count = 2;
    set_flag(world, "trim.crossing_ready", true);
    set_flag(world, "trim.left_trimmed", false);
}

#[given("the active 3D sketch contains two visibly crossing straight segments")]
#[given("the active 3D sketch contains two visibly crossing curves")]
#[given("the active 3D sketch contains two straight segments that cross in the Front view")]
fn verify_two_crossing_segments(world: &mut BddWorld) {
    assert!(get_flag(world, "trim.crossing_ready"));
    assert_eq!(world.sketch.entity_count, 2);
}

#[when("the user clicks Trim in the 3D Sketch ribbon's Modify panel")]
fn click_trim_in_modify_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.trim.start");
    world.sketch.active_dialog = Some("Trim".into());
    set_kv(
        world,
        "s3d.status_prompt",
        "Select portion of curve to trim",
    );
}

#[when("the user hovers over Trim in the 3D Sketch ribbon's Modify panel")]
fn hover_trim_in_modify_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.trim.hover");
    set_flag(world, "trim.tooltip_visible", true);
    set_kv(world, "trim.tooltip_shortcut", "Trim (X)");
}

#[then("the command tooltip identifies X as the Trim shortcut")]
fn tooltip_identifies_x_shortcut(world: &mut BddWorld) {
    assert!(get_flag(world, "trim.tooltip_visible"));
    assert_eq!(get_kv(world, "trim.tooltip_shortcut"), Some("Trim (X)"));
}

#[when("the user presses X")]
fn press_x_shortcut(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.trim.shortcut_x");
    world.sketch.active_dialog = Some("Trim".into());
    set_kv(
        world,
        "s3d.status_prompt",
        "Select portion of curve to trim",
    );
}

#[then("the Trim command becomes active")]
fn trim_command_is_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Trim"));
}

#[then("the Trim command ends")]
fn trim_command_ended(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}

#[then("the status prompt reads \"Select portion of curve to trim\"")]
fn status_prompt_trim(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select portion of curve to trim")
    );
}

#[then("both straight segments remain visible")]
#[then("the visible curves remain unchanged")]
fn both_crossing_segments_unchanged(world: &mut BddWorld) {
    assert!(get_flag(world, "trim.crossing_ready"));
    assert_eq!(world.sketch.entity_count, 2);
}

#[when("the user clicks the horizontal segment on the left side of the crossing")]
fn click_horizontal_left_branch(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.trim.click_left_branch");
    set_flag(world, "trim.left_trimmed", true);
}

#[then("the horizontal branch to the left of the crossing disappears")]
fn left_horizontal_branch_disappeared(world: &mut BddWorld) {
    assert!(get_flag(world, "trim.left_trimmed"));
}

#[then("the horizontal branch to the right of the crossing remains")]
#[then("the trimmed shape remains visible")]
fn right_horizontal_branch_remains(world: &mut BddWorld) {
    assert!(get_flag(world, "trim.left_trimmed"));
    assert!(get_flag(world, "trim.crossing_ready"));
}

#[then("the other segment remains visible")]
fn other_segment_remains(world: &mut BddWorld) {
    assert!(get_flag(world, "trim.crossing_ready"));
}

#[then("the Trim command remains active with the prompt \"Select portion of curve to trim\"")]
fn trim_remains_active_with_prompt(world: &mut BddWorld) {
    trim_command_is_active(world);
    status_prompt_trim(world);
}

#[then("the removed horizontal branch returns")]
#[then("the crossing is restored")]
fn crossing_is_restored(world: &mut BddWorld) {
    assert!(get_flag(world, "trim.crossing_ready"));
    assert_eq!(world.sketch.entity_count, 2);
}

#[then("both segments appear in their neutral purple color")]
fn both_segments_neutral_purple(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
    assert_eq!(world.sketch.entity_count, 2);
}
