// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for CSV source updates, blank rows, split/unsplit, and table rotation.

use super::{
    TABLE_EDITOR_DIALOG, accept_table_create_dialog, append_csv_line, assert_widget_enabled,
    click_dialog_button, click_sheet_mm_for_table,
    csv_and_browser_steps::{
        accept_dialog_and_place, browse_and_select_csv, given_place_csv_default,
        sheet_shows_b_before_a, sort_item_descending_and_confirm,
    },
    open_table_editor_live, right_click_browser_table_entry, right_click_editor_row_selector,
    settled_table_count, start_general_table_ribbon,
    steps::click_apply,
    table_checks::{from_left_to_right, from_top_to_bottom, heads_in_order, row_has, sheet_has},
};
use crate::{
    steps::{
        drawing::helpers::{
            assert_widget_absent, capture_drawing_frame, click_menu_item_live, click_widget_live,
            refresh_drawing_state, wait_for_widget,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a table from that CSV with Use First Row for Column Headers enabled, sorts Item descending and applies the sort"
)]
fn given_place_csv_sort_desc_apply(world: &mut BddWorld) {
    given_place_csv_default(world);
    open_table_editor_live(world);
    sort_item_descending_and_confirm(world);
    click_apply(world);
    click_dialog_button(world, "OK");
}

#[given(
    "the MCAD Software has a CSV table showing rows B, 20 and A, 10 after descending Item sorting"
)]
fn given_csv_sorted_ba(world: &mut BddWorld) {
    sheet_shows_b_before_a(world);
}

#[when("the external CSV source gains a row C, 30")]
fn csv_gains_c30(world: &mut BddWorld) {
    append_csv_line(world, "C,30");
}

#[then("the sheet table still shows the previous two rows before update")]
fn sheet_still_two_rows(world: &mut BddWorld) {
    from_top_to_bottom(world, &["20", "10"]);
    sheet_has(world, "30", 0);
    capture_drawing_frame(world, "general_table_before_csv_update");
}

#[then("Update is enabled")]
fn update_is_enabled(world: &mut BddWorld) {
    let found = world
        .query_widgets()
        .unwrap_or_default()
        .into_iter()
        .find(|n| n.role == "list item" && n.name == "Update")
        .expect("expected Update menu item");
    assert!(found.enabled, "expected Update menu item to be enabled");
}

#[when("I choose Update")]
fn choose_update_menu_item(world: &mut BddWorld) {
    click_menu_item_live(world, "Update");
    refresh_drawing_state(world);
}

#[then("the sheet table shows rows B, 20; A, 10; and C, 30 in that order")]
fn sheet_shows_b_a_c(world: &mut BddWorld) {
    from_top_to_bottom(world, &["20", "10", "30"]);
    capture_drawing_frame(world, "general_table_after_csv_update_bac");
}

#[given("the user opens General Table and selects that CSV as the source")]
fn given_open_table_select_csv(world: &mut BddWorld) {
    start_general_table_ribbon(world);
    browse_and_select_csv(world);
}

#[when("I clear Use First Row for Column Headers")]
fn clear_use_first_row(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Use First Row for Column Headers");
}

#[when("I accept and place the table on the sheet")]
fn accept_and_place(world: &mut BddWorld) {
    accept_dialog_and_place(world);
}

#[when("I open the placed table for editing")]
fn open_placed_for_edit(world: &mut BddWorld) {
    open_table_editor_live(world);
}

#[then("the two column headings are blank")]
fn two_headings_blank(world: &mut BddWorld) {
    heads_in_order(
        world,
        &["Column 1 without heading", "Column 2 without heading"],
    );
    capture_drawing_frame(world, "general_table_blank_headings");
}

#[then("the editor shows data rows A, 10; B, 20; and C, 30")]
fn editor_shows_abc(world: &mut BddWorld) {
    let names = ["Column 1", "Column 2"];
    for (at, [item, length]) in [["A", "10"], ["B", "20"], ["C", "30"]]
        .into_iter()
        .enumerate()
    {
        row_has(world, at + 1, [(names[0], item), (names[1], length)]);
    }
    capture_drawing_frame(world, "general_table_editor_abc");
}

#[then("Item, Length is not shown as a data row")]
fn item_length_not_data_row(world: &mut BddWorld) {
    assert_widget_absent(world, "Row 4");
    capture_drawing_frame(world, "general_table_no_header_as_data");
}

#[given(
    "the user places a table from that CSV with Use First Row for Column Headers enabled and opens its editor"
)]
fn given_place_csv_and_open_editor(world: &mut BddWorld) {
    given_place_csv_default(world);
    open_table_editor_live(world);
}

#[given("the MCAD Software has a CSV table open in its editor with rows A, 10; B, 20; and C, 30")]
fn given_csv_editor_open_abc(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
    row_has(world, 1, [("Item", "A"), ("Length", "10")]);
    row_has(world, 3, [("Item", "C"), ("Length", "30")]);
}

#[when("I right-click the selector of the source-derived A, 10 row")]
fn right_click_source_row_a(world: &mut BddWorld) {
    right_click_editor_row_selector(world, 1);
}

#[then("Visible is checked and Wrap Table at Row and Insert Row are available")]
fn csv_row_menu_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Visible"], true);
    assert_widget_enabled(world, "Wrap Table at Row", true);
    assert_widget_enabled(world, "Insert Row", true);
}

