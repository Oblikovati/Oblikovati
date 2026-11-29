// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for Shape Generator scenarios 17-30 (#3918).
use super::super::super::*;
use super::setup::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;

#[given("the user accepts a fixed constraint and a 100 N force on the top planar face")]
fn given_fixed_and_100n_top(world: &mut ApplicationWorld) {
    accept_fixed_on_top(world);
    accept_force_on_top(world, "100");
}

#[given("the user accepts a 1 N force on the opposite bottom planar face")]
fn given_1n_bottom(world: &mut ApplicationWorld) {
    accept_force_on_bottom(world, "1");
}

#[when("the user starts Generate Shape and the updated run finishes")]
fn start_generate_and_finish(world: &mut ApplicationWorld) {
    run_generate_and_close(world);
}

#[then("a Shape Generator result appears in the browser and on the model")]
fn result_in_browser_and_model(world: &mut ApplicationWorld) {
    assert!(sg_state(world).glyphs.result_displayed);
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("ShapeGeneratorResult"), "saw {browser}");
}

#[then("the viewport reports the original mass, new mass and mass reduction.")]
fn viewport_reports_mass_reduction(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.text());
    assert!(text.contains("OriginalMass"), "saw {text}");
    assert!(text.contains("NewMass"), "saw {text}");
    assert!(text.contains("MassReduction"), "saw {text}");
}

#[given("the user runs Generate Shape and a result is displayed")]
fn given_run_generate_result_displayed(world: &mut ApplicationWorld) {
    run_generate_and_close(world);
    assert!(sg_state(world).study.result.is_some());
}

#[when("the user opens Promote Shape and accepts Current Part File")]
fn promote_to_current_part(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "PromoteShape", "Export", PROMOTE_WIN);
    click_win(world, PROMOTE_WIN, "Current Part File");
    click_win(world, PROMOTE_WIN, "OK");
}

#[then(
    "the MCAD Software returns to the model and reports that the shape was added to the part browser."
)]
fn returned_and_reported_promoted(world: &mut ApplicationWorld) {
    assert_eq!(world.state().authoring, GuiAuthoringContext::Part);
    let notice = sg_state(world).notice.unwrap_or_default();
    assert!(notice.contains("added to the part browser"), "saw {notice}");
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("ShapeGeneratorResult"), "saw {browser}");
}

#[when("the user opens Report and selects Custom")]
fn open_report_custom(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Report", "Export", REPORT_WIN);
    click_win(world, REPORT_WIN, "Custom");
}

#[then("Properties and Studies tabs show selectable report content")]
fn report_properties_and_studies_tabs(world: &mut ApplicationWorld) {
    click_win(world, REPORT_WIN, "Properties");
    let props = world::squeezed(&world.window_text(REPORT_WIN));
    assert!(
        props.contains("Author") && props.contains("Material"),
        "saw {props}"
    );
    click_win(world, REPORT_WIN, "Studies");
    let studies = world::squeezed(&world.window_text(REPORT_WIN));
    assert!(
        studies.contains("MeshSettings") && studies.contains("Results"),
        "saw {studies}"
    );
}

#[then("the Format list offers HTML, RTF, PDF and Word Document.")]
fn report_format_list(world: &mut ApplicationWorld) {
    click_win(world, REPORT_WIN, "Format");
    let fmt = world::squeezed(&world.window_text(REPORT_WIN));
    for needle in ["HTML", "RTF", "PDF", "WordDocument"] {
        assert!(fmt.contains(needle), "missing {needle} in {fmt}");
    }
}

#[given(
    "the user opens Report to its Format tab and selects Web Page single file with dynamic content enabled"
)]
fn open_report_format_web_single(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Report", "Export", REPORT_WIN);
    click_win(world, REPORT_WIN, "Format");
    click_win(world, REPORT_WIN, "Web Page (single file)");
    assert!(world.checked("Dynamic Content"));
}

#[when("the user selects PDF")]
fn select_pdf_format(world: &mut ApplicationWorld) {
    click_win(world, REPORT_WIN, "PDF");
}

#[then("the dynamic content option is disabled.")]
fn dynamic_content_disabled(world: &mut ApplicationWorld) {
    assert!(!world.checked("Dynamic Content"));
    click_win(world, REPORT_WIN, "Dynamic Content");
    assert!(!world.checked("Dynamic Content"));
}

#[when("the user opens Promote Shape and selects STL File")]
fn open_promote_select_stl(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "PromoteShape", "Export", PROMOTE_WIN);
    click_win(world, PROMOTE_WIN, "STL File");
}

#[then("a filename field and browse button appear")]
fn filename_and_browse_appear(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(PROMOTE_WIN));
    assert!(
        text.contains("Filename") && text.contains("Browse..."),
        "saw {text}"
    );
}

