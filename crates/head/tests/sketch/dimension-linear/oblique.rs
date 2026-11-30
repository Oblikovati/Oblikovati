// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 05–11: Horizontal/Vertical orientation menu, history, oblique creation, aligned+component, duplicate rejection.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    expect_editor_selected, left_click, line_pixel, line_point_sketch,
    place_line_dimension_with_menu, right_click, type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "the recorded oblique-line fixture in an editable sketch viewed from RIGHT on the YZ plane"
)]
fn recorded_oblique_fixture(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1);
    let end = line_point_sketch(world, 0, 1.);
    with_state(|s| s.recorded_point = Some(end));
}

#[when("General Dimension selects the line and opens its orientation menu")]
fn select_line_and_open_menu(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 0, 0.3);
    left_click(world, interior);
    right_click(world, [interior[0] + 40, interior[1]]);
    world.expect_text("Horizontal");
    world.expect_text("Vertical");
}

#[when("the visible Horizontal row is clicked")]
fn click_horizontal_row(world: &mut ApplicationWorld) {
    let row = diagnostics::pointer_pixels(world.run("Horizontal").center());
    left_click(world, row);
}

#[when("the preview is placed")]
fn place_preview(world: &mut ApplicationWorld) {
    let place = if world.edited_geometry().lines().len() == 1 {
        let a = line_point_sketch(world, 0, 0.0);
        let b = line_point_sketch(world, 0, 1.0);
        let span = (b[0] - a[0]).hypot(b[1] - a[1]);
        let d = (span * 0.35).clamp(0.15, 1.5);
        let p = line_point_sketch(world, 0, 0.5);
        world.sketch_pixel_of([p[0] + d, p[1] - d])
    } else {
        world.sketch_pixel_of([1.0, 2.0])
    };
    left_click(world, place);
    world.pump(Vec::new());
}

#[then(regex = r"^Edit Dimension (d[0-9]+) selects ([0-9.]+ mm)$")]
fn editor_selects_value(world: &mut ApplicationWorld, name: String, value: String) {
    expect_editor_selected(world, &name, &value);
}

#[when(regex = r"^(?:the )?individual keys ([0-9]) then ([0-9]) then Return are performed$")]
fn type_two_digits_and_return(world: &mut ApplicationWorld, a: String, b: String) {
    type_keys_and_return(world, &[&a, &b]);
}

#[then("the annotation becomes 20")]
fn annotation_becomes_20(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
}

#[when("both endpoints are measured")]
#[when("both endpoints are selected as Point in Measure")]
fn measure_both_endpoints(world: &mut ApplicationWorld) {
    world.escape();
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let p0 = line_pixel(world, 0, 0.);
    let p1 = line_pixel(world, 0, 1.);
    left_click(world, p0);
    left_click(world, p1);
    world.pump(Vec::new());
}

#[then("both selections are Point and global Delta Y is 20.000 mm")]
fn both_point_delta_y_20(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Point");
    world.expect_measure("Selection 2: Point");
    world.expect_measure("Y 20.000");
}

#[then("global Delta Z is 57.143 mm and separation is 60.542 mm")]
fn delta_z_57_separation_60(world: &mut ApplicationWorld) {
    world.expect_measure("Z 57.143");
    world.expect_measure("Minimum distance 60.542 mm");
}

#[given(
    "the user places a Horizontal component dimension at its initial value 15.4147014 mm and edits it to 20 mm in this session"
)]
fn place_and_edit_d63_in_session(world: &mut ApplicationWorld) {
    let initial = line_point_sketch(world, 0, 1.);
    with_state(|s| s.recorded_point = Some(initial));
    place_line_dimension_with_menu(world, 0, "Horizontal", [0., -1.5]);
    expect_editor_selected(world, "d63", "15.4147014 mm");
    type_keys_and_return(world, &["2", "0"]);
    world.expect_annotation("20");
    world.escape();
}

#[given("the committed d63 value is 20 and Measure has been closed")]
fn committed_d63_20(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
}

