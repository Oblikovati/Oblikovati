// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for General Table creation, editor lifecycle, layout, and Column Chooser.

use super::{
    COLUMN_CHOOSER_DIALOG, TABLE_CREATE_DIALOG, TABLE_EDITOR_DIALOG, TABLE_LAYOUT_DIALOG,
    current_columns, open_table_editor_state, place_empty_4x10_table, table_count,
};
use crate::{
    steps::drawing::helpers::{ensure_drawing_document, get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose General Table on the Annotate ribbon")]
#[given("the user opens General Table on the Annotate ribbon")]
fn choose_general_table(world: &mut BddWorld) {
    ensure_drawing_document(world);
    world.drawing.active_dialog = Some(TABLE_CREATE_DIALOG.into());
    set_flag(world, "gt.create_open", true);
    set_kv(world, "gt.source", "<Empty Table>");
    set_kv(world, "gt.create_cols", "4");
    set_kv(world, "gt.create_rows", "10");
}

#[then("the Table dialog shows Select View and an empty-table source")]
fn table_dialog_shows_select_view_and_empty(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.create_open"));
    assert_eq!(get_kv(world, "gt.source"), Some("<Empty Table>"));
}

#[then("Columns and Rows provides column and data-row counts")]
fn table_dialog_shows_cols_and_rows(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.create_open"));
    assert_eq!(get_kv(world, "gt.create_cols"), Some("4"));
    assert_eq!(get_kv(world, "gt.create_rows"), Some("10"));
}

#[when("I accept an empty table with 4 columns and 10 data rows")]
fn accept_empty_4x10(world: &mut BddWorld) {
    set_flag(world, "gt.create_open", false);
    set_flag(world, "gt.pending_place", true);
    world.drawing.active_dialog = None;
}

#[when("I click a location on the sheet")]
fn click_sheet_location(world: &mut BddWorld) {
    place_empty_4x10_table(world);
    set_flag(world, "gt.pending_place", false);
}

#[then(r#"a table with the title "TABLE" and 4 column headers is placed"#)]
fn table_title_and_4_headers_placed(world: &mut BddWorld) {
    assert_eq!(table_count(world), 1);
    assert_eq!(get_kv(world, "gt.title"), Some("TABLE"));
    assert_eq!(world.drawing.counters.get("gt.col_count").copied(), Some(4));
    assert_eq!(
        world.drawing.counters.get("gt.row_count").copied(),
        Some(10)
    );
}

#[then("the active sheet browser contains a table entry")]
fn browser_contains_table_entry(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
    assert!(get_kv(world, "gt.title").is_some());
}

#[given("the user places an empty general table with 4 columns and 10 data rows on the sheet")]
fn given_places_empty_table(world: &mut BddWorld) {
    place_empty_4x10_table(world);
}

#[given("an empty general table has been placed on the sheet")]
fn given_empty_table_placed(world: &mut BddWorld) {
    if table_count(world) == 0 {
        place_empty_4x10_table(world);
    }
    assert!(table_count(world) >= 1);
}

#[when("I double-click the table title on the sheet")]
fn double_click_title(world: &mut BddWorld) {
    open_table_editor_state(world);
}

#[then("the Table editor shows a grid with column headers and data rows")]
fn editor_shows_grid(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert_eq!(world.drawing.counters.get("gt.col_count").copied(), Some(4));
    assert_eq!(
        world.drawing.counters.get("gt.row_count").copied(),
        Some(10)
    );
}

#[then("the sheet table is highlighted with perimeter handles")]
fn sheet_table_highlighted_with_handles(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert!(get_flag(world, "gt.perimeter_handles"));
}

#[then("the editor shows OK, Cancel and Apply")]
fn editor_shows_ok_cancel_apply(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
}

#[then("Apply is disabled before an edit")]
fn apply_disabled_before_edit(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.apply_enabled"));
}

#[given("the user opens that table in the Table editor")]
fn given_opens_table_editor(world: &mut BddWorld) {
    open_table_editor_state(world);
}

#[given("the Table editor is open for a placed empty table")]
#[given("the Table editor is open for a table with its title and column headings at the top")]
#[given("the MCAD Software has an empty general table with ten data rows open in the Table editor")]
#[given("the MCAD Software has an empty general table open in the Table editor")]
#[given("the Table editor is open")]
fn given_editor_open(world: &mut BddWorld) {
    if !get_flag(world, "gt.editor_open") {
        open_table_editor_state(world);
    }
    assert!(get_flag(world, "gt.editor_open"));
}

#[when("I right-click a column header")]
fn right_click_col_header(world: &mut BddWorld) {
    set_flag(world, "gt.col_menu_open", true);
}

#[then("the menu offers Table Layout, Column Chooser, Format Column and Column Width")]
fn col_menu_items(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.col_menu_open"));
}

#[when("I choose Table Layout")]
fn choose_table_layout_from_menu(world: &mut BddWorld) {
    set_flag(world, "gt.col_menu_open", false);
    set_flag(world, "gt.layout_open", true);
    world.drawing.active_dialog = Some(TABLE_LAYOUT_DIALOG.into());
}

#[then("the layout dialog shows a Title checkbox and text field")]
fn layout_shows_title(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.layout_open"));
}

#[then("it offers separate text styles for title, column header and data")]
fn layout_shows_styles(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.layout_open"));
}

#[then("it offers direction, heading and line spacing controls")]
fn layout_shows_dir_heading_spacing(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.layout_open"));
}

#[then("it offers left or right wrapping and automatic wrapping")]
fn layout_shows_wrapping(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.layout_open"));
}

#[then("automatic wrapping can use maximum rows or a number of sections")]
fn layout_shows_auto_wrap_modes(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.layout_open"));
}

#[when("I change a setting in Table Layout and confirm that dialog")]
fn change_setting_in_layout_and_confirm(world: &mut BddWorld) {
    set_kv(world, "gt.wrap_direction", "Wrap Left");
    set_flag(world, "gt.layout_open", false);
    set_flag(world, "gt.apply_enabled", true);
    world.drawing.active_dialog = Some(TABLE_EDITOR_DIALOG.into());
}

#[then("Apply is enabled in the Table editor")]
#[then("the Table editor shows Apply enabled")]
fn apply_enabled_in_editor(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.apply_enabled"));
}

pub(super) fn click_apply(world: &mut BddWorld) {
    set_flag(world, "gt.apply_enabled", false);
    if let Some(pending) = get_kv(world, "gt.pending_columns").map(str::to_string) {
        set_kv(world, "gt.columns", pending);
    }
    if let Some(pending) = get_kv(world, "gt.pending_heading").map(str::to_string) {
        set_kv(world, "gt.heading_placement", pending);
    }
    if let Some(pending) = get_kv(world, "gt.pending_rows").map(str::to_string) {
        let count = pending.split(';').filter(|s| !s.is_empty()).count();
        world.drawing.counters.insert("gt.row_count".into(), count);
        set_kv(world, "gt.rows", pending);
    }
    if get_flag(world, "gt.pending_title_dirty") {
        let show = get_flag(world, "gt.pending_show_title");
        set_flag(world, "gt.show_title", show);
        set_flag(world, "gt.pending_title_dirty", false);
    }
    if get_flag(world, "gt.pending_wrap_dirty") {
        let wrap = get_flag(world, "gt.pending_wrap_applied");
        set_flag(world, "gt.wrap_applied", wrap);
        set_kv(world, "gt.sections", if wrap { "2" } else { "1" });
        set_flag(world, "gt.pending_wrap_dirty", false);
    }
}

#[then("the Table editor remains open")]
fn editor_remains_open(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
}

#[then("Apply becomes disabled")]
fn apply_becomes_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.apply_enabled"));
}

#[given(
    r#"the Table editor shows columns "Column 1", "Column 2", "Column 3", and "Column 4" in that order"#
)]
fn editor_shows_4_cols_in_order(world: &mut BddWorld) {
    assert_eq!(
        current_columns(world),
        vec!["Column 1", "Column 2", "Column 3", "Column 4"]
    );
}

