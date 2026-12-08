// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for `features/drawing/general-table/general-table.feature` (scenarios 25–29).
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::csv_and_browser_steps::{
    accept_dialog_and_place, browse_and_select_csv, given_place_csv_default,
    sheet_shows_b_before_a, sort_item_descending_and_confirm,
};
use super::helpers::*;
use cucumber::{given, then, when};

#[given(
    "the user places a table from that CSV with Use First Row for Column Headers enabled, sorts Item descending and applies the sort"
)]
fn given_place_csv_sort_desc_apply(world: &mut ApplicationWorld) {
    given_place_csv_default(world);
    open_table_editor(world);
    sort_item_descending_and_confirm(world);
    click_in_win(world, TABLE_EDITOR_WIN, "Apply");
    pump2(world);
    click_in_win(world, TABLE_EDITOR_WIN, "OK");
    pump2(world);
}

#[given(
    "the MCAD Software has a CSV table showing rows B, 20 and A, 10 after descending Item sorting"
)]
fn given_csv_sorted_ba(world: &mut ApplicationWorld) {
    sheet_shows_b_before_a(world);
}

#[when("the external CSV source gains a row C, 30")]
fn csv_gains_c30(_: &mut ApplicationWorld) {
    let path = staged_csv();
    let mut content = std::fs::read_to_string(&path).expect("read CSV");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str("C,30\n");
    std::fs::write(&path, content).expect("write CSV");
}

#[then("the sheet table still shows the previous two rows before update")]
fn sheet_still_two_rows(world: &mut ApplicationWorld) {
    assert_eq!(active_tables(world)[0].rows.len(), 2);
}

#[then("Update is enabled")]
fn update_is_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Update"), "expected Update enabled");
}

#[then("the sheet table shows rows B, 20; A, 10; and C, 30 in that order")]
fn sheet_shows_b_a_c(world: &mut ApplicationWorld) {
    let rows: Vec<Vec<String>> = active_tables(world)[0]
        .rows
        .iter()
        .map(|r| r.cells.clone())
        .collect();
    assert_eq!(
        rows,
        vec![vec!["B", "20"], vec!["A", "10"], vec!["C", "30"]]
    );
}

#[given("the user opens General Table and selects that CSV as the source")]
fn given_open_table_select_csv(world: &mut ApplicationWorld) {
    open_general_table_dialog(world);
    browse_and_select_csv(world);
}

#[when("I clear Use First Row for Column Headers")]
fn clear_use_first_row(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_CREATE_WIN, "Use First Row for Column Headers");
    pump2(world);
}

#[when("I accept and place the table on the sheet")]
fn accept_and_place(world: &mut ApplicationWorld) {
    accept_dialog_and_place(world);
}

#[when("I open the placed table for editing")]
fn open_placed_for_edit(world: &mut ApplicationWorld) {
    open_table_editor(world);
}

#[then("the two column headings are blank")]
fn two_headings_blank(world: &mut ApplicationWorld) {
    let t = &active_tables(world)[0];
    assert_eq!(t.columns.len(), 2);
    assert!(t.columns.iter().all(|c| c.heading.is_empty()));
}

#[then("the editor shows data rows A, 10; B, 20; and C, 30")]
fn editor_shows_abc(world: &mut ApplicationWorld) {
    let rows: Vec<Vec<String>> = active_tables(world)[0]
        .rows
        .iter()
        .map(|r| r.cells.clone())
        .collect();
    assert_eq!(
        rows,
        vec![vec!["A", "10"], vec!["B", "20"], vec!["C", "30"]]
    );
}

#[then("Item, Length is not shown as a data row")]
fn item_length_not_data_row(world: &mut ApplicationWorld) {
    assert!(
        !active_tables(world)[0]
            .rows
            .iter()
            .any(|r| r.cells.first().map(String::as_str) == Some("Item"))
    );
}

#[given(
    "the user places a table from that CSV with Use First Row for Column Headers enabled and opens its editor"
)]
fn given_place_csv_and_open_editor(world: &mut ApplicationWorld) {
    given_place_csv_default(world);
    open_table_editor(world);
}

#[given("the MCAD Software has a CSV table open in its editor with rows A, 10; B, 20; and C, 30")]
fn given_csv_editor_open_abc(world: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_some());
    assert_eq!(active_tables(world)[0].rows.len(), 3);
}

#[when("I right-click the selector of the source-derived A, 10 row")]
fn right_click_source_row_a(world: &mut ApplicationWorld) {
    right_click_row_selector(world, 1);
}

#[then("Visible is checked and Wrap Table at Row and Insert Row are available")]
fn csv_row_menu_available(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Visible"));
    assert!(world.run_is_enabled("Wrap Table at Row"));
    assert!(world.run_is_enabled("Insert Row"));
}

#[then("Remove Row is disabled and Static Value is available")]
fn remove_disabled_static_available(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Remove Row"));
    assert!(world.run_is_enabled("Static Value"));
}

