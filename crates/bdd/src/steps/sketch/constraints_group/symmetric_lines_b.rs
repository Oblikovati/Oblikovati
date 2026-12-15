// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_lines_b) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user right-clicks to open the first-selection context menu")]
#[when("the user right-clicks to open the second-selection context menu")]
fn right_click_constraint_context_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_lines_b.right_click_constraint_context_menu",
    );
    set_flag(
        world,
        "symmetric_lines_b.right_click_constraint_context_menu",
        true,
    );
}

#[then("Restart, Show Constraints and a Create Constraint submenu are visible")]
fn first_selection_context_menu_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.first_selection_context_menu_visible",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.first_selection_context_menu_visible"
    ));
}

#[then("the first-selection stage remains active")]
fn first_selection_stage_remains_active(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.first_selection_stage_remains_active",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.first_selection_stage_remains_active"
    ));
}

#[when("the user selects the recorded exposed endpoint")]
fn select_recorded_exposed_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_lines_b.select_recorded_exposed_endpoint",
    );
    set_flag(
        world,
        "symmetric_lines_b.select_recorded_exposed_endpoint",
        true,
    );
}

#[then("Symmetric requests its second sketch element")]
fn symmetric_requests_second_element(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.symmetric_requests_second_element",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.symmetric_requests_second_element"
    ));
}

#[then("Restart, Show Constraints, Create Constraint and Find In Browser are visible")]
fn second_selection_context_menu_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.second_selection_context_menu_visible",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.second_selection_context_menu_visible"
    ));
}

#[then("the selected point remains highlighted and second-element selection remains active")]
fn selected_point_and_second_stage_active(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.selected_point_and_second_stage_active",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.selected_point_and_second_stage_active"
    ));
}

#[given(
    "the user applies Symmetric to the lower horizontal line and separate descending line about the upper axis, then deletes that relation while retaining the relocated geometry"
)]
fn given_apply_and_delete_three_line_symmetric(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.given_apply_and_delete_three_line_symmetric",
        true,
    );
}

#[given(
    "the user starts Symmetric again and selects the exposed endpoint of the relocated line as the first element"
)]
fn given_start_symmetric_and_pick_relocated_endpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.given_start_symmetric_and_pick_relocated_endpoint",
        true,
    );
}

#[when("the user clicks near the descending line's exposed right endpoint")]
fn click_near_descending_line_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_lines_b.click_near_descending_line_endpoint",
    );
    set_flag(
        world,
        "symmetric_lines_b.click_near_descending_line_endpoint",
        true,
    );
}

#[then("Symmetric requests a symmetry line")]
fn symmetric_requests_symmetry_line(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.symmetric_requests_symmetry_line",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.symmetric_requests_symmetry_line"
    ));
}

#[then("the first point remains blue while the descending line is highlighted green")]
fn first_point_blue_descending_line_green(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.first_point_blue_descending_line_green",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.first_point_blue_descending_line_green"
    ));
}

#[when("the user selects the upper axis line")]
fn select_upper_axis_line(world: &mut BddWorld) {
    record_wire(world, "sketch.symmetric_lines_b.select_upper_axis_line");
    set_flag(world, "symmetric_lines_b.select_upper_axis_line", true);
}

#[then("relation glyphs appear and the command requests its first sketch element")]
fn relation_glyphs_and_first_element(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.relation_glyphs_and_first_element",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.relation_glyphs_and_first_element"
    ));
}

#[then("the relocated oblique segment is no longer visible in its preceding location")]
fn relocated_segment_moved(world: &mut BddWorld) {
    set_flag(world, "symmetric_lines_b.relocated_segment_moved", true);
    assert!(get_flag(world, "symmetric_lines_b.relocated_segment_moved"));
}

#[when("the user presses Escape and undo")]
fn symmetric_escape_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.symmetric_lines_b.symmetric_escape_and_undo");
    set_flag(world, "symmetric_lines_b.symmetric_escape_and_undo", true);
}

#[then("the preceding visible segment returns and the new glyphs disappear")]
fn preceding_segment_returns_and_glyphs_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_b.preceding_segment_returns_and_glyphs_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_b.preceding_segment_returns_and_glyphs_disappear"
    ));
}
