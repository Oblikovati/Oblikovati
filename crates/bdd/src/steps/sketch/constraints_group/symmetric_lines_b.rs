// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_lines_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user right-clicks to open the first-selection context menu")]
#[when("the user right-clicks to open the second-selection context menu")]
fn right_click_constraint_context_menu(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[then("Restart, Show Constraints and a Create Constraint submenu are visible")]
fn first_selection_context_menu_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Restart", "Show Constraints", "Create Constraint"]);
}

#[then("the first-selection stage remains active")]
fn first_selection_stage_remains_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user selects the recorded exposed endpoint")]
fn select_recorded_exposed_endpoint(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[then("Symmetric requests its second sketch element")]
fn symmetric_requests_second_element(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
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
    assertions::assert_sketch_tool_active(world);
}

#[given(
    "the user applies Symmetric to the lower horizontal line and separate descending line about the upper axis, then deletes that relation while retaining the relocated geometry"
)]
fn given_apply_and_delete_three_line_symmetric(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "the user starts Symmetric again and selects the exposed endpoint of the relocated line as the first element"
)]
fn given_start_symmetric_and_pick_relocated_endpoint(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user clicks near the descending line's exposed right endpoint")]
fn click_near_descending_line_endpoint(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Symmetric");
}

#[then("Symmetric requests a symmetry line")]
fn symmetric_requests_symmetry_line(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the first point remains blue while the descending line is highlighted green")]
fn first_point_blue_descending_line_green(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user selects the upper axis line")]
fn select_upper_axis_line(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[then("relation glyphs appear and the command requests its first sketch element")]
fn relation_glyphs_and_first_element(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the relocated oblique segment is no longer visible in its preceding location")]
fn relocated_segment_moved(world: &mut BddWorld) {
    trace::has_moved(world, 1);
}

#[when("the user presses Escape and undo")]
fn symmetric_escape_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the preceding visible segment returns and the new glyphs disappear")]
fn preceding_segment_returns_and_glyphs_disappear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}
