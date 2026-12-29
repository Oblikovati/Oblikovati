// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Shape Generator (part 1: generate, promote, report, pressure, constraints) (#4305).

use super::shape_generator_output::{
    has_facets, mass_values, new_output, output_directory, output_files,
};
use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::select_refs,
        preview_view,
        shared::{
            assert_panel_closed, click_part_widget, double_click_part_widget, wait_for_widgets,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::path::PathBuf;

/// The browser row that a finished run makes.
const RESULT_ROW: &str = "Shape Generator Result";

#[given("the user accepts a fixed constraint and a 100 N force on the top planar face")]
fn sg_given_fixed_and_100n_top(world: &mut BddWorld) {
    click_part_widget(world, "Fixed");
    select_refs(world, &["body/0/face/0"]);
    click_part_widget(world, "OK");
    apply_force(world, "body/0/face/0", "100 N");
}

#[given("the user accepts a 1 N force on the opposite bottom planar face")]
fn sg_given_1n_bottom(world: &mut BddWorld) {
    apply_force(world, "body/0/face/1", "1 N");
}

/// The browser row "Force:1" has the name of the command in it, thus the click needs the button.
pub(super) fn apply_force(world: &mut BddWorld, face: &str, magnitude: &str) {
    panel::press(world, "Force", "button");
    select_refs(world, &[face]);
    panel::enter(world, "Magnitude", magnitude);
    click_part_widget(world, "OK");
    expect::panel_open(world, &["Force"], false);
}

#[when("the user starts Generate Shape and the updated run finishes")]
fn sg_start_generate_and_finish(world: &mut BddWorld) {
    // The row is new only when it was not there before the run.
    expect::browser_rows(world, &[RESULT_ROW], false);
    click_part_widget(world, "Generate Shape");
    click_part_widget(world, "Run");
}

#[then("a Shape Generator result appears in the browser and on the model")]
fn sg_result_in_browser_and_model(world: &mut BddWorld) {
    expect::browser_rows(world, &[RESULT_ROW], true);
}

#[then("the viewport reports the original mass, new mass and mass reduction.")]
fn sg_viewport_reports_mass_reduction(world: &mut BddWorld) {
    let shown = wait_for_widgets(world, "an original, a new and a removed mass", |nodes| {
        nodes.iter().find_map(|node| mass_values(&node.name))
    });
    let [original, new, reduction] = shown;
    let removed = original - new;
    assert!(
        new > 0.0 && removed > 0.0,
        "expected a smaller mass, got {original} kg and {new} kg"
    );
    // The reduction is a mass, or a share that the application shows as a whole percentage.
    let percent = removed / original * 100.0;
    assert!(
        (reduction - removed).abs() <= 0.002 || (reduction - percent).abs() <= 1.0,
        "expected a reduction of {removed} kg or {percent} %, got {reduction}"
    );
}

#[given("the user runs Generate Shape and a result is displayed")]
fn sg_given_run_generate_result_displayed(world: &mut BddWorld) {
    sg_start_generate_and_finish(world);
    expect::browser_rows(world, &[RESULT_ROW], true);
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
    expect::text_absent(world, &["Finish Analysis"]);
    expect::status(world, &["added to part browser"]);
    expect::browser_rows(world, &["Shape Generator Mesh"], true);
}

#[when("the user opens Report and selects Custom")]
fn sg_open_report_custom(world: &mut BddWorld) {
    click_part_widget(world, "Report");
    click_part_widget(world, "Custom");
}

#[then("Properties and Studies tabs show selectable report content")]
fn sg_report_properties_and_studies_tabs(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Properties", "Studies"], true);
}

#[then("the Format list offers HTML, RTF, PDF and Word Document.")]
fn sg_report_format_list(world: &mut BddWorld) {
    panel::press(world, "Format", "list item");
    expect::text_shown(world, &["HTML", "RTF", "PDF", "Word Document"]);
}

#[given(
    "the user opens Report to its Format tab and selects Web Page single file with dynamic content enabled"
)]
fn sg_open_report_format_web_single(world: &mut BddWorld) {
    click_part_widget(world, "Report");
    click_part_widget(world, "Format");
    panel::choose(world, "Format", "Web Page Single File");
    expect::widget_checked(world, &["Dynamic Content"], true);
}

