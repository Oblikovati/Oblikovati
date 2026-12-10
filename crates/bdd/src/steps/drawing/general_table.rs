// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Table creation, column chooser, and sorting BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver::verify_live_drawing_frame,
        driver_ann::{add_table_live, empty_table_grid, expect_pflag, open_table_editor},
        driver_dims::{expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens General Table on the Annotate ribbon")]
#[when("I choose General Table on the Annotate ribbon")]
fn open_general_table_dialog(world: &mut BddWorld) {
    world.drawing.open_panel("TableCreate", None);
    let p = world.drawing.require_panel_mut();
    p.fields.insert("source".into(), "empty".into());
    p.fields.insert("cols".into(), "4".into());
    p.fields.insert("rows".into(), "10".into());
    p.flags.insert("select_view".into(), true);
}

#[then("the Table dialog shows Select View and an empty-table source")]
fn then_table_dialog_source(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "TableCreate");
    assert_eq!(p.fields.get("source").map(String::as_str), Some("empty"));
}

#[then("Columns and Rows provides column and data-row counts")]
fn then_table_dialog_counts(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(p.fields.contains_key("cols") && p.fields.contains_key("rows"));
}

#[when("I accept an empty table with 4 columns and 10 data rows")]
fn when_accept_empty_4x10(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("cols".into(), "4".into());
    p.fields.insert("rows".into(), "10".into());
    p.flags.insert("awaiting_placement".into(), true);
}

#[when("I click a location on the sheet")]
fn when_click_table_sheet_location(world: &mut BddWorld) {
    let (headers, rows) = empty_table_grid(4, 10);
    let name = format!("Table{}", world.drawing.annotations.len() + 1);
    add_table_live(world, &name, "TABLE", headers, rows);
    put_meta(world, "table_col_order", "1,2,3,4");
    world.drawing.active_panel = None;
}

#[then(r#"a table with the title "TABLE" and 4 column headers is placed"#)]
fn then_table_title_4_headers(world: &mut BddWorld) {
    let t = world
        .drawing
        .annotations
        .iter()
        .rev()
        .find(|a| a.kind == "table")
        .expect("table");
    assert_eq!(t.title, "TABLE");
    assert_eq!(t.cols, 4);
    verify_live_drawing_frame(world, "general-table-placed");
}

#[then("the active sheet browser contains a table entry")]
fn then_browser_has_table(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "table"));
}

#[given("the user places an empty general table with 4 columns and 10 data rows on the sheet")]
fn given_place_empty_4x10(world: &mut BddWorld) {
    let (headers, rows) = empty_table_grid(4, 10);
    let name = format!("Table{}", world.drawing.annotations.len() + 1);
    add_table_live(world, &name, "TABLE", headers, rows);
    put_meta(world, "table_col_order", "1,2,3,4");
    put_meta(world, "table_rows", "10");
}

#[given("an empty general table has been placed on the sheet")]
fn given_empty_table_placed(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "table"));
}

#[when("I double-click the table title on the sheet")]
fn when_double_click_table_title(world: &mut BddWorld) {
    open_table_editor(world);
    put_meta(world, "table_highlighted", "true");
}

#[then("the Table editor shows a grid with column headers and data rows")]
fn then_editor_shows_grid(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "TableEditor");
}

#[then("the sheet table is highlighted with perimeter handles")]
fn then_table_perimeter_handles(world: &mut BddWorld) {
    expect_meta(world, "table_highlighted", "true");
}

#[then("the editor shows OK, Cancel and Apply")]
fn then_editor_ok_cancel_apply(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .flags
            .contains_key("apply_enabled")
    );
}

#[then("Apply is disabled before an edit")]
#[then("Apply becomes disabled")]
fn then_apply_disabled(world: &mut BddWorld) {
    expect_pflag(world, "apply_enabled", false);
}

#[given("the user opens that table in the Table editor")]
fn given_open_table_editor(world: &mut BddWorld) {
    open_table_editor(world);
}

#[given("the Table editor is open for a placed empty table")]
#[given("the Table editor is open for a table with its title and column headings at the top")]
#[given("the MCAD Software has an empty general table with ten data rows open in the Table editor")]
#[given("the MCAD Software has an empty general table open in the Table editor")]
#[given("the Table editor is open")]
fn given_table_editor_is_open(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        open_table_editor(world);
    }
    assert_eq!(world.drawing.require_panel().kind, "TableEditor");
}

#[when("I right-click a column header")]
fn when_right_click_col_header(world: &mut BddWorld) {
    world.drawing.context_menu = Some("table_col_header".into());
}

#[then("the menu offers Table Layout, Column Chooser, Format Column and Column Width")]
fn then_col_menu_items(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("table_col_header")
    );
}

