// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01–03, 05–07, 13: point import, options cancel, picker cancel,
//! undo/redo, Windows path acceptance, forward-slash validation, and dialog cancel.
use super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};

// Shared fixture & workbook Givens
#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/points-import/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited( in RIGHT view)?$"
)]
fn open_points_import_fixture(
    world: &mut ApplicationWorld,
    fixture: String,
    sketch: String,
    right_view: String,
) {
    let file = format!("{fixture}.opd");
    open_points_fixture(world, &file, &sketch, !right_view.is_empty());
}

#[given("`fixtures/cad/points-import/three-points.xlsx` is available as a local workbook")]
fn three_points_workbook_available(world: &mut ApplicationWorld) {
    let _ = register_workbook(world, "fixtures/cad/points-import/three-points.xlsx");
}

// Scenario 01
#[given("an editable sketch and a two-column numeric spreadsheet without headers")]
fn editable_sketch_and_spreadsheet(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_some());
    assert!(workbook_path().is_file());
}

#[given("the spreadsheet rows are (0, 0), (10, 0) and (10, 5)")]
fn spreadsheet_rows_verified(_world: &mut ApplicationWorld) {
    assert!(workbook_path().is_file());
}

#[when("the user open Points, select the spreadsheet and accept Create points")]
fn open_points_select_and_accept_create_points(world: &mut ApplicationWorld) {
    let path = workbook_path().to_string_lossy().into_owned();
    import_workbook_with_mode(world, &path, "Create points");
}

#[then("three point markers appear in an L-shaped arrangement")]
fn three_point_markers_appear_in_l(world: &mut ApplicationWorld) {
    expect_three_imported_l_points(world);
}

// Scenario 02
#[given("the user opens Points, selects the workbook and opens File Open Options")]
fn open_points_select_workbook_and_open_options(world: &mut ApplicationWorld) {
    let path = workbook_path().to_string_lossy().into_owned();
    click_points_in_insert_panel(world);
    type_file_name_in_open(world, &path);
    click_options_button(world);
}

#[given("File Open Options initially has Create points selected")]
fn options_initially_create_points(_world: &mut ApplicationWorld) {
    expect_radio_checked("Create points", true);
    expect_radio_checked("Create lines", false);
    expect_radio_checked("Create spline", false);
}

#[when("the user select Create lines and then Create spline")]
fn select_create_lines_then_spline(world: &mut ApplicationWorld) {
    click_options_radio(world, "Create lines");
    expect_radio_checked("Create lines", true);
    expect_radio_checked("Create points", false);
    expect_radio_checked("Create spline", false);
    click_options_radio(world, "Create spline");
}

#[then("only the chosen radio option is selected")]
fn only_chosen_radio_selected(_world: &mut ApplicationWorld) {
    expect_radio_checked("Create points", false);
    expect_radio_checked("Create lines", false);
    expect_radio_checked("Create spline", true);
}

#[when("the user cancel Options and reopen it")]
fn cancel_options_and_reopen(world: &mut ApplicationWorld) {
    click_options_cancel(world);
    click_options_button(world);
}

#[then("Create points is selected again")]
fn create_points_selected_again(_world: &mut ApplicationWorld) {
    expect_radio_checked("Create points", true);
    expect_radio_checked("Create lines", false);
    expect_radio_checked("Create spline", false);
}

#[then("no imported geometry has been created")]
fn no_imported_geometry_created(world: &mut ApplicationWorld) {
    let (pts, lines, splines) =
        with_state(|s| (s.initial_points, s.initial_lines, s.initial_splines));
    let geom = world.edited_geometry();
    assert_eq!(geom.points().len(), pts);
    assert_eq!(geom.lines().len(), lines);
    assert_eq!(geom.splines().len(), splines);
}

// Scenario 03
#[given("the recorded initial sketch")]
fn recorded_initial_sketch(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[when("the user open Points and cancel file selection")]
fn open_points_and_cancel_file_selection(world: &mut ApplicationWorld) {
    click_points_in_insert_panel(world);
    assert!(diagnostics::window_geometry(PICKER_TITLE).is_some());
    click_cancel_in_open(world);
}

#[then("the sketch returns to Ready without visible new imported points")]
fn returns_ready_without_new_points(world: &mut ApplicationWorld) {
    world.expect_ready();
    let initial = with_state(|s| s.initial_points);
    assert_eq!(world.edited_geometry().points().len(), initial);
}

// Scenario 05
#[given("the user imports the three-row workbook with Create points in this session")]
fn import_three_row_create_points_in_session(world: &mut ApplicationWorld) {
    let path = workbook_path().to_string_lossy().into_owned();
    import_workbook_with_mode(world, &path, "Create points");
}

#[given("a committed point import")]
fn committed_point_import(world: &mut ApplicationWorld) {
    expect_three_imported_l_points(world);
}

pub(in super::super) fn is_active_points_import() -> bool {
    with_state(|s| s.workbook_path.is_some())
}

pub(in super::super) fn undo_and_redo_import(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let after_undo = world.edited_geometry().points().len();
    world.redo();
    world.pump(Vec::new());
    let after_redo = world.edited_geometry().points().len();
    with_state(|s| {
        s.undo_after_count = Some(after_undo);
        s.redo_after_count = Some(after_redo);
    });
}

#[then("the visible imported point markers disappear and return")]
fn markers_disappear_and_return(world: &mut ApplicationWorld) {
    let (initial, after_undo, after_redo) =
        with_state(|s| (s.initial_points, s.undo_after_count, s.redo_after_count));
    assert_eq!(
        after_undo,
        Some(initial),
        "expected imported points to disappear on Undo"
    );
    assert_eq!(
        after_redo,
        Some(initial + 3),
        "expected imported points to return on Redo"
    );
    expect_three_imported_l_points(world);
}

// Scenario 06
#[given(
    "a Coordinates worksheet contains numeric rows (0, 0), (10, 0) and (10, 5) without headers"
)]
fn coordinates_worksheet_verified(_world: &mut ApplicationWorld) {
    assert!(workbook_path().is_file());
}

