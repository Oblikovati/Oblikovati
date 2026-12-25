// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-expression` part 1 (#4306, #4430).

use super::super::measure_tool;
use super::{annotation, expression_tool, line_tool, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the earlier d1 dimension editor is open and d0 identifies the circle diameter parameter")]
#[given(
    "d0 identifies the circle diameter parameter and the user opens the line dimension d1 editor"
)]
fn circle_and_line(world: &mut BddWorld) {
    annotation::shown(world, &["10"]);
    expression_tool::open(world, "15");
    round_tool::editor_holds(world, "d1", "15 mm");
}

#[when("the user type d then 0 and press Enter")]
fn enter_circle_reference(world: &mut BddWorld) {
    annotation::type_value(world, "d0");
}

#[then("the expression is accepted")]
fn accepted_circle_reference(world: &mut BddWorld) {
    annotation::shown(world, &["fx:10"]);
    line_tool::is_long(world, 0, 10.0);
}

#[when("the user reopen d1")]
fn reopen_line_dimension(world: &mut BddWorld) {
    expression_tool::open(world, "fx:10");
}

#[then("its retained expression is d0")]
fn retained_circle_reference(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d1", "d0");
}

#[given("the MCAD Software is editing an editable metric sketch")]
fn editable_metric_sketch(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    round_tool::leave(world);
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-expression/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn open_expression_fixture(world: &mut BddWorld, fixture: String) {
    let path = format!("fixtures/cad/dimension-expression/{fixture}.opd");
    ops::open_fixture(world, &path);
}

#[given("the user changes source d63 from 20 mm to 30 mm in this session")]
fn source_is_changed(world: &mut BddWorld) {
    expression_tool::set(world, "20", "30");
}

#[given("the user changes d50 from 10 mm to 2*6 and accepts the edit in this session")]
fn height_is_changed(world: &mut BddWorld) {
    expression_tool::set(world, "10", "2*6");
}

#[given(
    "the user positions the d78 and d64 annotations so their labels overlap while a separate segment of the d64 dimension line remains accessible"
)]
fn labels_overlap(world: &mut BddWorld) {
    let [moved, below] = ["(67.082)", "fx:60"].map(|text| annotation::place(world, text));
    let dragged = world.drag_between(moved, below, 8);
    dragged.expect("drag the text of d78 on the text of d64");
}

#[given("the line has source 30, dependent fx:60 and driven length (67.082)")]
fn overlapping_dimensions(world: &mut BddWorld) {
    annotation::shown(world, &["30", "fx:60", "(67.082)"]);
}

/// More than one text is at this place, thus the application asks which one the user wants.
#[when("the user click the overlapping annotation while General Dimension is active")]
fn click_overlapping_annotation(world: &mut BddWorld) {
    round_tool::press_d(world);
    annotation::click(world, "(67.082)");
    annotation::choose_starting_with(world, "d78: ");
}

#[then("Driven Dimension d78 opens showing 67.082 mm")]
fn reference_viewer(world: &mut BddWorld) {
    expect::text_shown(world, &["Driven Dimension : d78"]);
    expect::field_value(world, "Value", "67.082 mm");
}

#[when("the user press Escape and select the component dimension line away from the overlap")]
fn select_separate_line(world: &mut BddWorld) {
    expression_tool::open_by_line(world, "d64");
}

#[then("Edit Dimension d64 opens showing d63 * 2 ul")]
fn component_editor(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d64", "d63 * 2 ul");
}

#[given("the earlier d50 fixture evaluates to 10")]
#[given("rectangle height d50 evaluates to 10.000 mm")]
fn rectangle_with_ten_height(world: &mut BddWorld) {
    expression_tool::rectangle_is_high(world, "10");
}

#[when("the user enter incomplete 2* and attempt acceptance")]
fn reject_incomplete(world: &mut BddWorld) {
    expression_tool::open(world, "10");
    expression_tool::try_to_accept(world, "2*");
}

#[then("the expression-evaluation warning appears")]
fn warning_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["The expression cannot be evaluated"]);
}

#[when("the user acknowledge it and complete 2*6 and accept")]
fn recover_expression(world: &mut BddWorld) {
    round_tool::back_to_editor(world, "d50", "2*");
    annotation::type_value(world, "2*6");
}

#[then("the annotation reads 12 and the geometry changes")]
fn changed_height(world: &mut BddWorld) {
    expression_tool::rectangle_is_high(world, "12");
}

#[when("the user exit General Dimension and measure its top and bottom curves")]
fn measure_opposite_sides(world: &mut BddWorld) {
    round_tool::leave(world);
    let sides = [0, 2].map(|number| line_tool::curve(world, number));
    measure_tool::select(world, &sides);
}

#[then("Measure reports minimum separation 12.000 mm")]
fn measured_height(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 12.000 mm"]);
}

#[when("the user edit d50 and enter 2 followed by multiplication")]
fn enter_incomplete(world: &mut BddWorld) {
    expression_tool::open(world, "10");
    round_tool::type_keys(world, "2*");
}

#[then("the incomplete expression 2* is red")]
fn incomplete_red(world: &mut BddWorld) {
    expect::field_value(world, "Value", "2*");
    expect::red_text(world, "Value");
}

#[then("the message says The expression cannot be evaluated.")]
fn evaluation_warning(world: &mut BddWorld) {
    expect::text_shown(world, &["The expression cannot be evaluated"]);
}

#[when("the user acknowledge the message")]
fn acknowledge_evaluation_warning(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("the editor remains open with the invalid expression selected")]
fn invalid_selected(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d50", "2*");
    expect::text_absent(world, &["Edit Dimension Value"]);
}

#[when("the user press End and type 6")]
fn complete_expression(world: &mut BddWorld) {
    ops::tap_key(world, "End");
    world.type_text("6").expect("type into the value editor");
}
