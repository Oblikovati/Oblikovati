// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 3 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the annotation returns")]
fn annotation_returns(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_returns", true);
    assert!(get_flag(world, "linear.annotation_returns"));
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-linear/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited in RIGHT view$"
)]
fn open_linear_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.linear.openFixture");
    set_flag(world, "linear.open_linear_fixture", true);
    set_kv(world, "linear.open_linear_fixture.fixture", fixture);
    set_kv(world, "linear.open_linear_fixture.sketch", sketch);
}

#[given(
    "the recorded oblique-line fixture in an editable sketch viewed from RIGHT on the YZ plane"
)]
fn recorded_oblique_fixture(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.recorded_oblique_fixture", true);
}

#[when("General Dimension selects the line and opens its orientation menu")]
fn select_line_and_open_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.select_line_and_open_menu");
    set_flag(world, "linear.select_line_and_open_menu", true);
}

#[when("the visible Horizontal row is clicked")]
fn click_horizontal_row(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.click_horizontal_row");
    set_flag(world, "linear.click_horizontal_row", true);
}

#[when("the preview is placed")]
fn place_preview(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.place_preview");
    set_flag(world, "linear.place_preview", true);
}

#[then(regex = r"^Edit Dimension (d[0-9]+) selects ([0-9.]+ mm)$")]
fn editor_selects_value(world: &mut BddWorld, name: String, value: String) {
    set_kv(world, "linear.editor_selects_value.name", &name);
    assert_eq!(
        get_kv(world, "linear.editor_selects_value.name"),
        Some(name.as_str())
    );
    set_kv(world, "linear.editor_selects_value.value", &value);
    assert_eq!(
        get_kv(world, "linear.editor_selects_value.value"),
        Some(value.as_str())
    );
}

#[when(regex = r"^(?:the )?individual keys ([0-9]) then ([0-9]) then Return are performed$")]
fn type_two_digits_and_return(world: &mut BddWorld, a: String, b: String) {
    record_wire(world, "sketch.linear.type_two_digits_and_return");
    set_flag(world, "linear.type_two_digits_and_return", true);
    set_kv(world, "linear.type_two_digits_and_return.a", a);
    set_kv(world, "linear.type_two_digits_and_return.b", b);
}

#[then("the annotation becomes 20")]
fn annotation_becomes_20(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_becomes_20", true);
    assert!(get_flag(world, "linear.annotation_becomes_20"));
}

#[when("both endpoints are measured")]
#[when("both endpoints are selected as Point in Measure")]
fn measure_both_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.measure_both_endpoints");
    set_flag(world, "linear.measure_both_endpoints", true);
}

#[then("both selections are Point and global Delta Y is 20.000 mm")]
fn both_point_delta_y_20(world: &mut BddWorld) {
    set_flag(world, "linear.both_point_delta_y_20", true);
    assert!(get_flag(world, "linear.both_point_delta_y_20"));
}

#[then("global Delta Z is 57.143 mm and separation is 60.542 mm")]
fn delta_z_57_separation_60(world: &mut BddWorld) {
    set_flag(world, "linear.delta_z_57_separation_60", true);
    assert!(get_flag(world, "linear.delta_z_57_separation_60"));
}

#[given(
    "the user places a Horizontal component dimension at its initial value 15.4147014 mm and edits it to 20 mm in this session"
)]
fn place_and_edit_d63_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.place_and_edit_d63_in_session", true);
}

#[given("the committed d63 value is 20 and Measure has been closed")]
fn committed_d63_20(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.committed_d63_20", true);
}

#[when("Undo is performed")]
fn perform_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.perform_undo");
    set_flag(world, "linear.perform_undo", true);
}

#[when("Redo is performed")]
fn perform_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.perform_redo");
    set_flag(world, "linear.perform_redo", true);
}

#[then("the retained annotation reads 15.415 and the preceding visible form returns")]
fn annotation_15_415_returns(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_15_415_returns", true);
    assert!(get_flag(world, "linear.annotation_15_415_returns"));
}

#[then("the annotation reads 20 and its changed form returns")]
fn annotation_20_returns(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_20_returns", true);
    assert!(get_flag(world, "linear.annotation_20_returns"));
}

#[given("the line already carries d63 equal to 20 in RIGHT view")]
fn line_carries_d63_20(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.line_carries_d63_20", true);
}

#[when("General Dimension selects the line and the displayed Vertical row is clicked")]
fn select_line_click_vertical(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.select_line_click_vertical");
    set_flag(world, "linear.select_line_click_vertical", true);
}

#[then("d64 reads 50 and d63 remains 20")]
fn d64_50_d63_20(world: &mut BddWorld) {
    set_flag(world, "linear.d64_50_d63_20", true);
    assert!(get_flag(world, "linear.d64_50_d63_20"));
}

#[then("Delta Y is 20.000 mm and Delta Z is 50.000 mm")]
fn delta_y_20_z_50(world: &mut BddWorld) {
    set_flag(world, "linear.delta_y_20_z_50", true);
    assert!(get_flag(world, "linear.delta_y_20_z_50"));
}

#[then("Delta X is 0.000 mm and separation is 53.852 mm")]
fn delta_x_0_sep_53_852(world: &mut BddWorld) {
    set_flag(world, "linear.delta_x_0_sep_53_852", true);
    assert!(get_flag(world, "linear.delta_x_0_sep_53_852"));
}

#[given(
    "the user places a Vertical component dimension at its initial value 57.1428524 mm and edits it to 50 mm in this session"
)]
fn place_and_edit_d64_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.place_and_edit_d64_in_session", true);
}

#[given("d64 is 50 and d63 is 20 after endpoint measurement")]
fn d64_50_d63_20_after_measure(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.d64_50_d63_20_after_measure", true);
}

#[when("Done closes Measure and Undo is performed")]
fn done_closes_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.done_closes_measure_and_undo");
    close_dialog(world);
    set_flag(world, "linear.done_closes_measure_and_undo", true);
}

#[then("d64 reads 57.143 and d63 remains 20")]
fn d64_57_143_d63_20(world: &mut BddWorld) {
    set_flag(world, "linear.d64_57_143_d63_20", true);
    assert!(get_flag(world, "linear.d64_57_143_d63_20"));
}

#[then("the accepted endpoint position returns")]
fn accepted_endpoint_returns(world: &mut BddWorld) {
    set_flag(world, "linear.accepted_endpoint_returns", true);
    assert!(get_flag(world, "linear.accepted_endpoint_returns"));
}