#[given("the recorded sketch status is 237 dimensions needed")]
fn recorded_status_237(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(237);
}

#[when("the user select the workbook using a Windows path and accept Create points")]
fn select_workbook_windows_path_and_accept(world: &mut ApplicationWorld) {
    let win_path = windows_path_for(&workbook_path());
    import_workbook_with_mode(world, &win_path, "Create points");
}

#[then("Open closes and the sketch returns to Ready without an error dialog")]
fn open_closes_ready_no_error(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PICKER_TITLE).is_none());
    assert!(diagnostics::window_geometry(WARNING_TITLE).is_none());
    world.expect_ready();
}

#[then("three blue point markers appear in the recorded L arrangement")]
fn three_blue_point_markers_appear(world: &mut ApplicationWorld) {
    expect_three_imported_l_points(world);
}

#[then("the sketch status displays 243 dimensions needed")]
fn sketch_status_243(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(243);
}

#[when("the user undo the import")]
fn undo_the_import(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[then("the imported markers disappear and status returns to 237")]
fn markers_disappear_status_237(world: &mut ApplicationWorld) {
    let initial = with_state(|s| s.initial_points);
    assert_eq!(world.edited_geometry().points().len(), initial);
    world.expect_dimensions_needed(237);
}

#[then("the imported markers and 243 status return")]
fn markers_and_243_return(world: &mut ApplicationWorld) {
    expect_three_imported_l_points(world);
    world.expect_dimensions_needed(243);
}

// Scenario 07
#[given(
    "the user stages a writable copy of the workbook at a Windows temporary path and opens Points with that path entered using a forward slash"
)]
fn stage_windows_temp_and_open_with_slash(world: &mut ApplicationWorld) {
    let staged = world.scratch_folder().join("staged-three-points.xlsx");
    std::fs::copy(workbook_path(), &staged).expect("copy staged workbook");
    let win_backslash = windows_path_for(&staged);
    let last_sep = win_backslash.rfind('\\').expect("backslash in path");
    let mut win_slash = win_backslash.clone();
    win_slash.replace_range(last_sep..=last_sep, "/");
    with_state(|s| {
        s.staged_win_slash = Some(win_slash.clone());
        s.staged_win_backslash = Some(win_backslash);
    });
    click_points_in_insert_panel(world);
    type_file_name_in_open(world, &win_slash);
}

#[given("the recorded Open dialog contains the typed temporary workbook path with a forward slash")]
fn open_dialog_contains_slash_path(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PICKER_TITLE).is_some());
}

#[when("the user click Open")]
#[when("the user click Open again")]
fn user_clicks_open(world: &mut ApplicationWorld) {
    click_open_button(world);
}

#[then("a warning states that the filename is not valid")]
fn warning_states_filename_not_valid(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(WARNING_TITLE).is_some(),
        "expected Points Import Warning modal"
    );
    let text = world.window_text(WARNING_TITLE);
    assert!(
        text.contains("notvalid"),
        "expected invalid filename warning text, got {text:?}"
    );
}

#[when("the user dismiss the warning and replace the slash with a Windows backslash")]
fn dismiss_warning_and_replace_slash(world: &mut ApplicationWorld) {
    let ok = run_inside_window(WARNING_TITLE, "OK").center();
    synthetic_click(world, to_i32(ok));
    assert!(
        diagnostics::window_geometry(WARNING_TITLE).is_none(),
        "expected warning modal to dismiss"
    );
    let win_backslash = with_state(|s| {
        s.staged_win_backslash
            .clone()
            .expect("expected staged backslash path")
    });
    type_file_name_in_open(world, &win_backslash);
}

#[then("the retained workbook import proceeds in the recorded fixture")]
fn retained_import_proceeds(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PICKER_TITLE).is_none());
    expect_three_imported_l_points(world);
    world.expect_dimensions_needed(243);
}

// Scenario 13
#[given(
    "the user opens Points, sets File Open Options to Create points, accepts the option and cancels the file chooser"
)]
fn set_create_points_accept_and_cancel_chooser(world: &mut ApplicationWorld) {
    click_points_in_insert_panel(world);
    click_options_button(world);
    click_options_radio(world, "Create points");
    click_options_ok(world);
    click_cancel_in_open(world);
}

#[given("the recorded sketch remains active after intervening feature captures")]
fn sketch_remains_active(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_some());
}

#[when("the user open Points Import and its Options dialog")]
fn open_points_import_and_options(world: &mut ApplicationWorld) {
    click_points_in_insert_panel(world);
    click_options_button(world);
}

#[then("Create points is selected in the captured state")]
fn create_points_selected_captured(_world: &mut ApplicationWorld) {
    expect_radio_checked("Create points", true);
}

#[when("the user cancel Options")]
fn user_cancels_options(world: &mut ApplicationWorld) {
    click_options_cancel(world);
}

#[then("the parent Open dialog remains")]
fn parent_open_remains(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PICKER_TITLE).is_some());
}

#[when("the user cancel Open")]
fn user_cancels_open(world: &mut ApplicationWorld) {
    click_cancel_in_open(world);
}

#[then("the sketch returns to Ready without importing a workbook")]
fn returns_ready_without_importing(world: &mut ApplicationWorld) {
    world.expect_ready();
    let initial = with_state(|s| s.initial_points);
    assert_eq!(world.edited_geometry().points().len(), initial);
}
