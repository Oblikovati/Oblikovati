// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/centerline`: scenarios 08–11 (Measure length, separation, scaling, reopen).
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use super::dimension::dimension_two_lines_at;
use super::helpers::*;
use crate::HeadWork;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn close_measure_panel(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        world.click_text("Done");
        world.pump(Vec::new());
    }
    assert!(
        diagnostics::window_geometry("Measure").is_none(),
        "expected Measure panel to close"
    );
}

fn measure_two_lines(
    world: &mut ApplicationWorld,
    first: oblikovati_model::sketch::SketchEntityId,
    second: oblikovati_model::sketch::SketchEntityId,
) {
    close_measure_panel(world);
    clear_selection(world);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let p1 = line_pixel(world, first, 0.3);
    let p2 = line_pixel(world, second, 0.3);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
    world.pump(Vec::new());
}

// centerline-08
#[given("the upper regular line has been measured as 12.767 mm")]
fn upper_regular_measured_12_767(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    expect_line_centerline(world, upper, false);
    select_line(world, upper, 0.5);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    world.expect_measure("Length 12.767 mm");
    close_measure_panel(world);
}

#[when("the user choose Centerline from its context menu")]
fn choose_centerline_from_context_menu(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    open_line_context_menu(world, upper, 0.5);
    click_popup_label(world, "Centerline");
    expect_line_centerline(world, upper, true);
}

#[when("the user press M with the converted curve selected")]
fn press_m_with_converted_curve_selected(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    select_line(world, upper, 0.5);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
}

#[then("Measure reports Curve length 12.767 mm")]
fn measure_reports_curve_length_12_767(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 12.767 mm");
}

// centerline-09
#[given("the upper line has been converted to Centerline and the lower line remains regular")]
fn upper_converted_lower_regular(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    open_line_context_menu(world, upper, 0.5);
    click_popup_label(world, "Centerline");
    expect_line_centerline(world, upper, true);
    expect_line_centerline(world, lower, false);
}

#[given("Measure reports minimum distance 3.404 mm and angle 0 degrees")]
fn measure_reports_3_404_and_0_deg(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    measure_two_lines(world, upper, lower);
    world.expect_measure("Minimum distance 3.404 mm");
    world.expect_measure("Angle 0.00 deg");
    close_measure_panel(world);
}

#[when("the user dimension the Centerline followed by the regular reference")]
fn dimension_centerline_then_regular(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    dimension_two_lines_at(world, upper, lower);
}

#[then("Edit Dimension d0 selects 6.8088052 mm and the preview has a diameter prefix")]
fn edit_dimension_d0_selects_6_808_and_preview_diameter(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("d0") && text.contains("6.8088052mm"),
        "expected d0 with 6.8088052 mm in Edit Dimension, got {text:?}"
    );
    assert!(
        world.text_is_selected("6.8088052mm"),
        "expected 6.8088052 mm selected"
    );
    let preview = world
        .observed_rows
        .as_deref()
        .expect("expected captured live preview annotation");
    assert!(
        preview.contains('\u{2300}'),
        "expected diameter prefix in live preview, got {preview:?}"
    );
}

#[when("the user type 8 and accept then exit General Dimension")]
fn type_8_accept_and_exit_dimension(world: &mut ApplicationWorld) {
    world.type_text("8");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    exit_general_dimension(world);
}

#[when("the user measure the same two curves")]
#[when("the user measure the Centerline and its regular parallel reference")]
fn measure_centerline_and_regular(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    measure_two_lines(world, upper, lower);
}

#[then("their minimum distance is 4.000 mm and angle is 0 degrees")]
#[then("minimum distance is 4.000 mm and angle is 0 degrees")]
fn min_distance_4_angle_0(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 4.000 mm");
    world.expect_measure("Angle 0.00 deg");
}

#[then("the retained diameter-style annotation displays 8")]
fn retained_diameter_annotation_displays_8(world: &mut ApplicationWorld) {
    world.expect_annotation("\u{2300}8");
}

// centerline-10
#[given("the upper line is a Centerline and the lower line remains regular")]
fn upper_is_centerline_lower_is_regular(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    expect_line_centerline(world, upper, true);
    expect_line_centerline(world, lower, false);
}

#[given("construction guides constrain their movement while the reference lines remain selectable")]
fn construction_guides_present(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let has_construction = geometry
        .lines()
        .iter()
        .any(|line| geometry.is_construction(line.id).unwrap_or(false));
    assert!(has_construction, "expected construction guide lines");
    assert_eq!(world.dimensions_needed(), 1, "expected 1 DOF before d0");
}

#[given("the source and regular reference measure 12.767 mm and 8.511 mm before d0")]
fn source_and_regular_measure_before_d0(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    measure_two_lines(world, upper, lower);
    world.expect_measure("Length 12.767 mm");
    world.expect_measure("Length 8.511 mm");
    close_measure_panel(world);
}

#[when(
    "the user dimensions the Centerline and the regular reference, accepts the new diameter-style d0 at 8 mm"
)]
fn dimension_and_accept_d0_at_8mm(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    dimension_two_lines_at(world, upper, lower);
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("d0"),
        "expected d0 in Edit Dimension: {text:?}"
    );
    world.type_text("8");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user exits General Dimension and measures both curves")]
fn exit_dimension_and_measure_both(world: &mut ApplicationWorld) {
    exit_general_dimension(world);
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    measure_two_lines(world, upper, lower);
}

#[then("the same curves measure 15.000 mm and 10.000 mm")]
#[then("their lengths are 15.000 mm and 10.000 mm")]
fn curves_measure_15_and_10(world: &mut ApplicationWorld) {
    world.expect_measure("Length 15.000 mm");
    world.expect_measure("Length 10.000 mm");
}

#[then("their gap measures 4.000 mm")]
fn gap_measures_4mm(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 4.000 mm");
}

// centerline-11
#[given("`fixtures/cad/centerline/saved-diameter-8mm.opd` has been opened and closed")]
fn saved_diameter_opened_and_closed(world: &mut ApplicationWorld) {
    let path = scenario_root().join("fixtures/cad/centerline/saved-diameter-8mm.opd");
    world.saved_path = Some(path.clone());
    world.open_fixture(&path);
    let id = world.active_id();
    world
        .app()
        .owner
        .close_document_from_gui(&oblikovati_api::wire::CloseDocumentArgs { id, force: false })
        .unwrap();
    world.pump(Vec::new());
}

#[when("the user reopens the same part in this session and edits Sketch1")]
fn reopen_same_part_and_edit_sketch1(world: &mut ApplicationWorld) {
    let path = world
        .saved_path
        .clone()
        .expect("expected saved fixture path");
    world.reopen_through_dialog(&path);
    world.pump(Vec::new());
    edit_sketch1(world);
}

#[when("the user inspects the upper line context menu")]
fn inspect_upper_line_context_menu(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    open_line_context_menu(world, upper, 0.5);
}

#[then("Centerline is checked")]
fn centerline_is_checked(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| ctx.centerline),
        "expected Centerline checked in context menu"
    );
    world.expect_text("Centerline");
    world.escape();
    world.pump(Vec::new());
}

#[when("the user close Measure and reopen the diameter-style annotation using General Dimension")]
fn close_measure_and_reopen_d0(world: &mut ApplicationWorld) {
    close_measure_panel(world);
    start_general_dimension(world);
    let at = world.exact_run_center("\u{2300}8");
    synthetic_click(world, at);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Ready returns without a dimension edit")]
fn ready_returns_without_dimension_edit(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    assert!(!world.state().dimension_tool_active);
    world.expect_ready();
    world.expect_annotation("\u{2300}8");
}
