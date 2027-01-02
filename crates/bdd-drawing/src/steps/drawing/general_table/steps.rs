// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for General Table creation, editor lifecycle, layout, and Column Chooser.

use super::{
    COLUMN_CHOOSER_DIALOG, TABLE_ANCHOR_MM, TABLE_CREATE_DIALOG, TABLE_EDITOR_DIALOG,
    TABLE_LAYOUT_DIALOG, accept_table_create_dialog, assert_widget_enabled, click_dialog_button,
    click_sheet_mm_for_table, open_table_editor_live, place_empty_4x10_table,
    right_click_editor_col_header, start_general_table_ribbon,
    table_checks::{from_left_to_right, from_top_to_bottom, heads_in_order},
    table_count,
};
use crate::{
    steps::{
        drawing::helpers::{
            capture_drawing_frame, click_menu_item_live, click_widget_live, refresh_drawing_state,
            wait_for_widget,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose General Table on the Annotate ribbon")]
#[given("the user opens General Table on the Annotate ribbon")]
fn choose_general_table(world: &mut BddWorld) {
    start_general_table_ribbon(world);
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
}

#[then("the Table dialog shows Select View and an empty-table source")]
fn table_dialog_shows_select_view_and_empty(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
    let _ = wait_for_widget(world, "Select View");
    let _ = wait_for_widget(world, "Source");
}

#[then("Columns and Rows provides column and data-row counts")]
fn table_dialog_shows_cols_and_rows(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Columns");
    let _ = wait_for_widget(world, "Rows");
}

#[when("I accept an empty table with 4 columns and 10 data rows")]
fn accept_empty_4x10(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
    let _ = wait_for_widget(world, "Columns");
    let _ = wait_for_widget(world, "Rows");
    accept_table_create_dialog(world);
}

#[when("I click a location on the sheet")]
fn click_sheet_location(world: &mut BddWorld) {
    click_sheet_mm_for_table(world, TABLE_ANCHOR_MM);
}

#[then(r#"a table with the title "TABLE" and 4 column headers is placed"#)]
fn table_title_and_4_headers_placed(world: &mut BddWorld) {
    assert_eq!(table_count(world), 1);
    let headings = ["Column 1", "Column 2", "Column 3", "Column 4"];
    from_left_to_right(world, &headings);
    from_top_to_bottom(world, &["TABLE", "Column 1"]);
    capture_drawing_frame(world, "general_table_4x10_placed");
}

#[then("the active sheet browser contains a table entry")]
fn browser_contains_table_entry(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
    let _ = wait_for_widget(world, "TABLE");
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
    open_table_editor_live(world);
}

#[then("the Table editor shows a grid with column headers and data rows")]
fn editor_shows_grid(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
    heads_in_order(world, &["Column 1", "Column 2", "Column 3", "Column 4"]);
    expect::text_shown(world, &["Row 1", "Row 10"]);
    capture_drawing_frame(world, "general_table_editor_grid");
}

#[then("the sheet table is highlighted with perimeter handles")]
fn sheet_table_highlighted_with_handles(world: &mut BddWorld) {
    expect::label_shown(world, "Selected Table");
    expect::label_shown(world, "Table Handle");
    capture_drawing_frame(world, "general_table_perimeter_handles");
}

#[then("the editor shows OK, Cancel and Apply")]
fn editor_shows_ok_cancel_apply(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "OK");
    let _ = wait_for_widget(world, "Cancel");
    let _ = wait_for_widget(world, "Apply");
}

#[then("Apply is disabled before an edit")]
fn apply_disabled_before_edit(world: &mut BddWorld) {
    assert_widget_enabled(world, "Apply", false);
}

#[given("the user opens that table in the Table editor")]
fn given_opens_table_editor(world: &mut BddWorld) {
    open_table_editor_live(world);
}

#[given("the Table editor is open for a placed empty table")]
#[given("the Table editor is open for a table with its title and column headings at the top")]
#[given("the MCAD Software has an empty general table with ten data rows open in the Table editor")]
#[given("the MCAD Software has an empty general table open in the Table editor")]
#[given("the Table editor is open")]
fn given_editor_open(world: &mut BddWorld) {
    if world.find_widget(TABLE_EDITOR_DIALOG).is_err() {
        open_table_editor_live(world);
    }
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

#[when("I right-click a column header")]
fn right_click_col_header(world: &mut BddWorld) {
    right_click_editor_col_header(world, 0);
}

#[then("the menu offers Table Layout, Column Chooser, Format Column and Column Width")]
fn col_menu_items(world: &mut BddWorld) {
    for label in [
        "Table Layout",
        "Column Chooser",
        "Format Column",
        "Column Width",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I choose Table Layout")]
fn choose_table_layout_from_menu(world: &mut BddWorld) {
    click_menu_item_live(world, "Table Layout");
    let _ = wait_for_widget(world, TABLE_LAYOUT_DIALOG);
}

#[then("the layout dialog shows a Title checkbox and text field")]
fn layout_shows_title(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_LAYOUT_DIALOG);
    let _ = wait_for_widget(world, "Title");
}

#[then("it offers separate text styles for title, column header and data")]
fn layout_shows_styles(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Title Style");
    let _ = wait_for_widget(world, "Column Header Style");
    let _ = wait_for_widget(world, "Data Style");
}

#[then("it offers direction, heading and line spacing controls")]
fn layout_shows_dir_heading_spacing(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Direction");
    let _ = wait_for_widget(world, "Heading");
    let _ = wait_for_widget(world, "Line Spacing");
}

#[then("it offers left or right wrapping and automatic wrapping")]
fn layout_shows_wrapping(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Wrap Left");
    let _ = wait_for_widget(world, "Wrap Right");
    let _ = wait_for_widget(world, "Enable Automatic Wrap");
}

#[then("automatic wrapping can use maximum rows or a number of sections")]
fn layout_shows_auto_wrap_modes(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Maximum Rows");
    let _ = wait_for_widget(world, "Number of Sections");
}

#[when("I change a setting in Table Layout and confirm that dialog")]
fn change_setting_in_layout_and_confirm(world: &mut BddWorld) {
    if world.find_widget("Wrap Left").is_err() {
        let _ = click_widget_live(world, "Table Layout");
        let _ = wait_for_widget(world, "Wrap Left");
    }
    let _ = click_widget_live(world, "Wrap Left");
    click_dialog_button(world, "OK");
}

#[then("Apply is enabled")]
#[then("Apply is enabled in the Table editor")]
#[then("the Table editor shows Apply enabled")]
fn apply_enabled_in_editor(world: &mut BddWorld) {
    assert_widget_enabled(world, "Apply", true);
}

pub(super) fn click_apply(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Apply");
    refresh_drawing_state(world);
}

#[then("the editor remains open")]
#[then("the Table editor remains open")]
fn editor_remains_open(world: &mut BddWorld) {
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        crate::steps::shell::live_controls::eventually("editor remains open", || {
            let nodes = crate::steps::shell::live_controls::nodes(world);
            let open = nodes.iter().any(|node| {
                node.role == "dialog"
                    && (node.name.starts_with("Material Editor")
                        || node.name.starts_with("Appearance Editor"))
            });
            if open {
                Ok(())
            } else {
                Err("expected Material Editor or Appearance Editor to remain open".to_owned())
            }
        });
        return;
    }
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

#[then("Apply becomes disabled")]
fn apply_becomes_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Apply", false);
}

#[given(
    r#"the Table editor shows columns "Column 1", "Column 2", "Column 3", and "Column 4" in that order"#
)]
fn editor_shows_4_cols_in_order(world: &mut BddWorld) {
    heads_in_order(world, &["Column 1", "Column 2", "Column 3", "Column 4"]);
}

#[when("I open Column Chooser from a column header")]
pub(super) fn open_col_chooser_from_header(world: &mut BddWorld) {
    right_click_editor_col_header(world, 0);
    click_menu_item_live(world, "Column Chooser");
    let _ = wait_for_widget(world, COLUMN_CHOOSER_DIALOG);
}

#[when(r#"I select "Column 4" and choose Move Up"#)]
pub(super) fn select_col4_and_move_up(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Column 4");
    let _ = click_widget_live(world, "Move Up");
}

#[then(r#"the selected columns list shows "Column 4" before "Column 3""#)]
fn chooser_shows_col4_before_col3(world: &mut BddWorld) {
    let c4 = wait_for_widget(world, "Column 4");
    let c3 = wait_for_widget(world, "Column 3");
    let y4 = c4.center().expect("Column 4 bounds")[1];
    let y3 = c3.center().expect("Column 3 bounds")[1];
    assert!(
        y4 < y3,
        "expected Column 4 above Column 3, got y={y4} vs {y3}"
    );
}

#[when("I confirm the chooser")]
pub(super) fn confirm_chooser(world: &mut BddWorld) {
    click_dialog_button(world, "OK");
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

#[then(r#"the editor grid shows "Column 4" before "Column 3""#)]
fn editor_grid_shows_col4_before_col3(world: &mut BddWorld) {
    heads_in_order(world, &["Column 1", "Column 2", "Column 4", "Column 3"]);
    capture_drawing_frame(world, "general_table_editor_col4_before_col3");
}

#[then(r#"the sheet table shows "Column 4" before "Column 3""#)]
pub(super) fn sheet_table_shows_col4_before_col3(world: &mut BddWorld) {
    from_left_to_right(world, &["Column 1", "Column 2", "Column 4", "Column 3"]);
    capture_drawing_frame(world, "general_table_col4_before_col3");
}
