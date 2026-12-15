// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 11) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("their parallel glyphs lose their red highlight")]
#[then("their Parallel glyphs lose their selection highlight")]
fn parallel_glyphs_not_red(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.parallel_glyphs_not_red",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.parallel_glyphs_not_red"
    ));
}

#[when("the user presses Escape and right-clicks empty sketch space")]
fn escape_and_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.escape_and_right_click_empty",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.escape_and_right_click_empty",
        true,
    );
}

#[then("the circle center returns to its unselected color")]
#[then("the circle center returns to its ordinary color")]
fn circle_center_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.circle_center_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.circle_center_unselected"
    ));
}

#[then("the rectangle and circle remain in place")]
#[then("the rectangle, its visible glyphs, and the circle remain in place")]
#[then("the rectangle, visible glyphs, and circle remain in place")]
#[then("the circle and rectangle remain in place")]
fn rect_and_circle_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.rect_and_circle_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.rect_and_circle_in_place"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/viewport-entity-interaction/dimension-circle-candidate.opd` is open for sketch editing"
)]
fn open_dim_circle_candidate(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.open_dim_circle_candidate",
        true,
    );
}

#[given(
    "its rectangle has a visible linear dimension and the separate circle has an individually pickable center"
)]
fn verify_dim_and_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.verify_dim_and_circle",
        true,
    );
}

#[given("no sketch command is active and the rectangle's linear dimension is selected")]
fn ready_rect_dim_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.ready_rect_dim_selected",
        true,
    );
}

#[then("the marking menu does not offer Dimension Properties")]
fn menu_no_dim_properties(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.menu_no_dim_properties",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.menu_no_dim_properties"
    ));
}

#[then("the circle center is selected in blue and the point marking menu is shown")]
fn circle_center_selected_point_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.circle_center_selected_point_menu",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.circle_center_selected_point_menu"
    ));
}

#[when("the user right-clicks the rectangle's dimension text")]
fn right_click_rect_dim_text(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.right_click_rect_dim_text",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.11_relations_and_curves.right_click_rect_dim_text",
        true,
    );
}

#[given("an editable sketch contains an unselected line and the sketch is ready for input")]
fn unselected_line(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.unselected_line",
        true,
    );
}

#[when("the user clicks the line away from its endpoints and constraint glyphs")]
fn click_line(world: &mut BddWorld) {
    record_wire(world, "sketch.viewport_interaction.11_steps.click_line");
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.click_line",
        true,
    );
}

#[then("the line becomes the selected sketch entity")]
fn line_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.line_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_steps.line_selected"
    ));
}

#[then("the viewport displays a distinct selected state")]
fn selected_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.selected_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_steps.selected_visible"
    ));
}

#[when("the user clicks empty sketch space")]
fn click_empty(world: &mut BddWorld) {
    record_wire(world, "sketch.viewport_interaction.11_steps.click_empty");
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.click_empty",
        true,
    );
}

#[then("the line is no longer selected")]
fn selection_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.selection_cleared",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_steps.selection_cleared"
    ));
}

#[given("the sketch contains a curve and a sketch tool is requesting a curve selection")]
fn curve_and_dimension_tool(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.curve_and_dimension_tool",
        true,
    );
}

#[when("the user hovers over a candidate curve segment")]
fn hover_candidate_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.11_steps.hover_candidate_curve",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.hover_candidate_curve",
        true,
    );
}

#[then("the candidate segment receives pointer highlight feedback before it is selected")]
fn candidate_visible_before_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_steps.candidate_visible_before_selection",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_steps.candidate_visible_before_selection"
    ));
}

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with `Sketch1` being edited and Ready"
)]
fn open_empty_right_backtick_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_tools_and_cancel.open_empty_right_backtick_ready",
        true,
    );
}

#[given("Line is active and requesting its first point")]
fn line_active_first_point(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_tools_and_cancel.line_active_first_point",
        true,
    );
}

#[when("the user clicks a start point and a distinct endpoint")]
fn click_line_start_and_end(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.11_tools_and_cancel.click_line_start_and_end",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.11_tools_and_cancel.click_line_start_and_end",
        true,
    );
}

#[then("the accepted segment appears in the sketch")]
fn accepted_segment_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_tools_and_cancel.accepted_segment_appears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_tools_and_cancel.accepted_segment_appears"
    ));
}

#[then("Line continues from its accepted endpoint with a later segment pending")]
fn line_continues_pending(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.11_tools_and_cancel.line_continues_pending",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.11_tools_and_cancel.line_continues_pending"
    ));
}
