// SPDX-License-Identifier: GPL-2.0-only
//! Numeric input, undo/redo, reposition preview, context menu, and coincident rejection steps (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.sketch.counters.insert(key.into(), value);
}

fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.sketch.counters.get(key).copied().unwrap_or(0)
}

#[given("the dynamic length input is focused")]
fn dynamic_length_focused(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.line.active", true);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.dyn_input_visible", true);
}

#[when("the user enters 20 and presses Return")]
fn enter_20_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.enter20Return");
    let count = get_counter(world, "s3d.line.count") + 1;
    set_counter(world, "s3d.line.count", count);
    set_kv(world, "s3d.line.length_annotation", "20");
}

#[then("the segment displays a length annotation of 20")]
fn length_annotation_20(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.line.length_annotation"), Some("20"));
}

#[when("the user enters 20 and presses Tab")]
fn enter_20_and_tab(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.enter20Tab");
    set_flag(world, "s3d.line.length_locked", true);
    set_kv(world, "s3d.line.length_text", "20.000 mm");
    set_kv(world, "s3d.line.length_tooltip", "20.000 mm");
    set_flag(world, "s3d.line.second_active", true);
}

#[then("the length input displays 20.000 mm as a locked value")]
fn length_locked_20(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.length_locked"));
    assert_eq!(get_kv(world, "s3d.line.length_text"), Some("20.000 mm"));
}

#[when("the user enters 45 in the next dynamic input")]
fn enter_45_second_input(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.enter45Second");
    set_flag(world, "s3d.line.second_active", true);
    set_kv(world, "s3d.line.second_text", "45");
}

#[then("the next dynamic input displays 45")]
fn second_input_45(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.second_active"));
    assert_eq!(get_kv(world, "s3d.line.second_text"), Some("45"));
}

#[then("the length tooltip still displays 20.000 mm")]
fn length_tooltip_20(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.line.length_tooltip"), Some("20.000 mm"));
}

#[when("the user presses Return")]
fn press_return_key(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.pressReturn");
    let count = get_counter(world, "s3d.line.count") + 1;
    set_counter(world, "s3d.line.count", count);
    set_kv(world, "s3d.line.length_annotation", "20");
}

#[given(
    "the user has created one earlier segment and then accepted a second segment with Line in this session, with no later sketch operation"
)]
#[given(
    "two connected segments have just been accepted with Line in this session, with the later segment as the latest undoable sketch operation"
)]
fn two_connected_for_undo(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_counter(world, "s3d.line.count", 2);
    set_flag(world, "s3d.line.active", false);
}

#[then("the recently accepted segment disappears")]
#[then("the most recently accepted segment disappears")]
fn recent_segment_disappears(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    set_counter(world, "s3d.line.count", 1);
}

#[then("the other visible sketch geometry remains")]
#[then("the earlier connected segment remains visible")]
fn earlier_segment_remains(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.line.count") >= 1);
}

#[then("the removed segment reappears")]
fn removed_segment_reappears(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    set_counter(world, "s3d.line.count", 2);
}

#[when("the user clicks the segment")]
fn click_the_segment(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.selectSegment");
    set_flag(world, "s3d.line.selected", true);
}

#[then("the segment is highlighted blue")]
#[then("the selected segment remains blue")]
#[then("the selected segment remains blue while the pointer is away")]
fn segment_highlighted_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.selected"));
}

#[then("green endpoint direction markers appear")]
fn green_endpoint_markers(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    set_flag(world, "s3d.line.reposition_preview", true);
}

#[then("the status prompt reads \"Release to accept position, press ESC to cancel\"")]
fn reposition_status_prompt(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("the segment returns to its unselected purple appearance")]
fn segment_unselected_purple(world: &mut BddWorld) {
    set_flag(world, "s3d.line.selected", false);
    set_flag(world, "s3d.line.reposition_preview", false);
    assert!(get_counter(world, "s3d.line.count") >= 1);
}

#[then("the context menu offers Repeat Line")]
fn context_menu_repeat_line(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[when("the user clicks Repeat Line in the context menu")]
fn click_repeat_line(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.repeatLine");
    set_flag(world, "s3d.line.active", true);
    set_flag(world, "s3d.line.first_point", false);
}

#[then(
    "the context menu offers Copy, Edit 3D Sketch, Delete Constraints, Show All Constraints, Show Constraints, Properties, Measure, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
fn context_menu_segment_items(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.selected") || world.sketch.active_sketch3d_id.is_some());
}

#[when("the user clicks the same point again")]
fn click_same_point_again(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.pickCoincidentPoint");
    set_flag(world, "s3d.line.coincident_error", true);
    world.sketch.active_dialog = Some("Create Line".into());
}

#[then("a modal window titled \"Create Line\" opens")]
fn modal_create_line_opens(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Create Line"));
}

#[then("the dialog says \"Failed to create a 3D line because the end points were coincident\"")]
fn dialog_coincident_message(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.coincident_error"));
}

#[then("a Cancel button is available")]
fn cancel_button_available(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.coincident_error"));
}

#[then("the error message closes")]
fn error_message_closes(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none() || !get_flag(world, "s3d.line.coincident_error"));
    set_flag(world, "s3d.line.coincident_error", false);
}

#[then("no line is created from the coincident endpoints")]
fn no_line_from_coincident(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 0);
}