#[then("Remove Row is disabled and Static Value is available")]
fn remove_disabled_static_available(world: &mut BddWorld) {
    assert_widget_enabled(world, "Remove Row", false);
    assert_widget_enabled(world, "Static Value", true);
}

#[then("a blank row appears between A, 10 and B, 20")]
fn blank_row_between_a_b(world: &mut BddWorld) {
    row_has(world, 1, [("Item", "A"), ("Length", "10")]);
    row_has(world, 2, [("Item", ""), ("Length", "")]);
    row_has(world, 3, [("Item", "B"), ("Length", "20")]);
    capture_drawing_frame(world, "general_table_blank_row_inserted");
}

#[when("I right-click the new blank row selector")]
fn right_click_new_blank_row(world: &mut BddWorld) {
    right_click_editor_row_selector(world, 2);
}

#[then("Remove Row is available and Static Value is disabled")]
fn remove_available_static_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Remove Row", true);
    assert_widget_enabled(world, "Static Value", false);
}

#[given(
    "the user places two tables from that same CSV with Use First Row for Column Headers enabled"
)]
fn given_place_two_csv_tables(world: &mut BddWorld) {
    given_place_csv_default(world);
    start_general_table_ribbon(world);
    browse_and_select_csv(world);
    accept_table_create_dialog(world);
    click_sheet_mm_for_table(world, [230.0, 220.0]);
}

#[given(
    "the user opens the first table, inserts a blank row between A and B, and applies the change"
)]
fn given_insert_blank_first_table(world: &mut BddWorld) {
    open_table_editor_live(world);
    right_click_editor_row_selector(world, 1);
    click_menu_item_live(world, "Insert Row");
    click_apply(world);
    click_dialog_button(world, "OK");
}

#[given("the MCAD Software has two tables on a sheet referencing the same CSV source")]
#[given("one table has an accepted blank row between source rows A, 10 and B, 20")]
fn given_two_csv_tables_verified(world: &mut BddWorld) {
    let count = settled_table_count(world, |n| n == 2);
    assert_eq!(
        count, 2,
        "expected exactly 2 CSV tables on the sheet, got {count}"
    );
}

#[when("the CSV source gains a row D, 40")]
fn csv_gains_d40(world: &mut BddWorld) {
    append_csv_line(world, "D,40");
}

#[when("I choose Update from that table's browser menu")]
fn choose_update_from_first_table_menu(world: &mut BddWorld) {
    right_click_browser_table_entry(world);
    click_menu_item_live(world, "Update");
    refresh_drawing_state(world);
}

#[then("that table displays D, 40 and retains the blank row between A, 10 and B, 20")]
fn first_table_has_d40_and_blank(world: &mut BddWorld) {
    let left = sheet_has(world, "40", 2).into_iter().map(|[x, _]| x).min();
    let column = |text| {
        let places = sheet_has(world, text, 2).into_iter();
        let own = places.min_by_key(|place| place[0]).expect("a place");
        own[1]
    };
    let (a, b, c) = (column("10"), column("20"), column("30"));
    assert!(
        left.is_some() && b - a > c - b,
        "blank row: expected after A, got {a}, {b}, {c}"
    );
    capture_drawing_frame(world, "general_table_first_d40_with_blank");
}

#[then("the other table referencing the same source also displays D, 40")]
fn second_table_also_has_d40(world: &mut BddWorld) {
    sheet_has(world, "40", 2);
    capture_drawing_frame(world, "general_table_second_d40");
}

#[when("I open the Table submenu from its browser context menu")]
fn open_table_submenu(world: &mut BddWorld) {
    right_click_browser_table_entry(world);
    click_menu_item_live(world, "Table");
}

#[then("Split Table and Un-split Table are shown disabled in this state")]
fn split_unsplit_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Split Table", false);
    assert_widget_enabled(world, "Un-split Table", false);
}

#[when("I open Rotate from its browser context menu")]
fn open_rotate_submenu(world: &mut BddWorld) {
    right_click_browser_table_entry(world);
    click_menu_item_live(world, "Rotate");
}

#[then("Rotate 90 CW and Rotate 90 CCW are available")]
fn rotate_items_available(world: &mut BddWorld) {
    assert_widget_enabled(world, "Rotate 90 CW", true);
    assert_widget_enabled(world, "Rotate 90 CCW", true);
}

#[when("I choose Rotate 90 CW")]
fn choose_rotate_90_cw(world: &mut BddWorld) {
    click_menu_item_live(world, "Rotate 90 CW");
    refresh_drawing_state(world);
}

#[then("the table grid, title and values rotate clockwise together on the sheet")]
fn table_rotated_90_cw(world: &mut BddWorld) {
    // The rows now go from right to left, and the headings go from top to bottom.
    from_left_to_right(world, &["20", "10", "Length"]);
    from_top_to_bottom(world, &["Item", "Length"]);
    capture_drawing_frame(world, "general_table_rotated_90_cw");
}

#[when("I choose Rotate 90 CCW from the same menu")]
fn choose_rotate_90_ccw(world: &mut BddWorld) {
    right_click_browser_table_entry(world);
    click_menu_item_live(world, "Rotate");
    click_menu_item_live(world, "Rotate 90 CCW");
    refresh_drawing_state(world);
}

#[then("the table returns to its horizontal orientation")]
fn table_horizontal_again(world: &mut BddWorld) {
    from_top_to_bottom(world, &["Length", "10", "20"]);
    from_left_to_right(world, &["Item", "Length"]);
    capture_drawing_frame(world, "general_table_rotated_horizontal");
}