#[when("Undo is performed")]
fn perform_undo(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[when("Redo is performed")]
fn perform_redo(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("the retained annotation reads 15.415 and the preceding visible form returns")]
fn annotation_15_415_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("15.415");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = line_point_sketch(world, 0, 1.);
    assert!(
        (now[0] - before[0]).hypot(now[1] - before[1]) < 1e-3,
        "expected endpoint {before:?}, got {now:?}"
    );
}

#[then("the annotation reads 20 and its changed form returns")]
fn annotation_20_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
    let before = with_state(|s| s.recorded_point.unwrap());
    let now = line_point_sketch(world, 0, 1.);
    assert!(
        (now[0] - before[0]).hypot(now[1] - before[1]) > 0.1,
        "expected endpoint to move from {before:?}, got {now:?}"
    );
}

#[given("the line already carries d63 equal to 20 in RIGHT view")]
fn line_carries_d63_20(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
}

#[when("General Dimension selects the line and the displayed Vertical row is clicked")]
fn select_line_click_vertical(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 0, 0.3);
    left_click(world, interior);
    right_click(world, [interior[0] + 40, interior[1]]);
    let row = diagnostics::pointer_pixels(world.run("Vertical").center());
    left_click(world, row);
}

#[then("d64 reads 50 and d63 remains 20")]
fn d64_50_d63_20(world: &mut ApplicationWorld) {
    world.expect_annotation("50");
    world.expect_annotation("20");
}

#[then("Delta Y is 20.000 mm and Delta Z is 50.000 mm")]
fn delta_y_20_z_50(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Point");
    world.expect_measure("Selection 2: Point");
    world.expect_measure("Y 20.000");
    world.expect_measure("Z 50.000");
}

#[then("Delta X is 0.000 mm and separation is 53.852 mm")]
fn delta_x_0_sep_53_852(world: &mut ApplicationWorld) {
    world.expect_measure("X 0.000");
    world.expect_measure("Minimum distance 53.852 mm");
}

#[given(
    "the user places a Vertical component dimension at its initial value 57.1428524 mm and edits it to 50 mm in this session"
)]
fn place_and_edit_d64_in_session(world: &mut ApplicationWorld) {
    place_line_dimension_with_menu(world, 0, "Vertical", [1.5, 0.]);
    expect_editor_selected(world, "d64", "57.1428524 mm");
    type_keys_and_return(world, &["5", "0"]);
    world.expect_annotation("50");
    world.expect_annotation("20");
    let accepted = line_point_sketch(world, 0, 1.);
    with_state(|s| s.recorded_point = Some(accepted));
    measure_both_endpoints(world);
}

#[given("d64 is 50 and d63 is 20 after endpoint measurement")]
fn d64_50_d63_20_after_measure(world: &mut ApplicationWorld) {
    world.expect_measure("Y 20.000");
    world.expect_measure("Z 50.000");
}

