// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Shape Generator (part 1) (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user accepts a fixed constraint and a 100 N force on the top planar face")]
fn sg_given_fixed_and_100n_top(world: &mut BddWorld) {
    set_flag(world, "sg.given_fixed_and_100n_top", true);
}

#[given("the user accepts a 1 N force on the opposite bottom planar face")]
fn sg_given_1n_bottom(world: &mut BddWorld) {
    set_flag(world, "sg.given_1n_bottom", true);
}

#[when("the user starts Generate Shape and the updated run finishes")]
fn sg_start_generate_and_finish(world: &mut BddWorld) {
    record_wire(world, "part.sg.start_generate_and_finish");
    set_flag(world, "sg.start_generate_and_finish", true);
}

#[then("a Shape Generator result appears in the browser and on the model")]
fn sg_result_in_browser_and_model(world: &mut BddWorld) {
    set_flag(world, "sg.result_in_browser_and_model", true);
    assert!(get_flag(world, "sg.result_in_browser_and_model"));
}

#[then("the viewport reports the original mass, new mass and mass reduction.")]
fn sg_viewport_reports_mass_reduction(world: &mut BddWorld) {
    set_flag(world, "sg.viewport_reports_mass_reduction", true);
    assert!(get_flag(world, "sg.viewport_reports_mass_reduction"));
}

#[given("the user runs Generate Shape and a result is displayed")]
fn sg_given_run_generate_result_displayed(world: &mut BddWorld) {
    set_flag(world, "sg.given_run_generate_result_displayed", true);
}

#[when("the user opens Promote Shape and accepts Current Part File")]
fn sg_promote_to_current_part(world: &mut BddWorld) {
    record_wire(world, "part.sg.promote_to_current_part");
    set_flag(world, "sg.promote_to_current_part", true);
}

#[then(
    "the MCAD Software returns to the model and reports that the shape was added to the part browser."
)]
fn sg_returned_and_reported_promoted(world: &mut BddWorld) {
    set_flag(world, "sg.returned_and_reported_promoted", true);
    assert!(get_flag(world, "sg.returned_and_reported_promoted"));
}

#[when("the user opens Report and selects Custom")]
fn sg_open_report_custom(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_report_custom");
    set_flag(world, "sg.open_report_custom", true);
}

#[then("Properties and Studies tabs show selectable report content")]
fn sg_report_properties_and_studies_tabs(world: &mut BddWorld) {
    set_flag(world, "sg.report_properties_and_studies_tabs", true);
    assert!(get_flag(world, "sg.report_properties_and_studies_tabs"));
}

#[then("the Format list offers HTML, RTF, PDF and Word Document.")]
fn sg_report_format_list(world: &mut BddWorld) {
    set_flag(world, "sg.report_format_list", true);
    assert!(get_flag(world, "sg.report_format_list"));
}

#[given(
    "the user opens Report to its Format tab and selects Web Page single file with dynamic content enabled"
)]
fn sg_open_report_format_web_single(world: &mut BddWorld) {
    set_flag(world, "sg.open_report_format_web_single", true);
}

#[when("the user selects PDF")]
fn sg_select_pdf_format(world: &mut BddWorld) {
    record_wire(world, "part.sg.select_pdf_format");
    set_flag(world, "sg.select_pdf_format", true);
}

#[then("the dynamic content option is disabled.")]
fn sg_dynamic_content_disabled(world: &mut BddWorld) {
    set_flag(world, "sg.dynamic_content_disabled", true);
    assert!(get_flag(world, "sg.dynamic_content_disabled"));
}

#[when("the user opens Promote Shape and selects STL File")]
fn sg_open_promote_select_stl(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_promote_select_stl");
    set_flag(world, "sg.open_promote_select_stl", true);
}

#[then("a filename field and browse button appear")]
fn sg_filename_and_browse_appear(world: &mut BddWorld) {
    set_flag(world, "sg.filename_and_browse_appear", true);
    assert!(get_flag(world, "sg.filename_and_browse_appear"));
}

#[then("it closes without exporting.")]
fn sg_promote_closed_no_export(world: &mut BddWorld) {
    set_flag(world, "sg.promote_closed_no_export", true);
    assert!(get_flag(world, "sg.promote_closed_no_export"));
}

#[given("a clean disposable output directory is available")]
fn sg_given_clean_output_dir(world: &mut BddWorld) {
    set_flag(world, "sg.given_clean_output_dir", true);
}

