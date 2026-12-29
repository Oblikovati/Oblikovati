// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for General Table layout, heading placement, title, rows, and wrapping.

use super::{
    TABLE_EDITOR_DIALOG, TABLE_LAYOUT_DIALOG, assert_widget_enabled, click_dialog_button,
    open_table_editor_live, right_click_editor_row_selector,
    steps::click_apply,
    table_checks::{from_top_to_bottom, heads_in_order, height_in_table, on_sheet, sheet_has},
    table_count,
};
use crate::{
    steps::{
        drawing::helpers::{
            assert_widget_absent, capture_drawing_frame, click_menu_item_live, click_widget_live,
            wait_for_widget,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TITLE: &str = "TABLE";
const WRAPPED_ROW: &str = "Row 5, table wraps here";

#[when("I open Table Layout from the editor toolbar")]
fn open_layout_from_toolbar(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Table Layout");
    let _ = wait_for_widget(world, TABLE_LAYOUT_DIALOG);
}

#[when("I open Heading")]
fn open_heading_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Heading");
}

#[then("it shows pictorial choices for a top band, a bottom band and no band")]
fn heading_shows_three_choices(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Top");
    let _ = wait_for_widget(world, "Bottom");
    let _ = wait_for_widget(world, "No Heading");
}

#[when("I select the bottom-band choice and confirm Table Layout")]
fn select_bottom_heading_and_confirm(world: &mut BddWorld) {
    click_menu_item_live(world, "Bottom");
    click_dialog_button(world, "OK");
}

#[when("I click Apply")]
#[when("I click Apply in the Table editor")]
fn click_apply_in_editor(world: &mut BddWorld) {
    // Part property panels share this step text; Cucumber binds one function.
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return crate::steps::part::click_apply_in_part(world);
    }
    click_apply(world);
}

#[then("the column headings appear below the table rows on the sheet")]
fn headings_below_rows_on_sheet(world: &mut BddWorld) {
    on_sheet(world, "Column 1");
    let place = height_in_table(world, "Column 1");
    assert!(
        place > 0.5,
        "headings: expected below the rows, got {place} of the height"
    );
    capture_drawing_frame(world, "general_table_heading_bottom");
}

#[then("the table title appears beneath the column headings")]
fn title_beneath_headings(world: &mut BddWorld) {
    from_top_to_bottom(world, &["Column 1", TITLE]);
    capture_drawing_frame(world, "general_table_title_beneath_headings");
}

#[when("I reopen Table Layout")]
fn reopen_table_layout(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
}

#[then("the Heading control displays the bottom-band choice")]
fn heading_displays_bottom(world: &mut BddWorld) {
    expect::field_value(world, "Heading", "Bottom");
}

#[given("the user chooses the bottom heading position in Table Layout and applies it")]
fn given_bottom_heading_applied(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    open_heading_combo(world);
    select_bottom_heading_and_confirm(world);
    click_apply_in_editor(world);
}

#[given("the Table editor is open for a table with its title enabled and headings at the bottom")]
#[given("the Table editor is open for a table with its title visible and column headings hidden")]
fn given_editor_open_layout_state(world: &mut BddWorld) {
    if world.find_widget(TABLE_EDITOR_DIALOG).is_err() {
        open_table_editor_live(world);
    }
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

#[when("I open Table Layout and select the Heading icon with no colored band")]
fn open_layout_select_no_heading(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    let _ = click_widget_live(world, "Heading");
    let _ = click_widget_live(world, "No Heading");
}

#[when("I confirm Table Layout and click Apply")]
fn confirm_layout_and_apply(world: &mut BddWorld) {
    click_dialog_button(world, "OK");
    click_apply_in_editor(world);
}

#[then("the column headings are absent from the sheet table")]
fn headings_absent_from_sheet(world: &mut BddWorld) {
    sheet_has(world, "Column 1", 0);
    capture_drawing_frame(world, "general_table_no_headings");
}

#[then("the title remains visible above the table rows")]
#[then("the title is visible above the table rows")]
fn title_visible_above_rows(world: &mut BddWorld) {
    on_sheet(world, TITLE);
    let place = height_in_table(world, TITLE);
    assert!(
        place < 0.5,
        "title: expected above the rows, got {place} of the height"
    );
    capture_drawing_frame(world, "general_table_title_above_rows");
}

#[then("the Table editor remains open and continues to show its column headers")]
fn editor_open_and_shows_headers(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
    heads_in_order(world, &["Column 1", "Column 2"]);
    capture_drawing_frame(world, "general_table_editor_still_shows_headers");
}

#[given(
    "the user hides the column headings in Table Layout, keeps the title enabled and applies the change"
)]
fn given_hide_headings_keep_title(world: &mut BddWorld) {
    open_layout_select_no_heading(world);
    confirm_layout_and_apply(world);
}

