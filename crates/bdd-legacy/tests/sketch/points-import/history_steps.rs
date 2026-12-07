// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 09, 10, 10a, 11: Create lines, retained options, Show Format vs import Undo,
//! and Create spline with Undo/Redo.
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use super::helpers::*;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_api::types::OVERRIDE_COLOR_SOURCE;
use oblikovati_gui::GuiSketchGeometryFormatAction;
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};

// Scenario 09
#[given(
    "the user imports the workbook with Create points, then opens Points again and selects the same workbook"
)]
fn import_points_then_reopen_and_select_same(world: &mut ApplicationWorld) {
    let path = workbook_path().to_string_lossy().into_owned();
    import_workbook_with_mode(world, &path, "Create points");
    click_points_in_insert_panel(world);
    select_workbook_from_history(world);
}

#[given("the retained workbook is selected from filename history")]
#[given("the retained coordinate workbook is selected from filename history")]
fn retained_workbook_selected_from_history(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PICKER_TITLE).is_some());
}

#[when("the user choose Create lines and accept File Open Options")]
fn choose_create_lines_and_accept(world: &mut ApplicationWorld) {
    click_options_button(world);
    click_options_radio(world, "Create lines");
    click_options_ok(world);
}

#[when("the user reopen Options")]
#[when("the user open Options")]
fn open_options_dialog(world: &mut ApplicationWorld) {
    click_options_button(world);
}

#[then("Create lines remains selected")]
#[then("the previously accepted Create lines setting is selected")]
fn create_lines_remains_selected(_world: &mut ApplicationWorld) {
    expect_radio_checked("Create lines", true);
    expect_radio_checked("Create points", false);
    expect_radio_checked("Create spline", false);
}

#[when("the user accept Options and open the workbook")]
fn accept_options_and_open_workbook(world: &mut ApplicationWorld) {
    click_options_ok(world);
    click_open_button(world);
}

#[then("Open closes without an error window")]
fn open_closes_without_error(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PICKER_TITLE).is_none());
    assert!(diagnostics::window_geometry(WARNING_TITLE).is_none());
}

#[then("connecting geometry follows the recorded L near the existing imported points")]
fn connecting_geometry_follows_l(world: &mut ApplicationWorld) {
    expect_three_imported_l_points(world);
    expect_connecting_l_lines(world);
}

#[then("status changes from 243 to 249 dimensions needed")]
fn status_changes_to_249(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(249);
}

// Scenario 10 & 10a
#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a line type definition file"
)]
fn scenario_lines_lin_available(_world: &mut ApplicationWorld) {
    let path = scenario_root().join("fixtures/cad/geometry-format/scenario-lines.lin");
    assert!(path.is_file(), "expected .lin file at {path:?}");
}

#[given(
    "the user loads BORDER from the definition file and sets the current format to BORDER, Blue and 3.99 mm with no geometry selected"
)]
fn load_border_and_set_creation_format(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    for action in [
        GuiSketchGeometryFormatAction::RegisterLoadedLineType("BORDER".to_owned()),
        GuiSketchGeometryFormatAction::SetLineType("BORDER".to_owned()),
        GuiSketchGeometryFormatAction::SetColor(Some([0, 0, 255])),
        GuiSketchGeometryFormatAction::SetLineWeight(Some(3.99)),
    ] {
        world
            .app()
            .owner
            .apply_sketch_geometry_format_from_gui(&action)
            .expect("apply creation format");
    }
    world.pump(Vec::new());
}

#[given("Show Format is enabled")]
fn show_format_is_enabled(world: &mut ApplicationWorld) {
    if !world.state().sketch_geometry_format.show_format {
        toggle_show_format_button(world);
    }
    assert!(world.state().sketch_geometry_format.show_format);
}

#[given(
    "the user imports the workbook with Create points, then imports it again with Create lines"
)]
fn import_points_then_lines(world: &mut ApplicationWorld) {
    let path = workbook_path().to_string_lossy().into_owned();
    import_workbook_with_mode(world, &path, "Create points");
    import_workbook_with_mode(world, &path, "Create lines");
}

#[given("the user assigns Dashed and Red to the existing separate line and enables Show Format")]
fn assign_dashed_red_to_existing_line(world: &mut ApplicationWorld) {
    let line_id = with_state(|s| s.existing_line_id.expect("existing line id"));
    let edit = world.app().owner.active_sketch_edit().expect("active edit");
    world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(
            edit.sketch,
            Some(SketchPickTarget::Entity(line_id)),
            SelectionClickMode::Replace,
            false,
        )
        .expect("select existing line");
    world.pump(Vec::new());
    for action in [
        GuiSketchGeometryFormatAction::SetLineType("dashed".to_owned()),
        GuiSketchGeometryFormatAction::SetColor(Some([255, 0, 0])),
    ] {
        world
            .app()
            .owner
            .apply_sketch_geometry_format_from_gui(&action)
            .expect("assign dashed red");
    }
    world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(edit.sketch, None, SelectionClickMode::Replace, false)
        .expect("clear selection");
    // Reset creation format back to Default so only the existing line carries Dashed/Red.
    for action in [
        GuiSketchGeometryFormatAction::SetLineType(String::new()),
        GuiSketchGeometryFormatAction::SetColor(None),
    ] {
        world
            .app()
            .owner
            .apply_sketch_geometry_format_from_gui(&action)
            .expect("reset creation format");
    }
    world.pump(Vec::new());
    if !world.state().sketch_geometry_format.show_format {
        toggle_show_format_button(world);
    }
    assert!(world.state().sketch_geometry_format.show_format);
}

