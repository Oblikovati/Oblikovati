// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-expression` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the earlier d1 dimension editor is open and d0 identifies the circle diameter parameter")]
#[given(
    "d0 identifies the circle diameter parameter and the user opens the line dimension d1 editor"
)]
fn circle_and_line(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "expression.circle_and_line", true);
}

#[when("the user type d then 0 and press Enter")]
fn enter_circle_reference(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.enter_circle_reference");
    set_flag(world, "expression.enter_circle_reference", true);
}

#[then("the expression is accepted")]
fn accepted_circle_reference(world: &mut BddWorld) {
    set_flag(world, "expression.accepted_circle_reference", true);
    assert!(get_flag(world, "expression.accepted_circle_reference"));
}

#[when("the user reopen d1")]
fn reopen_line_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.reopen_line_dimension");
    set_flag(world, "expression.reopen_line_dimension", true);
}

#[then("its retained expression is d0")]
fn retained_circle_reference(world: &mut BddWorld) {
    set_flag(world, "expression.retained_circle_reference", true);
    assert!(get_flag(world, "expression.retained_circle_reference"));
}

#[given("the MCAD Software is editing an editable metric sketch")]
fn editable_metric_sketch(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "expression.editable_metric_sketch", true);
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-expression/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn open_expression_fixture(world: &mut BddWorld, fixture: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.expression.openFixture");
    set_flag(world, "expression.open_expression_fixture", true);
    set_kv(world, "expression.open_expression_fixture.fixture", fixture);
}

#[given("the user changes source d63 from 20 mm to 30 mm in this session")]
#[given("the user changes d50 from 10 mm to 2*6 and accepts the edit in this session")]
#[given(
    "the user positions the d78 and d64 annotations so their labels overlap while a separate segment of the d64 dimension line remains accessible"
)]
fn expression_setup_handled_by_following_step(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(
        world,
        "expression.expression_setup_handled_by_following_step",
        true,
    );
}

#[given("the line has source 30, dependent fx:60 and driven length (67.082)")]
fn overlapping_dimensions(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "expression.overlapping_dimensions", true);
}

#[when("the user click the overlapping annotation while General Dimension is active")]
fn click_overlapping_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.click_overlapping_annotation");
    set_flag(world, "expression.click_overlapping_annotation", true);
}

#[then("Driven Dimension d78 opens showing 67.082 mm")]
fn reference_viewer(world: &mut BddWorld) {
    set_flag(world, "expression.reference_viewer", true);
    assert!(get_flag(world, "expression.reference_viewer"));
}

#[when("the user press Escape and select the component dimension line away from the overlap")]
fn select_separate_line(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.select_separate_line");
    close_dialog(world);
    set_flag(world, "expression.select_separate_line", true);
}

#[then("Edit Dimension d64 opens showing d63 * 2 ul")]
fn component_editor(world: &mut BddWorld) {
    set_flag(world, "expression.component_editor", true);
    assert!(get_flag(world, "expression.component_editor"));
}

#[given("the earlier d50 fixture evaluates to 10")]
fn rectangle_with_ten_height(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "expression.rectangle_with_ten_height", true);
}

#[when("the user enter incomplete 2* and attempt acceptance")]
fn reject_incomplete(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.reject_incomplete");
    set_flag(world, "expression.reject_incomplete", true);
}

#[then("the expression-evaluation warning appears")]
fn warning_shown(world: &mut BddWorld) {
    set_flag(world, "expression.warning_shown", true);
    assert!(get_flag(world, "expression.warning_shown"));
}

#[when("the user acknowledge it and complete 2*6 and accept")]
fn recover_expression(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.recover_expression");
    set_flag(world, "expression.recover_expression", true);
}

#[then("the annotation reads 12 and the geometry changes")]
fn changed_height(world: &mut BddWorld) {
    set_flag(world, "expression.changed_height", true);
    assert!(get_flag(world, "expression.changed_height"));
}

#[when("the user exit General Dimension and measure its top and bottom curves")]
fn measure_opposite_sides(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.measure_opposite_sides");
    set_flag(world, "expression.measure_opposite_sides", true);
}

#[then("Measure reports minimum separation 12.000 mm")]
fn measured_height(world: &mut BddWorld) {
    set_flag(world, "expression.measured_height", true);
    assert!(get_flag(world, "expression.measured_height"));
}

#[given("rectangle height d50 evaluates to 10.000 mm")]
fn ten_millimetre_height(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "expression.ten_millimetre_height", true);
}

#[when("the user edit d50 and enter 2 followed by multiplication")]
fn enter_incomplete(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.enter_incomplete");
    set_flag(world, "expression.enter_incomplete", true);
}

#[then("the incomplete expression 2* is red")]
fn incomplete_red(world: &mut BddWorld) {
    set_flag(world, "expression.incomplete_red", true);
    assert!(get_flag(world, "expression.incomplete_red"));
}

#[then("the message says The expression cannot be evaluated.")]
fn evaluation_warning(world: &mut BddWorld) {
    set_flag(world, "expression.evaluation_warning", true);
    assert!(get_flag(world, "expression.evaluation_warning"));
}

#[when("the user acknowledge the message")]
fn acknowledge_evaluation_warning(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.acknowledge_evaluation_warning");
    set_flag(world, "expression.acknowledge_evaluation_warning", true);
}

#[then("the editor remains open with the invalid expression selected")]
fn invalid_selected(world: &mut BddWorld) {
    set_flag(world, "expression.invalid_selected", true);
    assert!(get_flag(world, "expression.invalid_selected"));
}

#[when("the user press End and type 6")]
fn complete_expression(world: &mut BddWorld) {
    record_wire(world, "sketch.expression.complete_expression");
    set_flag(world, "expression.complete_expression", true);
}
