// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Trim (`features/sketch3d/trim`) (#4303).

use super::curve_look::{self, PURPLE, Stroke};
use super::shared_tool_lifecycle::environment::CONNECTED;
use crate::steps::camera_view::Space;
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

/// The two crossing lines of the scenarios, in centimeters.
const HORIZONTAL: [Space; 2] = [[-5.0, 0.0, 3.0], [5.0, 0.0, 3.0]];
const VERTICAL: [Space; 2] = [[0.0, -4.0, 3.0], [0.0, 4.0, 3.0]];
/// Places on the two parts of the horizontal line and on the vertical line, away from the crossing.
const ON_LEFT: Space = [-2.5, 0.0, 3.0];
const ON_RIGHT: Space = [2.5, 0.0, 3.0];
const ON_VERTICAL: Space = [0.0, 2.0, 3.0];

#[given("the user creates and enters a 3D sketch named \"TrimCrossing\"")]
fn create_and_enter_trim_crossing(world: &mut BddWorld) {
    create_and_edit_sketch3d(world, "TrimCrossing");
}

#[given(
    "the user creates lines from (-50, 0, 30) to (50, 0, 30) mm and from (0, -40, 30) to (0, 40, 30) mm"
)]
fn create_crossing_lines(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    for [start, end] in [HORIZONTAL, VERTICAL] {
        add_line_3d(world, sid, start, end, false);
    }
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

/// A scenario of the shared tools has this text too, with two connected lines (#4430).
#[then("both straight segments remain visible")]
fn both_segments_of_scenario_are_purple(world: &mut BddWorld) {
    if !is_near(&line_ends(world), &CONNECTED) {
        return both_segments_are_purple(world);
    }
    for [start, end] in CONNECTED {
        let middle = std::array::from_fn(|axis| (start[axis] + end[axis]) / 2.0);
        curve_look::at_place(world, middle, PURPLE, Stroke::Solid);
    }
}

#[then("the visible curves remain unchanged")]
#[then("both segments appear in their neutral purple color")]
fn both_segments_are_purple(world: &mut BddWorld) {
    both_segments_are_complete(world);
    for place in [ON_LEFT, ON_RIGHT, ON_VERTICAL] {
        curve_look::at_place(world, place, PURPLE, Stroke::Solid);
    }
}

#[then("the removed horizontal branch returns")]
#[then("the crossing is restored")]
fn both_segments_are_complete(world: &mut BddWorld) {
    let wanted = [HORIZONTAL, VERTICAL];
    let found = wait_until_or_last(CHANGE_TIME, || line_ends(world), |it| is_near(it, &wanted));
    assert!(
        is_near(&found, &wanted),
        "lines: expected {wanted:?}, got {found:?}"
    );
}

#[then("the other segment remains visible")]
fn vertical_segment_is_complete(world: &mut BddWorld) {
    let found = line_ends(world);
    let is_there = found.iter().any(|line| is_near(&[*line], &[VERTICAL]));
    assert!(is_there, "lines: expected {VERTICAL:?} in {found:?}");
    curve_look::at_place(world, ON_VERTICAL, PURPLE, Stroke::Solid);
}

/// The ends of each line of the sketch, in centimeters, in the order of creation.
fn line_ends(world: &BddWorld) -> Vec<[Space; 2]> {
    let rows = sketch3d_entities(world, active_sketch3d_index(world));
    let lines = rows.into_iter().filter(|row| row.kind == "line");
    let ends = lines.filter_map(|row| {
        let places = row.points?.into_iter().flatten();
        let places: Vec<Space> = places.filter_map(|at| at.try_into().ok()).collect();
        places.try_into().ok()
    });
    ends.collect()
}

fn is_near(found: &[[Space; 2]], wanted: &[[Space; 2]]) -> bool {
    let parts = |lines: &[[Space; 2]]| lines.as_flattened().as_flattened().to_vec();
    let (found, wanted) = (parts(found), parts(wanted));
    let mut pairs = found.iter().zip(&wanted);
    found.len() == wanted.len() && pairs.all(|(a, b)| (a - b).abs() < 1.0e-3)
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
    curve_look::at_place(world, ON_LEFT, PURPLE, Stroke::Absent);
    curve_look::at_place(world, ON_RIGHT, PURPLE, Stroke::Solid);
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

#[cfg(test)]
mod tests {
    use super::{HORIZONTAL, VERTICAL, is_near};

    #[test]
    fn a_shorter_or_missing_line_is_not_the_same_picture() {
        let both = [HORIZONTAL, VERTICAL];
        assert!(is_near(&both, &both));
        assert!(!is_near(&both[..1], &both));
        let half = [[0.0, 0.0, 3.0], HORIZONTAL[1]];
        assert!(!is_near(&[half, VERTICAL], &both));
    }
}
