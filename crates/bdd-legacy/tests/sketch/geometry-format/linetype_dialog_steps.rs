// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 08, 09, 15, browse-and-cancel, 16, 17: Select Line Type, Load Line Types,
//! LIN file browser, current Other entry, nested cancel, and inventory continuations.
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use super::geometry_format_helpers::*;
use cucumber::{given, then, when};

// Scenario 08
#[given("the user selects the lower circle and applies Dashed and Red")]
fn select_lower_circle_dashed_red(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    select_circle(world, circle);
    choose_format_line_type(world, "Dashed");
    choose_format_color(world, "Red");
}

#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as the line type definition file"
)]
#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a candidate definition file"
)]
fn scenario_lines_available(world: &mut ApplicationWorld) {
    let path = scenario_root().join("fixtures/cad/geometry-format/scenario-lines.lin");
    assert!(path.is_file(), "expected {path:?}");
    world.saved_path = Some(path);
}

#[when("the user open Format line type Other and click Load")]
fn open_format_other_and_click_load(world: &mut ApplicationWorld) {
    choose_format_line_type(world, "Other");
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_some());
    click_window_button(world, SELECT_LT_WIN, "Load");
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_some());
}

#[then("Load Line Types shows a definition file and available line types")]
fn load_dialog_shows_file_and_types(world: &mut ApplicationWorld) {
    let text = world.window_text(LOAD_LT_WIN);
    assert!(
        text.contains("File:") && text.contains(".lin"),
        "expected file label, got {text:?}"
    );
    assert!(
        text.contains("CENTER") || text.contains("DASHED"),
        "expected line types, got {text:?}"
    );
}

#[then("OK is disabled until a line type is selected")]
fn load_ok_disabled(world: &mut ApplicationWorld) {
    assert!(
        world.run_in_window(LOAD_LT_WIN, "OK").alpha < u8::MAX,
        "expected Load Line Types OK disabled"
    );
}

#[when("the user browses to `fixtures/cad/geometry-format/scenario-lines.lin` and opens it")]
fn browse_to_scenario_lines_and_open(world: &mut ApplicationWorld) {
    browse_and_open_lin(world, "fixtures/cad/geometry-format/scenario-lines.lin");
}

#[when("the user selects BORDER and accepts Load")]
fn select_border_and_accept_load(world: &mut ApplicationWorld) {
    let row = diagnostics::pointer_pixels(world.run_in_window(LOAD_LT_WIN, "BORDER").center());
    synthetic_click(world, row);
    assert_eq!(world.run_in_window(LOAD_LT_WIN, "OK").alpha, u8::MAX);
    click_window_button(world, LOAD_LT_WIN, "OK");
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_none());
}

#[then("Select Line Type contains the highlighted BORDER definition")]
fn select_lt_contains_border(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_some());
    let (pos, size) = diagnostics::window_geometry(SELECT_LT_WIN).unwrap();
    let list_center = diagnostics::pointer_pixels([pos[0] + size[0] * 0.5, pos[1] + size[1] * 0.5]);
    for _ in 0..8 {
        if world.window_text(SELECT_LT_WIN).contains("BORDER") {
            break;
        }
        wheel_at(world, list_center, -4.0);
    }
    assert!(world.window_text(SELECT_LT_WIN).contains("BORDER"));
}

#[when("the user accept that selection and later reselect the circle after Undo and Redo")]
fn accept_selection_undo_redo_reselect(world: &mut ApplicationWorld) {
    click_window_button(world, SELECT_LT_WIN, "OK");
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_none());
    clear_selection(world);
    world.undo();
    world.pump(Vec::new());
    world.redo();
    world.pump(Vec::new());
    let id = lower_circle_id(world);
    select_circle(world, id);
    expand_format_panel(world);
}

#[then("the ribbon displays BORDER with Red color and Default weight")]
fn ribbon_displays_border_red_default(world: &mut ApplicationWorld) {
    expect_format_fields(world, "BORDER", "Red", "Default");
    let circle = lower_circle_id(world);
    expect_entity_line_type(world, circle, "BORDER");
    expect_entity_rgb(world, circle, Some([255, 0, 0]));
    expect_entity_weight(world, circle, None);
}

// Scenario 09
#[given(
    "the user selects the lower circle and loads and applies BORDER from `fixtures/cad/geometry-format/scenario-lines.lin`"
)]
fn select_lower_circle_load_apply_border(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    select_circle(world, circle);
    load_and_apply_border(world);
}

#[given("the just-accepted loaded line type is represented as Other in the ribbon")]
fn loaded_lt_represented_as_other(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_geometry_format.line_type, "BORDER");
}

#[when("the user reopen the line type menu and choose the current Other entry")]
fn reopen_lt_menu_choose_current_other(world: &mut ApplicationWorld) {
    choose_format_line_type(world, "Other");
}

#[then("the menu closes without opening Select Line Type")]
fn menu_closes_no_select_lt(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_none());
}