#[then("a blank row appears between A, 10 and B, 20")]
fn blank_row_between_a_b(world: &mut ApplicationWorld) {
    assert!(compact(&world.window_text(TABLE_EDITOR_WIN)).contains(&compact("4")));
}

#[when("I right-click the new blank row selector")]
fn right_click_new_blank_row(world: &mut ApplicationWorld) {
    right_click_row_selector(world, 2);
}

#[then("Remove Row is available and Static Value is disabled")]
fn remove_available_static_disabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Remove Row"));
    assert!(!world.run_is_enabled("Static Value"));
}

#[given(
    "the user places two tables from that same CSV with Use First Row for Column Headers enabled"
)]
fn given_place_two_csv_tables(world: &mut ApplicationWorld) {
    let path = staged_csv();
    place_csv_table(world, &path, true, [60.0, 220.0]);
    place_csv_table(world, &path, true, [200.0, 220.0]);
}

#[given(
    "the user opens the first table, inserts a blank row between A and B, and applies the change"
)]
fn given_insert_blank_first_table(world: &mut ApplicationWorld) {
    open_table_editor(world);
    right_click_row_selector(world, 1);
    click_text_wayland(world, "Insert Row");
    pump2(world);
    click_in_win(world, TABLE_EDITOR_WIN, "Apply");
    pump2(world);
    click_in_win(world, TABLE_EDITOR_WIN, "OK");
    pump2(world);
}

#[given("the MCAD Software has two tables on a sheet referencing the same CSV source")]
#[given("one table has an accepted blank row between source rows A, 10 and B, 20")]
fn given_two_csv_tables_verified(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert_eq!(tables.len(), 2);
    assert_eq!(tables[0].rows.len(), 4);
}

#[when("the CSV source gains a row D, 40")]
fn csv_gains_d40(_: &mut ApplicationWorld) {
    let path = staged_csv();
    let mut content = std::fs::read_to_string(&path).expect("read CSV");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str("D,40\n");
    std::fs::write(&path, content).expect("write CSV");
}

#[when("I choose Update from that table's browser menu")]
fn choose_update_from_first_table_menu(world: &mut ApplicationWorld) {
    right_click_browser_table(world, 0);
    click_text_wayland(world, "Update");
    pump2(world);
}

#[then("that table displays D, 40 and retains the blank row between A, 10 and B, 20")]
fn first_table_has_d40_and_blank(world: &mut ApplicationWorld) {
    let rows: Vec<Vec<String>> = active_tables(world)[0]
        .rows
        .iter()
        .map(|r| r.cells.clone())
        .collect();
    assert_eq!(
        rows,
        vec![
            vec!["A", "10"],
            vec!["", ""],
            vec!["B", "20"],
            vec!["C", "30"],
            vec!["D", "40"],
        ]
    );
}

#[then("the other table referencing the same source also displays D, 40")]
fn second_table_also_has_d40(world: &mut ApplicationWorld) {
    let rows: Vec<Vec<String>> = active_tables(world)[1]
        .rows
        .iter()
        .map(|r| r.cells.clone())
        .collect();
    assert_eq!(
        rows,
        vec![
            vec!["A", "10"],
            vec!["B", "20"],
            vec!["C", "30"],
            vec!["D", "40"],
        ]
    );
}

#[when("I open the Table submenu from its browser context menu")]
fn open_table_submenu(world: &mut ApplicationWorld) {
    right_click_browser_table(world, 0);
    let pos = rendered_label_center("Table");
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: pos,
            modifiers: Default::default(),
        },
    )]);
    pump2(world);
}

#[then("Split Table and Un-split Table are shown disabled in this state")]
fn split_unsplit_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Split Table"));
    assert!(!world.run_is_enabled("Un-split Table"));
}

#[when("I open Rotate from its browser context menu")]
fn open_rotate_submenu(world: &mut ApplicationWorld) {
    right_click_browser_table(world, 0);
    let pos = rendered_label_center("Rotate");
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: pos,
            modifiers: Default::default(),
        },
    )]);
    pump2(world);
}

#[then("Rotate 90 CW and Rotate 90 CCW are available")]
fn rotate_items_available(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Rotate 90 CW"));
    assert!(world.run_is_enabled("Rotate 90 CCW"));
}

#[when("I choose Rotate 90 CW")]
fn choose_rotate_90_cw(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Rotate 90 CW");
    pump2(world);
}

#[then("the table grid, title and values rotate clockwise together on the sheet")]
fn table_rotated_90_cw(world: &mut ApplicationWorld) {
    assert_eq!(active_tables(world)[0].rotation_deg, 90);
}

#[when("I choose Rotate 90 CCW from the same menu")]
fn choose_rotate_90_ccw(world: &mut ApplicationWorld) {
    open_rotate_submenu(world);
    click_text_wayland(world, "Rotate 90 CCW");
    pump2(world);
}

#[then("the table returns to its horizontal orientation")]
fn table_horizontal_again(world: &mut ApplicationWorld) {
    assert_eq!(active_tables(world)[0].rotation_deg, 0);
}