#[when("Done closes Measure and Undo is performed")]
fn done_closes_measure_and_undo(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

#[then("d64 reads 57.143 and d63 remains 20")]
fn d64_57_143_d63_20(world: &mut ApplicationWorld) {
    world.expect_annotation("57.143");
    world.expect_annotation("20");
}

#[then("the accepted endpoint position returns")]
fn accepted_endpoint_returns(world: &mut ApplicationWorld) {
    let expected = with_state(|s| s.recorded_point.unwrap());
    let now = line_point_sketch(world, 0, 1.);
    assert!(
        (now[0] - expected[0]).hypot(now[1] - expected[1]) < 1e-3,
        "expected {expected:?}, got {now:?}"
    );
}

#[given(
    "the user creates an oblique line with nonzero components by clicking two distinct points using Line"
)]
fn create_oblique_line(world: &mut ApplicationWorld) {
    world.select_line_tool();
    let p0 = world.sketch_pixel_of([0., 0.]);
    let p1 = world.sketch_pixel_of([1.5, 4.0]);
    left_click(world, p0);
    left_click(world, p1);
    world.escape();
    world.pump(Vec::new());
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[when("the user select the line, choose Horizontal and accept 20")]
fn select_line_horizontal_20(world: &mut ApplicationWorld) {
    place_line_dimension_with_menu(world, 0, "Horizontal", [0., -1.2]);
    type_keys_and_return(world, &["2", "0"]);
    world.escape();
}

#[then("d63 is accepted as 20")]
fn d63_accepted_20(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
    assert!(world.state().parameters.iter().any(|p| p.name == "d63"));
}

#[when("the user select the line, choose Vertical and accept 50")]
fn select_line_vertical_50(world: &mut ApplicationWorld) {
    place_line_dimension_with_menu(world, 0, "Vertical", [1.5, 0.]);
    type_keys_and_return(world, &["5", "0"]);
    world.escape();
}

#[then("d64 is accepted as 50 while d63 remains 20")]
fn d64_50_d63_20_created(world: &mut ApplicationWorld) {
    world.expect_annotation("50");
    world.expect_annotation("20");
    assert!(world.state().parameters.iter().any(|p| p.name == "d64"));
}

#[given("the oblique line carrying aligned dimension 10")]
fn oblique_line_aligned_10(world: &mut ApplicationWorld) {
    world.expect_annotation("10");
    world.expect_annotation("3.634");
}

#[when("the user edits the existing 3.634 mm component to 4 mm and accepts it in this session")]
fn edit_3634_to_4(world: &mut ApplicationWorld) {
    world.open_dimension_label("3.634");
    type_keys_and_return(world, &["4"]);
}

#[when("the command exits")]
fn command_exits(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("its component annotation is 4")]
#[then("the component annotation returns to 4")]
fn component_annotation_is_4(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
}

#[when("the user open Measure and select the line curve")]
fn measure_line_curve(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let interior = line_pixel(world, 0, 0.3);
    left_click(world, interior);
    world.pump(Vec::new());
}

#[then("Measure reports Curve Length 10.000 mm")]
fn measure_curve_length_10(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 10.000 mm");
}

#[when("the user select its two endpoints in Measure")]
fn measure_two_endpoints_in_measure(world: &mut ApplicationWorld) {
    // Clear the prior curve selection so Measure compares the two endpoints directly.
    let empty = world.sketch_pixel_of([2.0, -2.0]);
    left_click(world, empty);
    let p0 = line_pixel(world, 0, 0.);
    let p1 = line_pixel(world, 0, 1.);
    left_click(world, p0);
    left_click(world, p1);
    world.pump(Vec::new());
}

#[then("distance is 10.000 mm and Delta Y is 4.000 mm")]
fn distance_10_delta_y_4(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 10.000 mm");
    world.expect_measure("Y 4.000");
}

#[then("Delta Z is 9.165 mm and Delta X is 0.000 mm")]
fn delta_z_9165_x_0(world: &mut ApplicationWorld) {
    world.expect_measure("Z 9.165");
    world.expect_measure("X 0.000");
}

#[when("the user close Measure and undo the component edit")]
fn close_measure_and_undo_edit(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

#[then("the component annotation returns to 3.634")]
fn component_returns_3634(world: &mut ApplicationWorld) {
    world.expect_annotation("3.634");
}

#[given("the earlier oblique fixture carries aligned 10 and component 4")]
fn oblique_aligned_10_and_4(world: &mut ApplicationWorld) {
    world.expect_annotation("10");
    world.expect_annotation("4");
}

#[when("the additional component placement attempt is performed")]
fn duplicate_component_attempt(world: &mut ApplicationWorld) {
    place_line_dimension_with_menu(world, 0, "Horizontal", [0., -0.6]);
}

#[then("Create Linear Dimension reports Sketch dimension already exists")]
fn duplicate_warning_shown(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Create Linear Dimension").is_some(),
        "expected Create Linear Dimension modal"
    );
    world.expect_text("Sketch dimension already exists");
}

#[then("the warning closes and the existing annotations remain")]
fn warning_closes_annotations_remain(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Linear Dimension").is_none());
    world.expect_annotation("10");
    world.expect_annotation("4");
}

#[when("Escape cancels the unresolved preview")]
fn escape_unresolved_preview(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the existing 10 and 4 annotations remain")]
fn existing_10_and_4_remain(world: &mut ApplicationWorld) {
    world.expect_annotation("10");
    world.expect_annotation("4");
    world.expect_ready();
}