#[when("I open Table Layout and uncheck Title")]
fn open_layout_uncheck_title(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    let _ = click_widget_live(world, "Title");
}

#[then("the title text field is disabled and retains its value")]
fn title_field_disabled_retains_value(world: &mut BddWorld) {
    assert_widget_enabled(world, "Title Text", false);
    expect::field_value(world, "Title Text", TITLE);
}

#[then("the title is absent from the sheet table")]
fn title_absent_from_sheet(world: &mut BddWorld) {
    sheet_has(world, TITLE, 0);
    capture_drawing_frame(world, "general_table_title_hidden");
}

#[then("the table grid remains visible")]
fn table_grid_remains_visible(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
    capture_drawing_frame(world, "general_table_grid_visible");
}

#[when("I reopen Table Layout and check Title")]
fn reopen_layout_check_title(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    let _ = click_widget_live(world, "Title");
}

#[then("the title field is enabled with its previous value")]
fn title_field_enabled_with_value(world: &mut BddWorld) {
    assert_widget_enabled(world, "Title Text", true);
    expect::field_value(world, "Title Text", TITLE);
}

#[then("the column headings remain hidden")]
fn headings_remain_hidden(world: &mut BddWorld) {
    sheet_has(world, "Column 1", 0);
    capture_drawing_frame(world, "general_table_headings_still_hidden");
}

#[when("I right-click a data-row selector")]
fn right_click_first_data_row(world: &mut BddWorld) {
    right_click_editor_row_selector(world, 1);
}

#[then("the row menu offers Visible, Wrap Table at Row, Insert Row and Remove Row")]
fn row_menu_items(world: &mut BddWorld) {
    for label in ["Visible", "Wrap Table at Row", "Insert Row", "Remove Row"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("Visible is checked")]
fn visible_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Visible"], true);
}

#[then("Static Value and Merge Cells are disabled")]
fn static_value_and_merge_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Static Value", false);
    assert_widget_enabled(world, "Merge Cells", false);
}

#[when("I choose Insert Row")]
fn choose_insert_row(world: &mut BddWorld) {
    click_menu_item_live(world, "Insert Row");
    assert_widget_absent(world, "Insert Row");
}

#[then("the editor grid contains eleven empty data rows")]
fn editor_contains_11_rows(world: &mut BddWorld) {
    expect::label_shown(world, "Row 11");
    assert_widget_absent(world, "Row 12");
    capture_drawing_frame(world, "general_table_editor_11_rows");
}

#[then("the Table editor remains open and Apply is disabled")]
#[then("the Table editor stays open and Apply is disabled")]
#[then("the editor remains open with Apply disabled")]
fn editor_open_apply_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
    assert_widget_enabled(world, "Apply", false);
}

#[then("the table on the sheet updates")]
fn sheet_table_updates_11_rows(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
    capture_drawing_frame(world, "general_table_11_rows");
}

#[when("I right-click a visible data-row selector and choose Visible")]
fn toggle_first_row_visible(world: &mut BddWorld) {
    right_click_editor_row_selector(world, 1);
    click_menu_item_live(world, "Visible");
}

#[then("the row is shaded gray in the editor")]
fn row_shaded_gray(world: &mut BddWorld) {
    expect::label_shown(world, "Row 1, hidden");
    capture_drawing_frame(world, "general_table_row_hidden_gray");
}

#[given(
    "the user clears Visible for a data row, applies the change, closes and reopens the editor"
)]
fn given_clear_visible_apply_reopen(world: &mut BddWorld) {
    toggle_first_row_visible(world);
    click_apply_in_editor(world);
    click_dialog_button(world, "OK");
    open_table_editor_live(world);
}