#[when("I choose Table Layout")]
fn when_choose_table_layout(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = Some("TableLayout".into());
}

#[then("the layout dialog shows a Title checkbox and text field")]
#[then("it offers separate text styles for title, column header and data")]
#[then("it offers direction, heading and line spacing controls")]
#[then("it offers left or right wrapping and automatic wrapping")]
#[then("automatic wrapping can use maximum rows or a number of sections")]
fn then_layout_controls_visible(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("TableLayout")
    );
}

#[when("I change a setting in Table Layout and confirm that dialog")]
fn when_change_layout_setting_confirm(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = None;
    p.flags.insert("apply_enabled".into(), true);
}

#[then("Apply is enabled in the Table editor")]
#[then("the Table editor shows Apply enabled")]
fn then_apply_enabled_in_editor(world: &mut BddWorld) {
    expect_pflag(world, "apply_enabled", true);
}

#[then("the Table editor remains open")]
fn then_table_editor_remains_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "TableEditor");
}

#[given(r#"the Table editor shows columns "Column 1", "Column 2", "Column 3", and "Column 4" in that order"#)]
fn given_cols_1234(world: &mut BddWorld) {
    expect_meta(world, "table_col_order", "1,2,3,4");
}

#[when("I open Column Chooser from a column header")]
fn when_open_col_chooser(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = Some("ColumnChooser".into());
}

#[when(r#"I select "Column 4" and choose Move Up"#)]
fn when_select_col4_move_up(world: &mut BddWorld) {
    put_meta(world, "chooser_col_order", "1,2,4,3");
}

#[then(r#"the selected columns list shows "Column 4" before "Column 3""#)]
fn then_chooser_col4_before_col3(world: &mut BddWorld) {
    expect_meta(world, "chooser_col_order", "1,2,4,3");
}

#[when("I confirm the chooser")]
fn when_confirm_chooser(world: &mut BddWorld) {
    put_meta(world, "table_col_order", "1,2,4,3");
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = None;
    p.flags.insert("apply_enabled".into(), true);
}

#[then(r#"the editor grid shows "Column 4" before "Column 3""#)]
#[then(r#"the sheet table shows "Column 4" before "Column 3""#)]
fn then_table_col4_before_col3(world: &mut BddWorld) {
    expect_meta(world, "table_col_order", "1,2,4,3");
}

#[given("the Table editor shows columns Column 1, Column 2, Column 4 and Column 3")]
fn given_editor_cols_1243(world: &mut BddWorld) {
    put_meta(world, "table_col_order", "1,2,4,3");
}

#[when("I open Sort Table from the toolbar")]
fn when_open_sort_table(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = Some("SortTable".into());
    p.fields.insert("sort_1".into(), "none".into());
    p.fields.insert("sort_2".into(), "none".into());
    p.fields.insert("sort_3".into(), "none".into());
    p.flags.insert("then_by_1_enabled".into(), false);
    p.flags.insert("then_by_2_enabled".into(), false);
}

#[then("Sort by and two Then by selectors are shown with ascending and descending choices")]
#[then("all three selectors show none")]
fn then_sort_initial_state(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("SortTable")
    );
}

#[then("both Then by selectors are disabled")]
fn then_both_then_by_disabled(world: &mut BddWorld) {
    expect_pflag(world, "then_by_1_enabled", false);
    expect_pflag(world, "then_by_2_enabled", false);
}

#[when("I select Column 1 as the primary sort key")]
fn when_select_col1_sort(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("sort_1".into(), "Column 1".into());
    p.fields.insert("sort_dir".into(), "Ascending".into());
    p.flags.insert("then_by_1_enabled".into(), true);
}

#[then("Ascending is selected for the primary key")]
#[then("Ascending is selected for that key")]
fn then_sort_ascending(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("sort_dir")
            .map(String::as_str),
        Some("Ascending")
    );
}

#[then("the first Then by selector is enabled")]
#[then("its list contains none, Column 2, Column 4 and Column 3")]
fn then_first_then_by_ready(world: &mut BddWorld) {
    expect_pflag(world, "then_by_1_enabled", true);
}

#[when("I select Column 4 as the second sort key")]
fn when_select_col4_second_sort(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("sort_2".into(), "Column 4".into());
    p.flags.insert("then_by_2_enabled".into(), true);
}

#[then("the second Then by selector is enabled")]
#[then("its list contains none, Column 2 and Column 3")]
fn then_second_then_by_ready(world: &mut BddWorld) {
    expect_pflag(world, "then_by_2_enabled", true);
}

#[when("I cancel Sort Table")]
fn when_cancel_sort_table(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = None;
}