#[then("a settled observation confirms no line type dialog is visible")]
fn settled_no_lt_dialog_visible(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_none());
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_none());
}

// Scenario 15 & Browse-and-Cancel
#[given("the user selects the upper line, applies Dashed and opens Select Line Type through Other")]
fn select_upper_line_dashed_open_select_lt(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    select_line(world, line);
    choose_format_line_type(world, "Dashed");
    choose_format_line_type(world, "Other");
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_some());
}

#[given(
    "the line type browser starts in a disposable copy of `fixtures/cad/geometry-format/browser-environment`"
)]
fn browser_starts_in_disposable_copy(world: &mut ApplicationWorld) {
    let dir = copy_browser_environment(world);
    world.saved_path = Some(dir.clone());
    world.app().owner.set_sketch_linetype_browser_dir(Some(dir));
}

#[given("a disposable copy of `fixtures/cad/geometry-format/browser-environment` is available")]
fn disposable_browser_env_available(world: &mut ApplicationWorld) {
    let dir = copy_browser_environment(world);
    world.saved_path = Some(dir);
}

#[when("the user click Load and then Browse")]
#[when("the user clicks Load and then Browse")]
fn click_load_then_browse(world: &mut ApplicationWorld) {
    click_window_button(world, SELECT_LT_WIN, "Load");
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_some());
    click_window_button(world, LOAD_LT_WIN, "Browse");
    assert!(diagnostics::window_geometry(BROWSE_LT_WIN).is_some());
}

#[then("the line type definition selector shows the available LIN files")]
fn selector_shows_lin_files(world: &mut ApplicationWorld) {
    let text = world.window_text(BROWSE_LT_WIN);
    assert!(
        text.contains("acadiso.lin") && text.contains("scenario-lines.lin"),
        "got {text:?}"
    );
}

#[then("the filename field initially shows acadiso")]
fn filename_initially_shows_acadiso(world: &mut ApplicationWorld) {
    let text = world.window_text(BROWSE_LT_WIN);
    assert!(
        text.contains("acadiso"),
        "expected acadiso in filename field, got {text:?}"
    );
}

#[then("Load Line Types returns with no available row selected and OK disabled")]
fn load_returns_no_selection_ok_disabled(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BROWSE_LT_WIN).is_none());
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_some());
    load_ok_disabled(world);
}

#[when("the user navigates the definition selector to the disposable folder")]
fn navigate_selector_to_disposable_folder(world: &mut ApplicationWorld) {
    let dir = world.saved_path.clone().expect("disposable folder path");
    navigate_browse_to_dir(world, &dir);
}

#[then("the selector shows `acadiso.lin` and `scenario-lines.lin`")]
fn selector_shows_both_lin_files(world: &mut ApplicationWorld) {
    selector_shows_lin_files(world);
}

#[when("the user clicks Cancel without opening a definition file")]
fn clicks_cancel_without_opening(world: &mut ApplicationWorld) {
    click_window_button(world, BROWSE_LT_WIN, "Cancel");
}

// Scenario 16
#[given(
    "the user selects the upper line, applies Dashed and 0.61 mm, and leaves its color at Default"
)]
fn select_upper_line_dashed_061_default(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    select_line(world, line);
    choose_format_line_type(world, "Dashed");
    choose_format_line_weight(world, "0.61 mm");
    expect_entity_rgb(world, line, None);
}

#[given("the user opens Format line type Other, clicks Load and then Browse")]
fn open_other_load_browse(world: &mut ApplicationWorld) {
    open_format_other_and_click_load(world);
    click_window_button(world, LOAD_LT_WIN, "Browse");
    assert!(diagnostics::window_geometry(BROWSE_LT_WIN).is_some());
}

#[when("the user select the candidate definition file and click Open")]
fn select_candidate_lin_and_open(world: &mut ApplicationWorld) {
    let path = world.saved_path.clone().expect("candidate lin path");
    navigate_browse_to_dir(world, path.parent().expect("parent"));
    let name = path.file_name().and_then(|n| n.to_str()).expect("filename");
    let row = diagnostics::pointer_pixels(world.run_in_window(BROWSE_LT_WIN, name).center());
    synthetic_click(world, row);
    click_window_button(world, BROWSE_LT_WIN, "Open");
    assert!(diagnostics::window_geometry(BROWSE_LT_WIN).is_none());
}

#[then("Load Line Types shows the available definitions with OK disabled")]
fn load_shows_definitions_ok_disabled(world: &mut ApplicationWorld) {
    let text = world.window_text(LOAD_LT_WIN);
    assert!(
        text.contains("BORDER") && text.contains("CENTER"),
        "got {text:?}"
    );
    load_ok_disabled(world);
}

#[when("the user select CENTER")]
fn user_select_center(world: &mut ApplicationWorld) {
    let row = diagnostics::pointer_pixels(world.run_in_window(LOAD_LT_WIN, "CENTER").center());
    synthetic_click(world, row);
}