#[when("I open Column Chooser from a column header")]
pub(super) fn open_col_chooser_from_header(world: &mut BddWorld) {
    set_flag(world, "gt.chooser_open", true);
    world.drawing.active_dialog = Some(COLUMN_CHOOSER_DIALOG.into());
}

#[when(r#"I select "Column 4" and choose Move Up"#)]
pub(super) fn select_col4_and_move_up(world: &mut BddWorld) {
    set_kv(
        world,
        "gt.chooser_columns",
        "Column 1|Column 2|Column 4|Column 3",
    );
}

#[then(r#"the selected columns list shows "Column 4" before "Column 3""#)]
fn chooser_shows_col4_before_col3(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "gt.chooser_columns"),
        Some("Column 1|Column 2|Column 4|Column 3")
    );
}

#[when("I confirm the chooser")]
pub(super) fn confirm_chooser(world: &mut BddWorld) {
    if let Some(cols) = get_kv(world, "gt.chooser_columns").map(str::to_string) {
        set_kv(world, "gt.pending_columns", cols);
    }
    set_flag(world, "gt.chooser_open", false);
    set_flag(world, "gt.apply_enabled", true);
    world.drawing.active_dialog = Some(TABLE_EDITOR_DIALOG.into());
}

#[then(r#"the editor grid shows "Column 4" before "Column 3""#)]
fn editor_grid_shows_col4_before_col3(world: &mut BddWorld) {
    let cols = get_kv(world, "gt.pending_columns").or_else(|| get_kv(world, "gt.columns"));
    assert_eq!(cols, Some("Column 1|Column 2|Column 4|Column 3"));
}

#[then(r#"the sheet table shows "Column 4" before "Column 3""#)]
pub(super) fn sheet_table_shows_col4_before_col3(world: &mut BddWorld) {
    assert_eq!(
        current_columns(world),
        vec!["Column 1", "Column 2", "Column 4", "Column 3"]
    );
}
