// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_lines_b) Cucumber steps (#4306).

use super::symmetric_lines_a::{AXIS, DESCENDING, LOWER, relate_three_lines};
use super::symmetric_tool::{MARKS, SYMMETRIC};
use super::{common, relation_flow, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The end of the line `number` that is farther to the right in the view.
fn right_end(world: &BddWorld, number: usize) -> [f64; 2] {
    let ends = line_tool::ends(world, number);
    let pixels = pick::pixels_at(world, &ends);
    ends[usize::from(pixels[1][0] > pixels[0][0])]
}

#[when("the user right-clicks to open the first-selection context menu")]
#[when("the user right-clicks to open the second-selection context menu")]
fn right_click_constraint_context_menu(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    expect::menu_open(world, true);
}

#[then("Restart, Show Constraints and a Create Constraint submenu are visible")]
fn first_selection_context_menu_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Restart", "Show Constraints", "Create Constraint"]);
}

#[then("the first-selection stage remains active")]
fn first_selection_stage_remains_active(world: &mut BddWorld) {
    expect::menu_open(world, false);
    relation_tool::asks_first(world);
}

#[when("the user selects the recorded exposed endpoint")]
fn select_recorded_exposed_endpoint(world: &mut BddWorld) {
    let end = line_tool::ends(world, LOWER)[1];
    pick::click(world, Target::At(end));
}

#[then("Symmetric requests its second sketch element")]
fn symmetric_requests_second_element(world: &mut BddWorld) {
    relation_tool::asks_second(world);
}

#[then("Restart, Show Constraints, Create Constraint and Find In Browser are visible")]
fn second_selection_context_menu_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Restart",
            "Show Constraints",
            "Create Constraint",
            "Find In Browser",
        ],
    );
}

#[then("the selected point remains highlighted and second-element selection remains active")]
fn selected_point_and_second_stage_active(world: &mut BddWorld) {
    expect::menu_open(world, false);
    let end = line_tool::ends(world, LOWER)[1];
    pick::target_has_selection_color(world, Target::At(end), true);
    relation_tool::asks_second(world);
}

#[given(
    "the user applies Symmetric to the lower horizontal line and separate descending line about the upper axis, then deletes that relation while retaining the relocated geometry"
)]
fn given_apply_and_delete_three_line_symmetric(world: &mut BddWorld) {
    relate_three_lines(world);
    relation_flow::open_mark_menu_at_line(world, SYMMETRIC, DESCENDING);
    relation_tool::delete(world);
    relation_flow::has(world, SYMMETRIC, 0);
    trace::is_unchanged(world);
}

#[given(
    "the user starts Symmetric again and selects the exposed endpoint of the relocated line as the first element"
)]
fn given_start_symmetric_and_pick_relocated_endpoint(world: &mut BddWorld) {
    let end = line_tool::ends(world, LOWER)[1];
    relation_tool::select(world, SYMMETRIC, &[Target::At(end)]);
    relation_tool::asks_second(world);
}

#[when("the user clicks near the descending line's exposed right endpoint")]
fn click_near_descending_line_endpoint(world: &mut BddWorld) {
    let end = right_end(world, DESCENDING);
    pick::click(world, Target::At(end));
}

#[then("Symmetric requests a symmetry line")]
fn symmetric_requests_symmetry_line(world: &mut BddWorld) {
    relation_tool::asks_second(world);
    relation_flow::has(world, SYMMETRIC, 0);
}

#[then("the first point remains blue while the descending line is highlighted green")]
fn first_point_blue_descending_line_green(world: &mut BddWorld) {
    let end = line_tool::ends(world, LOWER)[1];
    pick::target_has_selection_color(world, Target::At(end), true);
    let line = line_tool::curve(world, DESCENDING);
    pick::target_is_green(world, line);
}

#[when("the user selects the upper axis line")]
fn select_upper_axis_line(world: &mut BddWorld) {
    let axis = line_tool::curve(world, AXIS);
    pick::click(world, axis);
}

#[then("relation glyphs appear and the command requests its first sketch element")]
fn relation_glyphs_and_first_element(world: &mut BddWorld) {
    relation_flow::has(world, SYMMETRIC, 1);
    relation_flow::marks_are(world, SYMMETRIC, MARKS);
    relation_tool::asks_first(world);
}

#[then("the relocated oblique segment is no longer visible in its preceding location")]
fn relocated_segment_moved(world: &mut BddWorld) {
    trace::has_moved(world, 1);
}

#[when("the user presses Escape and undo")]
fn symmetric_escape_and_undo(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
}

#[then("the preceding visible segment returns and the new glyphs disappear")]
fn preceding_segment_returns_and_glyphs_disappear(world: &mut BddWorld) {
    trace::is_reverted(world);
    relation_flow::has(world, SYMMETRIC, 0);
    relation_flow::marks_are(world, SYMMETRIC, 0);
}