#[when("the user selects PDF")]
fn sg_select_pdf_format(world: &mut BddWorld) {
    panel::choose(world, "Format", "PDF");
}

#[then("the dynamic content option is disabled.")]
fn sg_dynamic_content_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Dynamic Content"], false);
}

#[when("the user opens Promote Shape and selects STL File")]
fn sg_open_promote_select_stl(world: &mut BddWorld) {
    click_part_widget(world, "Promote Shape");
    click_part_widget(world, "STL File");
}

#[then("a filename field and browse button appear")]
fn sg_filename_and_browse_appear(world: &mut BddWorld) {
    expect::field_enabled(world, "Filename", true);
    expect::widget_enabled(world, &["Browse"], true);
}

#[then("it closes without exporting.")]
fn sg_promote_closed_no_export(world: &mut BddWorld) {
    assert_panel_closed(world, "Promote Shape");
    assert_eq!(output_files(world, "stl"), Vec::<PathBuf>::new());
}

#[given("a clean disposable output directory is available")]
fn sg_given_clean_output_dir(world: &mut BddWorld) {
    let directory = output_directory(world);
    std::fs::create_dir(&directory).expect("create the output directory");
}

#[when("the user opens Report, selects that directory and accepts the Complete report")]
fn sg_generate_complete_report(world: &mut BddWorld) {
    let directory = output_directory(world);
    click_part_widget(world, "Report");
    panel::enter(world, "Directory", &directory.to_string_lossy());
    panel::choose(world, "Scope", "Complete");
    click_part_widget(world, "OK");
}

#[then("the MCAD Software closes the dialog and creates an HTML report in that directory.")]
fn sg_html_report_created(world: &mut BddWorld) {
    assert_panel_closed(world, "Report");
    let text = String::from_utf8(new_output(world, "html")).expect("the report is text");
    let is_page = text.to_ascii_lowercase().contains("<html");
    assert!(is_page, "report: expected a web page, got {text:.200?}");
}

#[when("the user selects STL File in Promote Shape, supplies a path in that directory and accepts")]
fn sg_export_stl_in_promote(world: &mut BddWorld) {
    click_part_widget(world, "Promote Shape");
    click_part_widget(world, "STL File");
    let target = output_directory(world).join("promoted.stl");
    panel::enter(world, "Filename", &target.to_string_lossy());
    click_part_widget(world, "OK");
}

#[then("the MCAD Software reports successful promotion and creates an STL file at that path.")]
fn sg_stl_created_and_reported(world: &mut BddWorld) {
    assert_panel_closed(world, "Promote Shape");
    expect::status(world, &["promoted"]);
    let stl = new_output(world, "stl");
    assert!(
        has_facets(&stl),
        "STL file of {} bytes: expected facets",
        stl.len()
    );
}

#[when("the user opens Pressure, selects the top face and enters 1 MPa")]
fn sg_open_pressure_top_1mpa(world: &mut BddWorld) {
    click_part_widget(world, "Pressure");
    select_refs(world, &["body/0/face/0"]);
    panel::enter(world, "Magnitude", "1 MPa");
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
    expect::browser_rows(world, &["Pressure:1"], true);
}

#[when("the user reopens Pressure:1")]
fn sg_reopen_pressure1(world: &mut BddWorld) {
    double_click_part_widget(world, "Pressure:1");
}

#[then("edits Pressure shows the selected face and 1.000 MPa.")]
fn sg_edit_pressure_shows_face_and_1mpa(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Pressure"], true);
    expect::field_value(world, "Location", "1");
    expect::field_value(world, "Magnitude", "1.000 MPa");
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
    expect::browser_rows(world, &["Frictionless Constraint:1"], true);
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
    expect::widget_checked(world, &["Radial", "Axial"], true);
    expect::widget_checked(world, &["Tangential"], false);
}

#[when("the user checks tangential direction and clicks OK")]
fn sg_check_tangential_and_ok(world: &mut BddWorld) {
    click_part_widget(world, "Tangential");
    click_part_widget(world, "OK");
}