#[when("the user cancel Load Line Types and cancel Select Line Type")]
#[when("the user cancel both dialogs")]
fn cancel_load_and_select_dialogs(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(LOAD_LT_WIN).is_some() {
        click_window_button(world, LOAD_LT_WIN, "Cancel");
    }
    if diagnostics::window_geometry(SELECT_LT_WIN).is_some() {
        click_window_button(world, SELECT_LT_WIN, "Cancel");
    }
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_none());
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_none());
}

#[when("the user expand Format for the still-selected upper line")]
fn expand_format_still_selected_upper_line(world: &mut ApplicationWorld) {
    assert_eq!(selected_entities(world), vec![upper_line_id(world)]);
    expand_format_panel(world);
}

#[then("its properties remain Dashed, Default color and 0.61 mm")]
fn properties_remain_dashed_default_061(world: &mut ApplicationWorld) {
    expect_format_fields(world, "Dashed", "Default", "0.61 mm");
    let line = upper_line_id(world);
    expect_entity_line_type(world, line, "dashed");
    expect_entity_rgb(world, line, None);
    expect_entity_weight(world, line, Some(0.61));
}

// Scenario 17
#[given(
    "`fixtures/cad/geometry-format/inventory-candidate.lin` is available as the definition file"
)]
fn inventory_candidate_available(world: &mut ApplicationWorld) {
    let path = scenario_root().join("fixtures/cad/geometry-format/inventory-candidate.lin");
    assert!(path.is_file(), "expected {path:?}");
    world.saved_path = Some(path);
}

#[given("the user selects the upper line and opens Format line type Other")]
fn select_upper_line_open_other(world: &mut ApplicationWorld) {
    let id = upper_line_id(world);
    select_line(world, id);
    choose_format_line_type(world, "Other");
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_some());
}

#[given("Select Line Type is open with By Layer at the top")]
fn select_lt_open_by_layer_top(world: &mut ApplicationWorld) {
    let text = world.window_text(SELECT_LT_WIN);
    assert!(
        has_text(&text, "By Layer"),
        "expected By Layer at top, got {text:?}"
    );
}

#[when("the user page its scrollbar through the middle to the bottom")]
fn page_select_lt_to_bottom(world: &mut ApplicationWorld) {
    let (pos, size) = diagnostics::window_geometry(SELECT_LT_WIN).unwrap();
    let center = diagnostics::pointer_pixels([pos[0] + size[0] * 0.5, pos[1] + size[1] * 0.45]);
    let mut seen = world.window_text(SELECT_LT_WIN);
    for _ in 0..16 {
        wheel_at(world, center, -4.0);
        seen.push('\n');
        seen.push_str(&world.window_text(SELECT_LT_WIN));
    }
    set_observed_text(seen);
}

#[then("its last row is Double Dash Triple Dot")]
fn select_lt_last_row_double_dash_triple_dot(world: &mut ApplicationWorld) {
    let text = world.window_text(SELECT_LT_WIN);
    assert!(has_text(&text, "Double Dash Triple Dot"), "got {text:?}");
}

#[then("the current fixture list has no BORDER row")]
fn select_lt_has_no_border(_world: &mut ApplicationWorld) {
    let seen = get_observed_text();
    assert!(
        !seen.contains("BORDER"),
        "expected no BORDER in initial Select Line Type"
    );
}

#[when("the user clicks Load, browses to the candidate definition file and opens it")]
fn clicks_load_browses_candidate_opens(world: &mut ApplicationWorld) {
    click_window_button(world, SELECT_LT_WIN, "Load");
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_some());
    browse_and_open_lin(
        world,
        "fixtures/cad/geometry-format/inventory-candidate.lin",
    );
}

#[when("the user pages the available list to its end")]
fn pages_available_list_to_end(world: &mut ApplicationWorld) {
    let (pos, size) = diagnostics::window_geometry(LOAD_LT_WIN).unwrap();
    let center = diagnostics::pointer_pixels([pos[0] + size[0] * 0.5, pos[1] + size[1] * 0.5]);
    for _ in 0..32 {
        wheel_at(world, center, -5.0);
        if world.window_text(LOAD_LT_WIN).contains("ACAD_ISO15W100") {
            break;
        }
    }
}

#[then("the definition inventory extends through ACAD_ISO15W100")]
fn inventory_extends_through_acad_iso(world: &mut ApplicationWorld) {
    let text = world.window_text(LOAD_LT_WIN);
    assert!(
        text.contains("ACAD_ISO15W100"),
        "expected ACAD_ISO15W100, got {text:?}"
    );
}

#[then("OK remains disabled because no definition is selected")]
fn ok_remains_disabled_no_selection(world: &mut ApplicationWorld) {
    load_ok_disabled(world);
}

#[then("the sketch returns without a new line type assignment")]
fn sketch_returns_no_new_lt_assignment(world: &mut ApplicationWorld) {
    let id = upper_line_id(world);
    expect_entity_line_type(world, id, "");
}
