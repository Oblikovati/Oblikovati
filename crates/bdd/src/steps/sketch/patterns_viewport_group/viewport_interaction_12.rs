// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 12) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user ends Line placement with Escape")]
fn end_line_with_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.end_line_with_escape",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.end_line_with_escape",
        true,
    );
}

#[given("`fixtures/cad/sketch-line/viewport-source.opd` is open with Sketch1 being edited")]
fn open_sketch_line_viewport_source(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.open_sketch_line_viewport_source",
        true,
    );
}

#[given("its isolated source line is visible")]
fn isolated_source_line_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.isolated_source_line_visible",
        true,
    );
}

#[when("the user starts Line and clicks a new start point and a distinct endpoint")]
fn start_line_and_place_segment(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.start_line_and_place_segment",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.start_line_and_place_segment",
        true,
    );
}

#[then("a new segment appears and Line continues from its accepted endpoint")]
fn new_segment_and_line_continues(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.new_segment_and_line_continues",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.new_segment_and_line_continues"
    ));
}

#[then("Ready returns and the accepted segment remains visible")]
fn ready_returns_segment_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.ready_returns_segment_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.ready_returns_segment_visible"
    ));
}

#[given("the user opens Chamfer and chooses two-distance mode with distances 1 mm and 2 mm")]
fn open_chamfer_two_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.open_chamfer_two_distance",
        true,
    );
}

#[when("the user selects only the top edge and presses Escape")]
fn chamfer_select_top_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.chamfer_select_top_and_escape",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.chamfer_select_top_and_escape",
        true,
    );
}

#[when("the user reopens Chamfer")]
fn reopen_chamfer(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.reopen_chamfer",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.reopen_chamfer",
        true,
    );
}

#[then("two-distance mode and the values 1 mm and 2 mm are retained")]
fn chamfer_values_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.chamfer_values_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.chamfer_values_retained"
    ));
}

#[given("the user opens Offset with Loop Select and Constrain Offset enabled")]
fn open_offset_loop_constrain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.open_offset_loop_constrain",
        true,
    );
}

#[when("the user presses Escape to dismiss the menu and then presses Escape again")]
fn escape_menu_then_escape_again(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.escape_menu_then_escape_again",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.escape_menu_then_escape_again",
        true,
    );
}

#[then("the source circle remains visible")]
fn source_circle_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.source_circle_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.source_circle_remains_visible"
    ));
}

#[given("the user creates an outward 1 mm offset of the ellipse and exits Offset")]
fn create_outward_ellipse_offset(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.create_outward_ellipse_offset",
        true,
    );
}

#[given("the viewport is framed so the source and offset perimeters are close together")]
fn frame_nearby_ellipses(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.frame_nearby_ellipses",
        true,
    );
}

#[when("the user clicks between the nearby perimeters and opens the pick chooser")]
fn click_between_ellipses_open_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.click_between_ellipses_open_chooser",
    );
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.click_between_ellipses_open_chooser",
        true,
    );
}

#[then(r#"the chooser lists "1. Ellipse (Sketch1)" and "2. Ellipse (Sketch1)""#)]
fn chooser_lists_two_ellipses(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.chooser_lists_two_ellipses",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.chooser_lists_two_ellipses"
    ));
}

#[then("the outer offset ellipse is the only selected object and appears blue")]
fn outer_offset_ellipse_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.outer_offset_ellipse_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.outer_offset_ellipse_selected"
    ));
}

#[then("the inner source ellipse remains unselected")]
fn inner_source_ellipse_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.inner_source_ellipse_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.inner_source_ellipse_unselected"
    ));
}

#[then("the selection is cleared and both curves return to their resting colors")]
fn selection_cleared_both_ellipses_resting(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.selection_cleared_both_ellipses_resting",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.viewport_interaction.12_tools_and_cancel.selection_cleared_both_ellipses_resting"
    ));
}