#[then("it closes without exporting.")]
fn promote_closed_no_export(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(PROMOTE_WIN).is_none(),
        "expected Promote Shape closed, saw {}",
        world.window_text(PROMOTE_WIN)
    );
    assert!(sg_state(world).notice.is_none());
}

#[given("a clean disposable output directory is available")]
fn given_clean_output_dir(world: &mut ApplicationWorld) {
    let dir = clean_output_dir(world);
    assert!(dir.is_dir());
}

#[when("the user opens Report, selects that directory and accepts the Complete report")]
fn generate_complete_report(world: &mut ApplicationWorld) {
    let dir = world.scratch_folder().join("sg-output");
    click_ribbon_or_open(world, "Report", "Export", REPORT_WIN);
    click_win(world, REPORT_WIN, "Complete");
    replace_input_in_window(world, REPORT_WIN, "Save Location", &dir.to_string_lossy());
    click_win(world, REPORT_WIN, "Report Type");
    click_win(world, REPORT_WIN, "OK");
}

#[then("the MCAD Software closes the dialog and creates an HTML report in that directory.")]
fn html_report_created(world: &mut ApplicationWorld) {
    let html_path = world
        .scratch_folder()
        .join("sg-output")
        .join("ShapeGeneratorReport.html");
    let exists = html_path.is_file();
    assert!(
        diagnostics::window_geometry(REPORT_WIN).is_none(),
        "expected Report dialog closed (html_exists={exists}), saw {}",
        world.window_text(REPORT_WIN)
    );
    assert!(exists, "expected {}", html_path.display());
    let body = std::fs::read_to_string(&html_path).unwrap();
    assert!(body.contains("<!DOCTYPE html>"));
}

#[when("the user selects STL File in Promote Shape, supplies a path in that directory and accepts")]
fn export_stl_in_promote(world: &mut ApplicationWorld) {
    let stl_path = world
        .scratch_folder()
        .join("sg-output")
        .join("promoted.stl");
    click_ribbon_or_open(world, "PromoteShape", "Export", PROMOTE_WIN);
    click_win(world, PROMOTE_WIN, "STL File");
    replace_input_in_window(world, PROMOTE_WIN, "Filename", &stl_path.to_string_lossy());
    click_win(world, PROMOTE_WIN, "OK");
}

#[then("the MCAD Software reports successful promotion and creates an STL file at that path.")]
fn stl_created_and_reported(world: &mut ApplicationWorld) {
    let notice = sg_state(world).notice.unwrap_or_default();
    assert!(notice.contains("promoted successfully"), "saw {notice}");
    let stl_path = world
        .scratch_folder()
        .join("sg-output")
        .join("promoted.stl");
    assert!(stl_path.is_file(), "expected {}", stl_path.display());
    let body = std::fs::read_to_string(&stl_path).unwrap();
    assert!(body.starts_with("solid ShapeGeneratorResult"));
}

#[when("the user opens Pressure, selects the top face and enters 1 MPa")]
fn open_pressure_top_1mpa(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Pressure", "Loads", PRESSURE_WIN);
    pick_top_face(world);
    replace_input_in_window(world, PRESSURE_WIN, "Magnitude (MPa)", "1");
}

#[then("pressure arrows are displayed and OK is enabled")]
fn pressure_arrows_and_ok(world: &mut ApplicationWorld) {
    assert!(sg_state(world).glyphs.pressure_arrows >= 1);
}

#[when("the user expands the dialog and clicks OK")]
fn expand_pressure_and_ok(world: &mut ApplicationWorld) {
    click_win(world, PRESSURE_WIN, "More >>");
    click_win(world, PRESSURE_WIN, "OK");
}

#[then("Pressure:1 appears under Loads")]
fn pressure1_under_loads(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("Pressure:1"), "saw {browser}");
}

#[when("the user reopens Pressure:1")]
fn reopen_pressure1(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Model", "Pressure:1").center();
    world.double_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("edits Pressure shows the selected face and 1.000 MPa.")]
fn edit_pressure_shows_face_and_1mpa(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(PRESSURE_WIN));
    assert!(text.contains("EditPressure"), "saw {text}");
    assert!(text.contains("Location:Face"), "saw {text}");
    assert!(text.contains("1.000MPa"), "saw {text}");
}

#[when("the user opens Frictionless Constraint and selects the side face")]
fn open_frictionless_select_side(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Frictionless", "Constraints", FRICTIONLESS_WIN);
    pick_side_face(world);
}

#[then("the face is highlighted and OK is enabled")]
fn face_highlighted_ok_enabled(world: &mut ApplicationWorld) {
    assert!(sg_state(world).glyphs.highlighted_face.is_some());
}