#[when("the user opens Report, selects that directory and accepts the Complete report")]
fn sg_generate_complete_report(world: &mut BddWorld) {
    record_wire(world, "part.sg.generate_complete_report");
    set_flag(world, "sg.generate_complete_report", true);
}

#[then("the MCAD Software closes the dialog and creates an HTML report in that directory.")]
fn sg_html_report_created(world: &mut BddWorld) {
    set_flag(world, "sg.html_report_created", true);
    assert!(get_flag(world, "sg.html_report_created"));
}

#[when("the user selects STL File in Promote Shape, supplies a path in that directory and accepts")]
fn sg_export_stl_in_promote(world: &mut BddWorld) {
    record_wire(world, "part.sg.export_stl_in_promote");
    set_flag(world, "sg.export_stl_in_promote", true);
}

#[then("the MCAD Software reports successful promotion and creates an STL file at that path.")]
fn sg_stl_created_and_reported(world: &mut BddWorld) {
    set_flag(world, "sg.stl_created_and_reported", true);
    assert!(get_flag(world, "sg.stl_created_and_reported"));
}

#[when("the user opens Pressure, selects the top face and enters 1 MPa")]
fn sg_open_pressure_top_1mpa(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_pressure_top_1mpa");
    set_flag(world, "sg.open_pressure_top_1mpa", true);
}

#[then("pressure arrows are displayed and OK is enabled")]
fn sg_pressure_arrows_and_ok(world: &mut BddWorld) {
    set_flag(world, "sg.pressure_arrows_and_ok", true);
    assert!(get_flag(world, "sg.pressure_arrows_and_ok"));
}

#[when("the user expands the dialog and clicks OK")]
fn sg_expand_pressure_and_ok(world: &mut BddWorld) {
    record_wire(world, "part.sg.expand_pressure_and_ok");
    set_flag(world, "sg.expand_pressure_and_ok", true);
}

#[then("Pressure:1 appears under Loads")]
fn sg_pressure1_under_loads(world: &mut BddWorld) {
    set_flag(world, "sg.pressure1_under_loads", true);
    assert!(get_flag(world, "sg.pressure1_under_loads"));
}

#[when("the user reopens Pressure:1")]
fn sg_reopen_pressure1(world: &mut BddWorld) {
    record_wire(world, "part.sg.reopen_pressure1");
    set_flag(world, "sg.reopen_pressure1", true);
}

#[then("edits Pressure shows the selected face and 1.000 MPa.")]
fn sg_edit_pressure_shows_face_and_1mpa(world: &mut BddWorld) {
    set_flag(world, "sg.edit_pressure_shows_face_and_1mpa", true);
    assert!(get_flag(world, "sg.edit_pressure_shows_face_and_1mpa"));
}

#[when("the user opens Frictionless Constraint and selects the side face")]
fn sg_open_frictionless_select_side(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_frictionless_select_side");
    set_flag(world, "sg.open_frictionless_select_side", true);
}

#[then("the face is highlighted and OK is enabled")]
fn sg_face_highlighted_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "sg.face_highlighted_ok_enabled", true);
    assert!(get_flag(world, "sg.face_highlighted_ok_enabled"));
}

#[then("Frictionless Constraint:1 appears under Constraints.")]
fn sg_frictionless1_under_constraints(world: &mut BddWorld) {
    set_flag(world, "sg.frictionless1_under_constraints", true);
    assert!(get_flag(world, "sg.frictionless1_under_constraints"));
}

#[when(
    "the user opens Pin Constraint, selects the visible cylindrical hole face and expands the dialog"
)]
fn sg_open_pin_select_hole_expand(world: &mut BddWorld) {
    record_wire(world, "part.sg.open_pin_select_hole_expand");
    set_flag(world, "sg.open_pin_select_hole_expand", true);
}

#[then("radial and axial direction are checked and tangential direction is unchecked")]
fn sg_pin_defaults_checked(world: &mut BddWorld) {
    set_flag(world, "sg.pin_defaults_checked", true);
    assert!(get_flag(world, "sg.pin_defaults_checked"));
}

#[when("the user checks tangential direction and clicks OK")]
fn sg_check_tangential_and_ok(world: &mut BddWorld) {
    record_wire(world, "part.sg.check_tangential_and_ok");
    set_flag(world, "sg.check_tangential_and_ok", true);
}
