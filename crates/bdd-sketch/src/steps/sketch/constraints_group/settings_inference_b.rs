// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` 08: the marks of a line with and without inference
//! (#4306, #4430).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::{
    constraint_settings::{self as settings, INFER, INFERENCE, PERSIST},
    dimensions_group::{line_tool, round_tool},
    format_text_group::precise_tool,
    options_page, pick, relation_checks,
    shared::{open_ribbon_tool, set_view_orientation},
    shared_asserts::active_sketch_entities,
    widget_state,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const MODE: &str = "Y coordinate and X axis angle";
/// The end of the name of each mark in the view.
const MARK: &str = " constraint";
/// The view of the test: its middle and its size, in centimeters. The origin is not in the view.
const VIEW: ([f64; 2], f64) = ([30.0, 20.0], 8.0);
/// From the middle of the view to the first click, in pixels.
const TO_START: [i16; 2] = [-100, 40];
/// The scenario gives this distance between the two clicks, in pixels.
const TO_END: [i16; 2] = [200, 2];

#[given(
    "a disposable copy of `fixtures/cad/constraint-settings/empty-yz.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_empty_yz_right_view(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/constraint-settings/empty-yz.opd");
    set_view_orientation(world, "RIGHT");
}

#[given("Precise Input is active in Y-coordinate and X-axis-angle mode")]
fn precise_input_y_and_angle(world: &mut BddWorld) {
    // The window is on the screen only while a tool can take a position.
    open_ribbon_tool(world, "Sketch", "Line");
    precise_tool::ask(world);
    precise_tool::press(world, precise_tool::MODE_LIST);
    common::click_ui(world, MODE);
    expect::field_value(world, precise_tool::MODE_LIST, MODE);
    round_tool::leave(world);
}

#[given("Show constraints for selected objects is enabled")]
fn enable_show_constraints_for_selected(world: &mut BddWorld) {
    options_page::open(world);
    options_page::set(world, options_page::MARKS_OF_SELECTION, true);
    options_page::accept(world);
}

#[given("Infer constraints is unchecked")]
fn uncheck_infer_constraints(world: &mut BddWorld) {
    settings::open(world, INFERENCE);
    settings::set(world, INFER, false);
    settings::accept(world);
}

#[given(
    "the viewport is framed so an isolated near-horizontal line can be drawn away from the origin"
)]
fn frame_isolated_near_horizontal(world: &mut BddWorld) {
    let (middle, size) = VIEW;
    pick::look_at_area(world, middle, size);
}

/// Draw the line with two clicks. The command stays active.
fn draw_near_horizontal_line(world: &mut BddWorld) {
    let middle = pick::pixel_at(world, VIEW.0);
    let start = [0, 1].map(|axis| middle[axis] + TO_START[axis]);
    let end = [0, 1].map(|axis| start[axis] + TO_END[axis]);
    open_ribbon_tool(world, "Sketch", "Line");
    for at in [start, end] {
        world.click_at(at).expect("click an end of the line");
    }
    expect::sketch_has(world, "line", 1);
}

fn select_line(world: &mut BddWorld) {
    let line = line_tool::curve(world, 0);
    pick::click(world, line);
    expect::selected(world, 1);
}

#[when(
    "the user creates a line with two pointer clicks away from the origin, the second 200 pixels right and 2 pixels down from the first"
)]
fn create_near_horizontal_line_two_clicks(world: &mut BddWorld) {
    draw_near_horizontal_line(world);
}

#[when("exit Line and select the segment with Show constraints for selected objects enabled")]
fn exit_line_and_select_segment(world: &mut BddWorld) {
    round_tool::leave(world);
    select_line(world);
}

#[then("no constraint glyph is visible in that selection frame")]
fn no_constraint_glyph_visible(world: &mut BddWorld) {
    // The horizontal of the view can be the vertical axis of the sketch.
    for relation in ["horizontal", "vertical"] {
        relation_checks::relation_count(world, relation, 0);
    }
    widget_state::label_count(world, MARK, 0);
}

#[when("the user undoes the segment")]
fn undo_created_segment(world: &mut BddWorld) {
    common::undo_step(world);
    let rows = active_sketch_entities(world);
    assert!(
        rows.iter().all(|row| row.kind != "line"),
        "undo: expected no line, got {rows:?}"
    );
}

#[when("restores Infer constraints and Persist constraints with Horizontal inference enabled")]
fn restore_inference_and_horizontal(world: &mut BddWorld) {
    settings::open(world, INFERENCE);
    for option in [INFER, PERSIST, "Horizontal"] {
        settings::set(world, option, true);
    }
    settings::accept(world);
}

#[when("the user creates a replacement line using the same pointer locations and viewport framing")]
fn create_replacement_line(world: &mut BddWorld) {
    frame_isolated_near_horizontal(world);
    draw_near_horizontal_line(world);
}

#[then("a constraint glyph appears during creation and after Escape")]
fn glyph_during_creation_and_after_escape(world: &mut BddWorld) {
    widget_state::label_count(world, MARK, 1);
    round_tool::leave(world);
    select_line(world);
    widget_state::label_count(world, MARK, 1);
}

#[then("the selection popup identifies a Constraint")]
fn selection_popup_identifies_constraint(world: &mut BddWorld) {
    let marks = world.query_widgets().expect("accessible widgets");
    let mark = marks.iter().find(|node| node.name.ends_with(MARK));
    let at = mark.and_then(|node| node.center());
    world
        .click_at(at.expect("the mark of the line"))
        .expect("click the mark");
    expect::text_shown(world, &["1. Constraint"]);
}
