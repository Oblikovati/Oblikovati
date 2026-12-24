// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 3 (#4306).

use super::{ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the annotation returns")]
fn annotation_returns(_world: &mut BddWorld) {
    expect::not_implemented("the annotation returns");
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-linear/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited in RIGHT view$"
)]
fn open_linear_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    assert!(
        sketch.starts_with("Sketch"),
        "expected SketchN, got {sketch}"
    );
    let path = format!("fixtures/cad/dimension-linear/{fixture}.opd");
    ops::open_fixture(world, &path);
}

#[given(
    "the recorded oblique-line fixture in an editable sketch viewed from RIGHT on the YZ plane"
)]
fn recorded_oblique_fixture(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("General Dimension selects the line and opens its orientation menu")]
fn select_line_and_open_menu(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the visible Horizontal row is clicked")]
fn click_horizontal_row(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the preview is placed")]
fn place_preview(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then(regex = r"^Edit Dimension (d[0-9]+) selects ([0-9.]+ mm)$")]
fn editor_selects_value(world: &mut BddWorld, name: String, value: String) {
    round_tool::editor_holds(world, &name, &value);
}

#[when(regex = r"^(?:the )?individual keys ([0-9]) then ([0-9]) then Return are performed$")]
fn type_two_digits_and_return(world: &mut BddWorld, a: String, b: String) {
    let expr = format!("{a}{b} mm");
    ops::add_dimension(world, "distance", "aligned", &expr, false);
}

#[then("the annotation becomes 20")]
fn annotation_becomes_20(world: &mut BddWorld) {
    expect::label_shown(world, "20");
}

#[when("both endpoints are measured")]
#[when("both endpoints are selected as Point in Measure")]
fn measure_both_endpoints(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("both selections are Point and global Delta Y is 20.000 mm")]
fn both_point_delta_y_20(_world: &mut BddWorld) {
    expect::not_implemented("both selections are Point and global Delta Y is 20.000 mm");
}

#[then("global Delta Z is 57.143 mm and separation is 60.542 mm")]
fn delta_z_57_separation_60(_world: &mut BddWorld) {
    expect::not_implemented("global Delta Z is 57.143 mm and separation is 60.542 mm");
}

#[given(
    "the user places a Horizontal component dimension at its initial value 15.4147014 mm and edits it to 20 mm in this session"
)]
fn place_and_edit_d63_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the committed d63 value is 20 and Measure has been closed")]
fn committed_d63_20(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Undo is performed")]
fn perform_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("Redo is performed")]
fn perform_redo(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the retained annotation reads 15.415 and the preceding visible form returns")]
fn annotation_15_415_returns(_world: &mut BddWorld) {
    expect::not_implemented(
        "the retained annotation reads 15.415 and the preceding visible form returns",
    );
}

#[then("the annotation reads 20 and its changed form returns")]
fn annotation_20_returns(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 20 and its changed form returns");
}

#[given("the line already carries d63 equal to 20 in RIGHT view")]
fn line_carries_d63_20(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("General Dimension selects the line and the displayed Vertical row is clicked")]
fn select_line_click_vertical(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("d64 reads 50 and d63 remains 20")]
fn d64_50_d63_20(_world: &mut BddWorld) {
    expect::not_implemented("d64 reads 50 and d63 remains 20");
}

#[then("Delta Y is 20.000 mm and Delta Z is 50.000 mm")]
fn delta_y_20_z_50(world: &mut BddWorld) {
    expect::text_shown(world, &["Delta Y", "20.000 mm", "Delta Z", "50.000 mm"]);
}

#[then("Delta X is 0.000 mm and separation is 53.852 mm")]
fn delta_x_0_sep_53_852(_world: &mut BddWorld) {
    expect::not_implemented("Delta X is 0.000 mm and separation is 53.852 mm");
}

#[given(
    "the user places a Vertical component dimension at its initial value 57.1428524 mm and edits it to 50 mm in this session"
)]
fn place_and_edit_d64_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("d64 is 50 and d63 is 20 after endpoint measurement")]
fn d64_50_d63_20_after_measure(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Done closes Measure and Undo is performed")]
fn done_closes_measure_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("d64 reads 57.143 and d63 remains 20")]
fn d64_57_143_d63_20(_world: &mut BddWorld) {
    expect::not_implemented("d64 reads 57.143 and d63 remains 20");
}

#[then("the accepted endpoint position returns")]
fn accepted_endpoint_returns(_world: &mut BddWorld) {
    expect::not_implemented("the accepted endpoint position returns");
}