#[given(
    "the existing line displays its assigned formatting and the sketch shows 249 dimensions needed"
)]
fn existing_line_displays_formatting_249(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_format.show_format);
    let line_id = with_state(|s| s.existing_line_id.expect("existing line id"));
    let geom = world.edited_geometry();
    let fmt = geom
        .entity_format(line_id)
        .expect("entity format")
        .expect("assigned format on existing line");
    assert_eq!(fmt.line_type.0.as_ref().to_lowercase(), "dashed");
    assert_eq!(fmt.override_color.source, OVERRIDE_COLOR_SOURCE);
    assert_eq!(
        [
            fmt.override_color.r,
            fmt.override_color.g,
            fmt.override_color.b
        ],
        [255, 0, 0]
    );
    world.expect_dimensions_needed(249);
}

fn toggle_show_format_button(world: &mut ApplicationWorld) {
    if !world.shows("ShowFormat") {
        let panel = diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Format")
                .center(),
        );
        synthetic_click(world, panel);
    }
    let btn = diagnostics::pointer_pixels(world.run("Show Format").center());
    synthetic_click(world, btn);
}

#[when("the user hide Show Format")]
#[when("the user hides Show Format")]
fn user_hides_show_format(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_format.show_format);
    toggle_show_format_button(world);
    assert!(!world.state().sketch_geometry_format.show_format);
}

#[then("continuous default-format connecting segments are visible")]
fn default_format_connecting_segments_visible(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_geometry_format.show_format);
    expect_connecting_l_lines(world);
}

#[then(
    "the existing line uses its default-format display and the connecting segments remain visible"
)]
fn existing_line_default_display_and_connecting_visible(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_geometry_format.show_format);
    expect_connecting_l_lines(world);
}

#[when("the user undoes once")]
fn user_undoes_once(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[then("assigned formatting returns and status remains 249")]
#[then(
    "the existing line's assigned formatting returns and the sketch still shows 249 dimensions needed"
)]
fn assigned_formatting_returns_status_249(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_geometry_format.show_format,
        "expected Show Format to return after Undo"
    );
    world.expect_dimensions_needed(249);
}

#[then("the added connecting geometry disappears and status returns to 243")]
#[then(
    "the imported connecting geometry disappears and the sketch returns to 243 dimensions needed"
)]
fn connecting_geometry_disappears_status_243(world: &mut ApplicationWorld) {
    let initial_lines = with_state(|s| s.initial_lines);
    assert_eq!(world.edited_geometry().lines().len(), initial_lines);
    world.expect_dimensions_needed(243);
}

#[then("the original imported point markers remain")]
#[then("the imported point markers remain")]
fn imported_point_markers_remain(world: &mut ApplicationWorld) {
    expect_three_imported_l_points(world);
}

#[then("the connecting geometry returns and status displays 249")]
#[then("the connecting geometry returns and the sketch shows 249 dimensions needed")]
fn connecting_geometry_returns_249(world: &mut ApplicationWorld) {
    expect_connecting_l_lines(world);
    world.expect_dimensions_needed(249);
}

// Scenario 11
#[given(
    "the user imports the workbook with Create points, then imports it again with Create lines, and opens Points again with the workbook selected"
)]
fn import_points_lines_reopen_with_workbook(world: &mut ApplicationWorld) {
    let path = workbook_path().to_string_lossy().into_owned();
    import_workbook_with_mode(world, &path, "Create points");
    import_workbook_with_mode(world, &path, "Create lines");
    click_points_in_insert_panel(world);
    select_workbook_from_history(world);
}

#[given("the recorded sketch retains earlier point and line imports at status 249")]
fn sketch_retains_point_and_line_imports_249(world: &mut ApplicationWorld) {
    expect_three_imported_l_points(world);
    expect_connecting_l_lines(world);
    world.expect_dimensions_needed(249);
}

#[when("the user select Create spline, accept Options and open the workbook")]
fn select_create_spline_accept_and_open(world: &mut ApplicationWorld) {
    click_options_radio(world, "Create spline");
    click_options_ok(world);
    click_open_button(world);
}

#[then("a blue curved result appears near the imported L")]
fn blue_curved_result_appears(world: &mut ApplicationWorld) {
    expect_imported_spline(world);
}

#[then("status displays 255 dimensions needed")]
fn status_displays_255(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(255);
}

#[then("that curved result disappears and status returns to 249")]
fn curved_result_disappears_249(world: &mut ApplicationWorld) {
    let initial_splines = with_state(|s| s.initial_splines);
    assert_eq!(world.edited_geometry().splines().len(), initial_splines);
    world.expect_dimensions_needed(249);
}

#[then("the curved result returns and status displays 255")]
fn curved_result_returns_255(world: &mut ApplicationWorld) {
    expect_imported_spline(world);
    world.expect_dimensions_needed(255);
}
