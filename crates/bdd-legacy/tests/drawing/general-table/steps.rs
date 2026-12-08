// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for `features/drawing/general-table/general-table.feature` (scenarios 1–11).
use super::drawing_base_view::helpers::*;
use super::drawing_ordinate_dimension::helpers as ord;
use super::*;
use cucumber::{given, then, when};

#[path = "csv_and_browser_steps.rs"]
mod csv_and_browser_steps;
#[path = "csv_update_and_rotate_steps.rs"]
mod csv_update_and_rotate_steps;
#[path = "format_export_sort_steps.rs"]
mod format_export_sort_steps;
#[path = "helpers.rs"]
pub(super) mod helpers;
#[path = "layout_and_row_steps.rs"]
mod layout_and_row_steps;
#[path = "sort_steps.rs"]
mod sort_steps;

use helpers::*;

#[when("I choose General Table on the Annotate ribbon")]
#[given("the user opens General Table on the Annotate ribbon")]
fn choose_general_table(world: &mut ApplicationWorld) {
    open_general_table_dialog(world);
}

#[then("the Table dialog shows Select View and an empty-table source")]
fn table_dialog_shows_select_view_and_empty(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_CREATE_WIN));
    assert!(
        text.contains(&compact("Select View")),
        "missing Select View: {text}"
    );
    assert!(
        text.contains(&compact("<Empty Table>")),
        "missing Empty Table: {text}"
    );
}

#[then("Columns and Rows provides column and data-row counts")]
fn table_dialog_shows_cols_and_rows(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_CREATE_WIN));
    assert!(
        text.contains(&compact("Columns")),
        "missing Columns: {text}"
    );
    assert!(text.contains(&compact("Rows")), "missing Rows: {text}");
}

#[when("I accept an empty table with 4 columns and 10 data rows")]
fn accept_empty_4x10(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_CREATE_WIN, "OK");
    pump2(world);
}

#[when("I click a location on the sheet")]
fn click_sheet_location(world: &mut ApplicationWorld) {
    ord::click_sheet_mm(world, [80.0, 220.0]);
    pump2(world);
}

#[then(r#"a table with the title "TABLE" and 4 column headers is placed"#)]
fn table_title_and_4_headers_placed(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert_eq!(tables.len(), 1, "expected 1 placed table");
    assert_eq!(tables[0].title, "TABLE");
    assert_eq!(tables[0].columns.len(), 4);
    assert_eq!(tables[0].rows.len(), 10);
}

#[then("the active sheet browser contains a table entry")]
fn browser_contains_table_entry(world: &mut ApplicationWorld) {
    let browser = compact(&world.window_text("Model"));
    assert!(
        browser.contains(&compact("TABLE")),
        "expected TABLE entry in browser: {browser}"
    );
}

#[given("the user places an empty general table with 4 columns and 10 data rows on the sheet")]
fn given_places_empty_table(world: &mut ApplicationWorld) {
    place_empty_table(world, [80.0, 220.0]);
}

#[given("an empty general table has been placed on the sheet")]
fn given_empty_table_placed(world: &mut ApplicationWorld) {
    assert!(!active_tables(world).is_empty());
}

#[when("I double-click the table title on the sheet")]
fn double_click_title(world: &mut ApplicationWorld) {
    double_click_table_title(world, 0);
}

#[then("the Table editor shows a grid with column headers and data rows")]
fn editor_shows_grid(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_EDITOR_WIN));
    assert!(
        text.contains(&compact("Column 1")),
        "missing Column 1: {text}"
    );
    assert!(
        text.contains(&compact("Column 4")),
        "missing Column 4: {text}"
    );
    assert!(text.contains(&compact("10")), "missing row 10: {text}");
}

#[then("the sheet table is highlighted with perimeter handles")]
fn sheet_table_highlighted_with_handles(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert_eq!(tables[0].layout().perimeter_handles_mm.len(), 8);
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
}

#[then("the editor shows OK, Cancel and Apply")]
fn editor_shows_ok_cancel_apply(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_EDITOR_WIN));
    for btn in ["OK", "Cancel", "Apply"] {
        assert!(text.contains(&compact(btn)), "missing {btn}: {text}");
    }
}

#[then("Apply is disabled before an edit")]
fn apply_disabled_before_edit(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Apply"), "expected Apply disabled");
}

#[given("the user opens that table in the Table editor")]
fn given_opens_table_editor(world: &mut ApplicationWorld) {
    open_table_editor(world);
}

#[given("the Table editor is open for a placed empty table")]
#[given("the Table editor is open for a table with its title and column headings at the top")]
#[given("the MCAD Software has an empty general table with ten data rows open in the Table editor")]
#[given("the MCAD Software has an empty general table open in the Table editor")]
#[given("the Table editor is open")]
fn given_editor_open(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
}

#[when("I right-click a column header")]
fn right_click_col_header(world: &mut ApplicationWorld) {
    right_click_in_win(world, TABLE_EDITOR_WIN, "Column 1");
}

#[then("the menu offers Table Layout, Column Chooser, Format Column and Column Width")]
fn col_menu_items(world: &mut ApplicationWorld) {
    for item in [
        "Table Layout",
        "Column Chooser",
        "Format Column",
        "Column Width",
    ] {
        world.expect_text(item);
    }
}