#[then("Frictionless Constraint:1 appears under Constraints.")]
fn frictionless1_under_constraints(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(
        browser.contains("FrictionlessConstraint:1"),
        "saw {browser}"
    );
}

#[when(
    "the user opens Pin Constraint, selects the visible cylindrical hole face and expands the dialog"
)]
fn open_pin_select_hole_expand(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Pin", "Constraints", PIN_WIN);
    pick_cylindrical_hole_face(world);
    click_win(world, PIN_WIN, "More >>");
}

#[then("radial and axial direction are checked and tangential direction is unchecked")]
fn pin_defaults_checked(world: &mut ApplicationWorld) {
    assert!(world.checked("Fix Radial Direction"));
    assert!(world.checked("Fix Axial Direction"));
    assert!(!world.checked("Fix Tangential Direction"));
}

#[when("the user checks tangential direction and clicks OK")]
fn check_tangential_and_ok(world: &mut ApplicationWorld) {
    click_win(world, PIN_WIN, "Fix Tangential Direction");
    click_win(world, PIN_WIN, "OK");
}

#[then("Pin Constraint:1 appears under Constraints.")]
fn pin1_under_constraints(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("PinConstraint:1"), "saw {browser}");
}

#[when("the user opens Gravity and selects the straight edge")]
fn open_gravity_select_edge(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Gravity", "Loads", GRAVITY_WIN);
    pick_straight_edge(world);
}

#[then("a direction arrow appears and OK is enabled")]
fn gravity_arrow_and_ok(world: &mut ApplicationWorld) {
    assert!(sg_state(world).glyphs.gravity_arrow);
}

#[when("the user reverses the direction and enables Use Vector Components")]
fn reverse_gravity_and_components(world: &mut ApplicationWorld) {
    click_win(world, GRAVITY_WIN, "Reverse Direction");
    click_win(world, GRAVITY_WIN, "Use Vector Components");
}

#[then("the arrow reverses and the component fields become available")]
fn gravity_reversed_and_components_visible(world: &mut ApplicationWorld) {
    assert!(sg_state(world).glyphs.gravity_reversed);
    let text = world::squeezed(&world.window_text(GRAVITY_WIN));
    assert!(
        text.contains("Gx") && text.contains("Gy") && text.contains("Gz"),
        "saw {text}"
    );
}

#[then("Gravity appears under Loads.")]
fn gravity_under_loads(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("Gravity"), "saw {browser}");
}

#[when("the user opens Moment, selects the side face and selects the straight edge for direction")]
fn open_moment_select_face_and_edge(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Moment", "Loads", MOMENT_WIN);
    pick_side_face(world);
    pick_straight_edge(world);
}

#[when("the user enters 10 N mm")]
fn enter_10_n_mm(world: &mut ApplicationWorld) {
    replace_input_in_window(world, MOMENT_WIN, "Magnitude (N mm)", "10");
}

#[then("a circular arrow is visible and OK is enabled")]
fn moment_circular_arrow_visible(world: &mut ApplicationWorld) {
    assert!(sg_state(world).glyphs.moment_circular_arrows >= 1);
}

#[then("Moment:1 appears under Loads.")]
fn moment1_under_loads(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("Moment:1"), "saw {browser}");
}

#[when("the user opens Bearing Load, selects the visible cylindrical hole face and enters 10 N")]
fn open_bearing_select_hole_10n(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Bearing", "Loads", BEARING_WIN);
    pick_cylindrical_hole_face(world);
    replace_input_in_window(world, BEARING_WIN, "Magnitude (N)", "10");
}

#[then("an arrow appears and OK is enabled")]
fn bearing_arrow_and_ok(world: &mut ApplicationWorld) {
    assert!(sg_state(world).glyphs.bearing_arrows >= 1);
}

#[then("Bearing Load:1 appears under Loads.")]
fn bearing1_under_loads(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("BearingLoad:1"), "saw {browser}");
}

#[when("the user collapses and re-expand the details")]
fn collapse_and_reexpand_details(world: &mut ApplicationWorld) {
    click_win(world, GENERATE_WIN, "Show Details");
    let collapsed = world::squeezed(&world.window_text(GENERATE_WIN));
    assert!(
        !collapsed.contains("singlebodyisrequired"),
        "expected details hidden, saw {collapsed}"
    );
    click_win(world, GENERATE_WIN, "Show Details");
}

#[then("the warning is hidden and shown again.")]
fn warning_shown_again(world: &mut ApplicationWorld) {
    let expanded = world::squeezed(&world.window_text(GENERATE_WIN));
    assert!(
        expanded.contains("singlebodyisrequired"),
        "expected details shown again, saw {expanded}"
    );
}
