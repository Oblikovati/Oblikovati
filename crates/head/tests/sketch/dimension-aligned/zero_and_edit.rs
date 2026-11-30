// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 07-12 and 03: zero entry, history, invalid expression recovery, measurement, cancel.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    expect_editor_selected, left_click, line_endpoints, line_length, line_normal_offset,
    line_offset_pixel, line_pixel, select_line_and_choose_orientation, type_keys_and_return,
    with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[when("General Dimension selects the line and the visible Aligned row")]
fn select_line_and_aligned_row(world: &mut ApplicationWorld) {
    let len = line_length(world, 0);
    let [_, end] = line_endpoints(world, 0);
    with_state(|s| {
        s.recorded_length = Some(len);
        s.recorded_end = Some(end);
    });
    select_line_and_choose_orientation(world, 0, "Aligned");
}

#[when("placement opens Edit Dimension d70")]
fn placement_opens_d70(world: &mut ApplicationWorld) {
    let offset = line_normal_offset(world, 0, 1.0);
    let place = line_offset_pixel(world, 0, 0.5, offset);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension window to open"
    );
    world.expect_text("d70");
}

#[then("40.1620118 mm is selected")]
fn value_40_1620118_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d70", "40.1620118 mm");
}

#[when("individual keys 0 then Return are performed")]
fn keys_0_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["0"]);
}

#[then("the editor closes without a warning and the annotation reads 0")]
fn editor_closes_no_warning_reads_0(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    assert!(diagnostics::window_geometry("Edit Dimension Value").is_none());
    world.expect_annotation("0");
}

#[then("the prior sloping span is no longer visible at its former location")]
fn prior_sloping_span_collapsed(world: &mut ApplicationWorld) {
    let len = line_length(world, 0);
    assert!(
        len < 1e-4,
        "expected collapsed line length near 0, got {len}"
    );
}

#[given("the user edits d70 to zero and accepts it in this session")]
fn edit_d70_to_zero_in_session(world: &mut ApplicationWorld) {
    let len = line_length(world, 0);
    with_state(|s| s.recorded_length = Some(len));
    world.open_dimension_label("40.162");
    type_keys_and_return(world, &["0"]);
    world.expect_annotation("0");
    world.escape();
    world.pump(Vec::new());
}

#[then("the retained annotation reads 40.162 and the sloping span returns")]
#[then("40.162 and the preceding sloping span return")]
#[then("the retained annotation reads 40.162 and the earlier line form returns")]
fn annotation_40_162_and_span_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("40.162");
    let expected = with_state(|s| s.recorded_length.unwrap());
    let now = line_length(world, 0);
    assert!(
        (now - expected).abs() < 1e-3,
        "expected line length {expected}, got {now}"
    );
}

#[then("the annotation reads 0 and the collapsed visible state returns")]
fn annotation_0_collapsed_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("0");
    let len = line_length(world, 0);
    assert!(len < 1e-4, "expected collapsed line length, got {len}");
}

#[given("General Dimension is active and d70 is reopened")]
fn general_dim_active_d70_reopened(world: &mut ApplicationWorld) {
    let len = line_length(world, 0);
    with_state(|s| s.recorded_length = Some(len));
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    world.open_dimension_label("40.162");
    expect_editor_selected(world, "d70", "40.1620118 mm");
}

#[then("the editor closes and the annotation reads 45")]
fn editor_closes_reads_45(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("45");
}

#[then("the visible line lengthens")]
fn visible_line_lengthens(world: &mut ApplicationWorld) {
    let before = with_state(|s| s.recorded_length.unwrap());
    let after = line_length(world, 0);
    assert!(
        after > before + 0.1,
        "expected line to lengthen from {before}, got {after}"
    );
}

#[given("General Dimension is inactive")]
fn general_dim_inactive(world: &mut ApplicationWorld) {
    assert!(!world.state().dimension_tool_active);
    world.expect_ready();
}

#[when("Measure selects both exposed endpoints")]
fn measure_both_exposed_endpoints(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let p0 = line_pixel(world, 0, 0.);
    let p1 = line_pixel(world, 0, 1.);
    left_click(world, p0);
    left_click(world, p1);
    world.pump(Vec::new());
}

#[then("both selections are Point and separation is 45.000 mm")]
fn both_point_sep_45(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Point");
    world.expect_measure("Selection 2: Point");
    world.expect_measure("Minimum distance 45.000 mm");
}

#[then("Delta X is 0.000 mm and Delta Y is 25.597 mm")]
fn delta_x_0_y_25_597(world: &mut ApplicationWorld) {
    world.expect_measure("X 0.000");
    world.expect_measure("Y 25.597");
}

#[then("Delta Z is 37.011 mm")]
fn delta_z_37_011(world: &mut ApplicationWorld) {
    world.expect_measure("Z 37.011");
}

#[given("the user edits d70 to 45 mm in this session, closes Measure and returns to Ready")]
fn edit_d70_to_45_close_measure_ready(world: &mut ApplicationWorld) {
    let len = line_length(world, 0);
    with_state(|s| s.recorded_length = Some(len));
    world.open_dimension_label("40.162");
    type_keys_and_return(world, &["4", "5"]);
    world.expect_annotation("45");
    world.escape();
    world.pump(Vec::new());
    measure_both_exposed_endpoints(world);
    world.click_text("Done");
    world.pump(Vec::new());
    world.expect_ready();
}

#[then("the retained annotation reads 45 and the longer line form returns")]
fn annotation_45_longer_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("45");
    let before = with_state(|s| s.recorded_length.unwrap());
    let now = line_length(world, 0);
    assert!(
        now > before + 0.1,
        "expected longer line than {before}, got {now}"
    );
}

#[given("the user reopens d70 for editing")]
fn reopen_d70_for_editing(world: &mut ApplicationWorld) {
    let len = line_length(world, 0);
    with_state(|s| s.recorded_length = Some(len));
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    world.open_dimension_label("45");
    expect_editor_selected(world, "d70", "45 mm");
}

#[given("the user reopens d70 with 45 mm selected")]
fn reopen_d70_45_selected(world: &mut ApplicationWorld) {
    reopen_d70_for_editing(world);
}

#[when("5 is typed and Escape is pressed")]
#[when("5 then Escape are performed")]
fn type_5_and_escape(world: &mut ApplicationWorld) {
    world.type_text("5");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("the editor closes and annotation 45 remains")]
#[then("the editor closes with annotation 45 retained")]
fn editor_closes_annotation_45_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("45");
}

#[then("the preceding visible line remains")]
fn preceding_visible_line_remains(world: &mut ApplicationWorld) {
    let expected = with_state(|s| s.recorded_length.unwrap());
    let now = line_length(world, 0);
    assert!(
        (now - expected).abs() < 1e-4,
        "expected unchanged line length {expected}, got {now}"
    );
}