#[when("I choose Table Layout")]
fn choose_table_layout_from_menu(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Table Layout");
    pump2(world);
}

#[then("the layout dialog shows a Title checkbox and text field")]
fn layout_shows_title(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_LAYOUT_WIN));
    assert!(text.contains(&compact("Title")), "missing Title: {text}");
}

#[then("it offers separate text styles for title, column header and data")]
fn layout_shows_styles(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_LAYOUT_WIN));
    for label in ["Title Style", "Column Header Style", "Data Style"] {
        assert!(text.contains(&compact(label)), "missing {label}: {text}");
    }
}

#[then("it offers direction, heading and line spacing controls")]
fn layout_shows_dir_heading_spacing(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_LAYOUT_WIN));
    for label in ["Direction", "Heading", "Line Spacing"] {
        assert!(text.contains(&compact(label)), "missing {label}: {text}");
    }
}

#[then("it offers left or right wrapping and automatic wrapping")]
fn layout_shows_wrapping(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_LAYOUT_WIN));
    for label in ["Wrap Left", "Wrap Right", "Enable Automatic Wrap"] {
        assert!(text.contains(&compact(label)), "missing {label}: {text}");
    }
}

#[then("automatic wrapping can use maximum rows or a number of sections")]
fn layout_shows_auto_wrap_modes(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_LAYOUT_WIN));
    for label in ["Maximum Rows", "Number of Sections"] {
        assert!(text.contains(&compact(label)), "missing {label}: {text}");
    }
}

#[when("I change a setting in Table Layout and confirm that dialog")]
fn change_setting_in_layout_and_confirm(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_EDITOR_WIN, "Table Layout");
    pump2(world);
    click_in_win(world, TABLE_LAYOUT_WIN, "Wrap Left");
    pump2(world);
    click_in_win(world, TABLE_LAYOUT_WIN, "OK");
    pump2(world);
}

#[then("Apply is enabled in the Table editor")]
#[then("the Table editor shows Apply enabled")]
fn apply_enabled_in_editor(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Apply"), "expected Apply enabled");
}

pub(super) fn click_apply(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_EDITOR_WIN, "Apply");
    pump2(world);
}

#[then("the Table editor remains open")]
fn editor_remains_open(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
}

#[then("Apply becomes disabled")]
fn apply_becomes_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Apply"), "expected Apply disabled");
}

#[given(
    r#"the Table editor shows columns "Column 1", "Column 2", "Column 3", and "Column 4" in that order"#
)]
fn editor_shows_4_cols_in_order(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    let headings: Vec<&str> = tables[0]
        .columns
        .iter()
        .map(|c| c.heading.as_str())
        .collect();
    assert_eq!(
        headings,
        vec!["Column 1", "Column 2", "Column 3", "Column 4"]
    );
}

#[when("I open Column Chooser from a column header")]
pub(super) fn open_col_chooser_from_header(world: &mut ApplicationWorld) {
    right_click_in_win(world, TABLE_EDITOR_WIN, "Column 1");
    click_text_wayland(world, "Column Chooser");
    pump2(world);
    assert!(window_geometry(COLUMN_CHOOSER_WIN).is_some());
}

#[when(r#"I select "Column 4" and choose Move Up"#)]
pub(super) fn select_col4_and_move_up(world: &mut ApplicationWorld) {
    click_in_win(world, COLUMN_CHOOSER_WIN, "Column 4");
    pump2(world);
    click_in_win(world, COLUMN_CHOOSER_WIN, "Move Up");
    pump2(world);
}

#[then(r#"the selected columns list shows "Column 4" before "Column 3""#)]
fn chooser_shows_col4_before_col3(_: &mut ApplicationWorld) {
    let r4 = run_in_win(COLUMN_CHOOSER_WIN, "Column 4");
    let r3 = run_in_win(COLUMN_CHOOSER_WIN, "Column 3");
    assert!(
        r4.minimum[1] < r3.minimum[1],
        "expected Column 4 above Column 3"
    );
}

#[when("I confirm the chooser")]
pub(super) fn confirm_chooser(world: &mut ApplicationWorld) {
    click_in_win(world, COLUMN_CHOOSER_WIN, "OK");
    pump2(world);
}

#[then(r#"the editor grid shows "Column 4" before "Column 3""#)]
fn editor_grid_shows_col4_before_col3(_: &mut ApplicationWorld) {
    let r4 = run_in_win(TABLE_EDITOR_WIN, "Column 4");
    let r3 = run_in_win(TABLE_EDITOR_WIN, "Column 3");
    assert!(
        r4.minimum[0] < r3.minimum[0],
        "expected Column 4 left of Column 3"
    );
}

#[then(r#"the sheet table shows "Column 4" before "Column 3""#)]
pub(super) fn sheet_table_shows_col4_before_col3(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    let headings: Vec<&str> = tables[0]
        .columns
        .iter()
        .map(|c| c.heading.as_str())
        .collect();
    assert_eq!(
        headings,
        vec!["Column 1", "Column 2", "Column 4", "Column 3"]
    );
}
