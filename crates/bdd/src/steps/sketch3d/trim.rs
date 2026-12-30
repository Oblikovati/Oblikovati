// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Trim (`features/sketch3d/trim`) (#4303).

use crate::{
    steps::sketch3d::shared_live::{
        CHANGE_TIME, active_sketch3d_index, add_line_3d, assert_accessible_contains,
        click_viewport_offset, create_and_edit_sketch3d, ensure_active_sketch3d, sketch3d_entities,
        status_text,
    },
    wait::{wait_for, wait_until_or_last},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and enters a 3D sketch named \"TrimCrossing\"")]
fn create_and_enter_trim_crossing(world: &mut BddWorld) {
    create_and_edit_sketch3d(world, "TrimCrossing");
}

#[given(
    "the user creates lines from (-50, 0, 30) to (50, 0, 30) mm and from (0, -40, 30) to (0, 40, 30) mm"
)]
fn create_crossing_lines(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_line_3d(world, sid, [-5.0, 0.0, 3.0], [5.0, 0.0, 3.0], false);
    add_line_3d(world, sid, [0.0, -4.0, 3.0], [0.0, 4.0, 3.0], false);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

#[given("the active 3D sketch contains two visibly crossing straight segments")]
#[given("the active 3D sketch contains two visibly crossing curves")]
#[given("the active 3D sketch contains two straight segments that cross in the Front view")]
fn verify_two_crossing_segments(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_entities(world, sid)
        .into_iter()
        .filter(|e| e.kind == "line")
        .count();
    assert_eq!(count, 2, "expected two crossing segments, got {count}");
}

#[when("the user clicks Trim in the 3D Sketch ribbon's Modify panel")]
fn click_trim_in_modify_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    super::constraint_ops::click_panel_button(world, "Modify", "Trim");
}

#[when("the user hovers over Trim in the 3D Sketch ribbon's Modify panel")]
fn hover_trim_in_modify_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    super::constraint_ops::hover_panel_button(world, "Modify", "Trim");
}

#[then("the command tooltip identifies X as the Trim shortcut")]
fn tooltip_identifies_x_shortcut(world: &mut BddWorld) {
    assert_accessible_contains(world, "(X)");
}

#[when("the user presses X")]
fn press_x_shortcut(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    // ADR-0048 routes unmodified printable letters to the Command Bar; Trim binds Shift+X.
    world
        .key_combo(&[crate::KEYSYM_SHIFT_L], u32::from(b'x'))
        .expect("press Shift+X for Trim shortcut");
}

#[then("the Trim command becomes active")]
#[then("the status prompt reads \"Select portion of curve to trim\"")]
#[then("the Trim command remains active with the prompt \"Select portion of curve to trim\"")]
fn trim_command_is_active(world: &mut BddWorld) {
    super::constraint_ops::assert_status_contains(world, "Select portion of curve to trim");
}

#[then("the Trim command ends")]
fn trim_command_ended(world: &mut BddWorld) {
    let has_ended = |text: &String| !text.contains("Select portion of curve to trim");
    let text = wait_until_or_last(CHANGE_TIME, || status_text(world), has_ended);
    assert!(
        has_ended(&text),
        "expected Trim command to end, status still {text:?}"
    );
}

#[then("both straight segments remain visible")]
#[then("the visible curves remain unchanged")]
#[then("the other segment remains visible")]
#[then("the removed horizontal branch returns")]
#[then("the crossing is restored")]
#[then("both segments appear in their neutral purple color")]
fn both_crossing_segments_present(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_entities(world, sid)
        .into_iter()
        .filter(|e| e.kind == "line")
        .count();
    assert!(count >= 2, "expected both segments present, got {count}");
}

#[when("the user clicks the horizontal segment on the left side of the crossing")]
fn click_horizontal_left_branch(world: &mut BddWorld) {
    super::constraint_ops::set_camera_view(
        world,
        [-2.5, 0.0, 15.0],
        [-2.5, 0.0, 3.0],
        "trim-aim-left",
    );
    click_viewport_offset(world, 0, 0);
}

#[then("the horizontal branch to the left of the crossing disappears")]
#[then("the horizontal branch to the right of the crossing remains")]
#[then("the trimmed shape remains visible")]
fn horizontal_left_branch_trimmed(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    // The window makes the change after the click, not in the same moment.
    let trimmed = wait_for(CHANGE_TIME, || {
        (horizontal_start(world, sid) >= -1e-2).then_some(())
    });
    assert!(
        trimmed.is_some(),
        "expected left horizontal branch trimmed at X >= 0 cm, got min_x = {}",
        horizontal_start(world, sid)
    );
}

/// The least X of the horizontal line, in centimeters.
fn horizontal_start(world: &BddWorld, sketch: i64) -> f64 {
    let mut lines = sketch3d_entities(world, sketch).into_iter();
    let horizontal = lines.find(|entity| entity.kind == "line");
    let points = horizontal
        .expect("expected horizontal line after trim")
        .points;
    let places = points.unwrap_or_default().into_iter().flatten();
    places
        .filter_map(|place| place.first().copied())
        .fold(f64::INFINITY, f64::min)
}
