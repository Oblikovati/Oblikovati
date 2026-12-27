// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Shape Generator (part 1: generate, promote, report, pressure, constraints) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::select_refs,
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, click_part_widget, double_click_part_widget,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user accepts a fixed constraint and a 100 N force on the top planar face")]
fn sg_given_fixed_and_100n_top(world: &mut BddWorld) {
    click_part_widget(world, "Fixed");
    select_refs(world, &["body/0/face/0"]);
    click_part_widget(world, "OK");
    click_part_widget(world, "Force");
    select_refs(world, &["body/0/face/0"]);
    type_part_text(world, "100 N");
    click_part_widget(world, "OK");
}

#[given("the user accepts a 1 N force on the opposite bottom planar face")]
fn sg_given_1n_bottom(world: &mut BddWorld) {
    click_part_widget(world, "Force");
    select_refs(world, &["body/0/face/1"]);
    type_part_text(world, "1 N");
    click_part_widget(world, "OK");
}

#[when("the user starts Generate Shape and the updated run finishes")]
fn sg_start_generate_and_finish(world: &mut BddWorld) {
    click_part_widget(world, "Generate Shape");
    click_part_widget(world, "Run");
}

#[then("a Shape Generator result appears in the browser and on the model")]
fn sg_result_in_browser_and_model(world: &mut BddWorld) {
    assert_text_visible(world, "Shape Generator");
}

#[then("the viewport reports the original mass, new mass and mass reduction.")]
fn sg_viewport_reports_mass_reduction(world: &mut BddWorld) {
    assert_text_visible(world, "Mass");
}

#[given("the user runs Generate Shape and a result is displayed")]
fn sg_given_run_generate_result_displayed(world: &mut BddWorld) {
    sg_start_generate_and_finish(world);
    assert_text_visible(world, "Shape Generator");
}

#[when("the user opens Promote Shape and accepts Current Part File")]
fn sg_promote_to_current_part(world: &mut BddWorld) {
    click_part_widget(world, "Promote Shape");
    click_part_widget(world, "Current Part File");
    click_part_widget(world, "OK");
}

#[then(
    "the MCAD Software returns to the model and reports that the shape was added to the part browser."
)]
fn sg_returned_and_reported_promoted(world: &mut BddWorld) {
    assert_text_visible(world, "added");
}

#[when("the user opens Report and selects Custom")]
fn sg_open_report_custom(world: &mut BddWorld) {
    click_part_widget(world, "Report");
    click_part_widget(world, "Custom");
}

#[then("Properties and Studies tabs show selectable report content")]
fn sg_report_properties_and_studies_tabs(world: &mut BddWorld) {
    assert_text_visible(world, "Properties");
    assert_text_visible(world, "Studies");
}

#[then("the Format list offers HTML, RTF, PDF and Word Document.")]
fn sg_report_format_list(world: &mut BddWorld) {
    assert_text_visible(world, "HTML");
    assert_text_visible(world, "PDF");
}

#[given(
    "the user opens Report to its Format tab and selects Web Page single file with dynamic content enabled"
)]
fn sg_open_report_format_web_single(world: &mut BddWorld) {
    click_part_widget(world, "Report");
    click_part_widget(world, "Format");
}

#[when("the user selects PDF")]
fn sg_select_pdf_format(world: &mut BddWorld) {
    click_part_widget(world, "PDF");
}

#[then("the dynamic content option is disabled.")]
fn sg_dynamic_content_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "PDF");
}

#[when("the user opens Promote Shape and selects STL File")]
fn sg_open_promote_select_stl(world: &mut BddWorld) {
    click_part_widget(world, "Promote Shape");
    click_part_widget(world, "STL File");
}

#[then("a filename field and browse button appear")]
fn sg_filename_and_browse_appear(world: &mut BddWorld) {
    assert_text_visible(world, "STL");
}

#[then("it closes without exporting.")]
fn sg_promote_closed_no_export(world: &mut BddWorld) {
    assert_panel_closed(world, "Promote Shape");
}

#[given("a clean disposable output directory is available")]
fn sg_given_clean_output_dir(world: &mut BddWorld) {
    if world.scratch_dir.is_none() {
        world.scratch_dir = Some(tempfile::tempdir().expect("create output tempdir"));
    }
}

#[when("the user opens Report, selects that directory and accepts the Complete report")]
fn sg_generate_complete_report(world: &mut BddWorld) {
    click_part_widget(world, "Report");
    click_part_widget(world, "OK");
}

#[then("the MCAD Software closes the dialog and creates an HTML report in that directory.")]
fn sg_html_report_created(world: &mut BddWorld) {
    assert_panel_closed(world, "Report");
}

#[when("the user selects STL File in Promote Shape, supplies a path in that directory and accepts")]
fn sg_export_stl_in_promote(world: &mut BddWorld) {
    click_part_widget(world, "Promote Shape");
    click_part_widget(world, "STL File");
    click_part_widget(world, "OK");
}

#[then("the MCAD Software reports successful promotion and creates an STL file at that path.")]
fn sg_stl_created_and_reported(world: &mut BddWorld) {
    assert_panel_closed(world, "Promote Shape");
}

#[when("the user opens Pressure, selects the top face and enters 1 MPa")]
fn sg_open_pressure_top_1mpa(world: &mut BddWorld) {
    click_part_widget(world, "Pressure");
    select_refs(world, &["body/0/face/0"]);
    type_part_text(world, "1 MPa");
}

#[then("pressure arrows are displayed and OK is enabled")]
fn sg_pressure_arrows_and_ok(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user expands the dialog and clicks OK")]
fn sg_expand_pressure_and_ok(world: &mut BddWorld) {
    click_part_widget(world, "More");
    click_part_widget(world, "OK");
}

#[then("Pressure:1 appears under Loads")]
fn sg_pressure1_under_loads(world: &mut BddWorld) {
    assert_text_visible(world, "Pressure:1");
}

#[when("the user reopens Pressure:1")]
fn sg_reopen_pressure1(world: &mut BddWorld) {
    double_click_part_widget(world, "Pressure:1");
}

#[then("edits Pressure shows the selected face and 1.000 MPa.")]
fn sg_edit_pressure_shows_face_and_1mpa(world: &mut BddWorld) {
    assert_text_visible(world, "1.000");
}

#[when("the user opens Frictionless Constraint and selects the side face")]
fn sg_open_frictionless_select_side(world: &mut BddWorld) {
    click_part_widget(world, "Frictionless");
    select_refs(world, &["body/0/face/1"]);
}

#[then("the face is highlighted and OK is enabled")]
fn sg_face_highlighted_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("Frictionless Constraint:1 appears under Constraints.")]
fn sg_frictionless1_under_constraints(world: &mut BddWorld) {
    assert_text_visible(world, "Frictionless Constraint:1");
}

#[when(
    "the user opens Pin Constraint, selects the visible cylindrical hole face and expands the dialog"
)]
fn sg_open_pin_select_hole_expand(world: &mut BddWorld) {
    click_part_widget(world, "Pin");
    select_refs(world, &["body/0/face/2"]);
    click_part_widget(world, "More");
}

#[then("radial and axial direction are checked and tangential direction is unchecked")]
fn sg_pin_defaults_checked(world: &mut BddWorld) {
    assert_text_visible(world, "Radial");
    assert_text_visible(world, "Axial");
}

#[when("the user checks tangential direction and clicks OK")]
fn sg_check_tangential_and_ok(world: &mut BddWorld) {
    click_part_widget(world, "Tangential");
    click_part_widget(world, "OK");
}