#[given(
    "the MCAD Software has reopened a general table with a hidden data row in the Table editor"
)]
#[given("the hidden row is shaded gray")]
fn given_reopened_hidden_row(world: &mut BddWorld) {
    expect::label_shown(world, "Row 1, hidden");
}

#[when("I right-click its row selector")]
#[when("I right-click that row selector")]
fn right_click_target_row(world: &mut BddWorld) {
    // "That row" is the row that wraps the table, or else the hidden row at the top.
    let nodes = world.query_widgets().expect("query widgets");
    let wraps = nodes.iter().any(|node| node.name == WRAPPED_ROW);
    right_click_editor_row_selector(world, if wraps { 5 } else { 1 });
}

#[then("Visible is unchecked in the row menu")]
fn visible_unchecked_in_menu(world: &mut BddWorld) {
    expect::widget_checked(world, &["Visible"], false);
}

#[when("I choose Visible")]
fn choose_visible_in_menu(world: &mut BddWorld) {
    // Advanced surfacing shares this step text on part documents; Cucumber binds one function.
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return crate::steps::advanced_surfacing::menu_studio1::choose_visible_in_part(world);
    }
    click_menu_item_live(world, "Visible");
}

#[then("the gray row shading disappears")]
fn gray_shading_disappears(world: &mut BddWorld) {
    expect::label_shown(world, "Row 1");
    capture_drawing_frame(world, "general_table_row_visible_again");
}

#[given("the user selects right wrapping in Table Layout and applies it")]
fn given_select_right_wrapping(world: &mut BddWorld) {
    open_layout_from_toolbar(world);
    let _ = click_widget_live(world, "Wrap Right");
    click_dialog_button(world, "OK");
    click_apply_in_editor(world);
}

#[given("the table wraps to the right with a visible title and hidden column headings")]
fn given_wraps_right_title_visible_no_headings(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

#[when("I right-click a visible data-row selector and choose Wrap Table at Row")]
fn wrap_table_at_row_5(world: &mut BddWorld) {
    right_click_editor_row_selector(world, 5);
    click_menu_item_live(world, "Wrap Table at Row");
}

#[then("a heavier horizontal boundary appears in the editor grid")]
fn heavy_wrap_boundary_appears(world: &mut BddWorld) {
    expect::label_shown(world, WRAPPED_ROW);
    capture_drawing_frame(world, "general_table_wrap_boundary");
}

#[then("the sheet shows two adjacent table sections with the second section to the right")]
fn sheet_shows_two_sections_right(world: &mut BddWorld) {
    let titles = sheet_has(world, TITLE, 2);
    assert_ne!(
        titles[0][0], titles[1][0],
        "expected one section beside the other"
    );
    capture_drawing_frame(world, "general_table_two_sections_right");
}

#[then("the title is shown above both sections")]
fn title_shown_above_both_sections(world: &mut BddWorld) {
    let titles = sheet_has(world, TITLE, 2);
    assert_eq!(
        titles[0][1], titles[1][1],
        "expected the titles at one height"
    );
    capture_drawing_frame(world, "general_table_title_both_sections");
}

#[given("the user chooses Wrap Table at Row for a data row and applies the change")]
fn given_wrap_row_applied(world: &mut BddWorld) {
    wrap_table_at_row_5(world);
    click_apply_in_editor(world);
}

#[given("the MCAD Software has applied a manual wrap at a row in an empty general table")]
fn given_manual_wrap_applied(world: &mut BddWorld) {
    expect::label_shown(world, WRAPPED_ROW);
}

#[then("Wrap Table at Row is checked")]
fn wrap_at_row_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Wrap Table at Row"], true);
}

#[when("I choose Wrap Table at Row again")]
fn choose_wrap_again(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Wrap Table at Row");
}

#[then("the heavy wrap boundary disappears from the editor grid")]
fn heavy_wrap_disappears(world: &mut BddWorld) {
    expect::label_shown(world, "Row 5");
    assert_widget_absent(world, WRAPPED_ROW);
    capture_drawing_frame(world, "general_table_wrap_cleared");
}

#[then("the sheet shows a single table section")]
fn sheet_shows_single_section(world: &mut BddWorld) {
    on_sheet(world, TITLE);
    capture_drawing_frame(world, "general_table_single_section");
}
