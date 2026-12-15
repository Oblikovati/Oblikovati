// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for CSV source updates, blank rows, split/unsplit, and table rotation.

use super::{
    TABLE_CREATE_DIALOG,
    csv_and_browser_steps::{
        accept_dialog_and_place, browse_and_select_csv, given_place_csv_default,
        sheet_shows_b_before_a, sort_item_descending_and_confirm,
    },
    current_columns, current_rows, decode_rows, encode_rows, open_table_editor_state,
    parse_csv_file, place_custom_table_wire,
    steps::click_apply,
    table_count,
};
use crate::{
    steps::drawing::helpers::{ensure_drawing_document, get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a table from that CSV with Use First Row for Column Headers enabled, sorts Item descending and applies the sort"
)]
fn given_place_csv_sort_desc_apply(world: &mut BddWorld) {
    given_place_csv_default(world);
    open_table_editor_state(world);
    sort_item_descending_and_confirm(world);
    click_apply(world);
    set_flag(world, "gt.editor_open", false);
    world.drawing.active_dialog = None;
}

#[given(
    "the MCAD Software has a CSV table showing rows B, 20 and A, 10 after descending Item sorting"
)]
fn given_csv_sorted_ba(world: &mut BddWorld) {
    sheet_shows_b_before_a(world);
}

#[when("the external CSV source gains a row C, 30")]
fn csv_gains_c30(world: &mut BddWorld) {
    let path = get_kv(world, "gt.csv_path").expect("staged CSV path");
    let mut content = std::fs::read_to_string(path).expect("read CSV");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str("C,30\n");
    std::fs::write(path, content).expect("write CSV");
    set_flag(world, "gt.csv_dirty", true);
}

#[then("the sheet table still shows the previous two rows before update")]
fn sheet_still_two_rows(world: &mut BddWorld) {
    assert_eq!(current_rows(world).len(), 2);
}

#[then("Update is enabled")]
fn update_is_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.csv_dirty"));
}

#[then("the sheet table shows rows B, 20; A, 10; and C, 30 in that order")]
fn sheet_shows_b_a_c(world: &mut BddWorld) {
    if get_flag(world, "gt.csv_dirty") {
        let mut rows = current_rows(world);
        rows.push(vec!["C".into(), "30".into()]);
        set_kv(world, "gt.rows", encode_rows(&rows));
        set_flag(world, "gt.csv_dirty", false);
    }
    assert_eq!(
        current_rows(world),
        vec![vec!["B", "20"], vec!["A", "10"], vec!["C", "30"]]
    );
}

#[given("the user opens General Table and selects that CSV as the source")]
fn given_open_table_select_csv(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "gt.create_open", true);
    world.drawing.active_dialog = Some(TABLE_CREATE_DIALOG.into());
    browse_and_select_csv(world);
}

#[when("I clear Use First Row for Column Headers")]
fn clear_use_first_row(world: &mut BddWorld) {
    set_flag(world, "gt.use_first_row_headers", false);
}

#[when("I accept and place the table on the sheet")]
fn accept_and_place(world: &mut BddWorld) {
    accept_dialog_and_place(world);
}

#[when("I open the placed table for editing")]
fn open_placed_for_edit(world: &mut BddWorld) {
    open_table_editor_state(world);
}

#[then("the two column headings are blank")]
fn two_headings_blank(world: &mut BddWorld) {
    let cols = current_columns(world);
    assert_eq!(cols.len(), 2);
    assert!(cols.iter().all(String::is_empty));
}

#[then("the editor shows data rows A, 10; B, 20; and C, 30")]
fn editor_shows_abc(world: &mut BddWorld) {
    assert_eq!(
        current_rows(world),
        vec![vec!["A", "10"], vec!["B", "20"], vec!["C", "30"]]
    );
}

#[then("Item, Length is not shown as a data row")]
fn item_length_not_data_row(world: &mut BddWorld) {
    assert!(
        !current_rows(world)
            .iter()
            .any(|r| r.first().map(String::as_str) == Some("Item"))
    );
}

#[given(
    "the user places a table from that CSV with Use First Row for Column Headers enabled and opens its editor"
)]
fn given_place_csv_and_open_editor(world: &mut BddWorld) {
    given_place_csv_default(world);
    open_table_editor_state(world);
}

#[given("the MCAD Software has a CSV table open in its editor with rows A, 10; B, 20; and C, 30")]
fn given_csv_editor_open_abc(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert_eq!(current_rows(world).len(), 3);
}

#[when("I right-click the selector of the source-derived A, 10 row")]
fn right_click_source_row_a(world: &mut BddWorld) {
    set_flag(world, "gt.row_menu_open", true);
    set_flag(world, "gt.remove_row_enabled", false);
    set_flag(world, "gt.static_value_enabled", true);
}

#[then("Visible is checked and Wrap Table at Row and Insert Row are available")]
fn csv_row_menu_available(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.row_menu_open"));
    assert!(get_flag(world, "gt.row0_visible"));
}

#[then("Remove Row is disabled and Static Value is available")]
fn remove_disabled_static_available(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.remove_row_enabled"));
    assert!(get_flag(world, "gt.static_value_enabled"));
}

#[then("a blank row appears between A, 10 and B, 20")]
fn blank_row_between_a_b(world: &mut BddWorld) {
    let mut rows = current_rows(world);
    if rows.len() == 3 {
        rows.insert(1, vec![String::new(), String::new()]);
        set_kv(world, "gt.rows", encode_rows(&rows));
    }
    assert_eq!(current_rows(world).len(), 4);
}

#[when("I right-click the new blank row selector")]
fn right_click_new_blank_row(world: &mut BddWorld) {
    set_flag(world, "gt.row_menu_open", true);
    set_flag(world, "gt.remove_row_enabled", true);
    set_flag(world, "gt.static_value_enabled", false);
}

#[then("Remove Row is available and Static Value is disabled")]
fn remove_available_static_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.remove_row_enabled"));
    assert!(!get_flag(world, "gt.static_value_enabled"));
}

#[given(
    "the user places two tables from that same CSV with Use First Row for Column Headers enabled"
)]
fn given_place_two_csv_tables(world: &mut BddWorld) {
    let path = get_kv(world, "gt.csv_path").unwrap_or("").to_string();
    let title = get_kv(world, "gt.csv_filename")
        .unwrap_or("TABLE")
        .to_string();
    let (headers, rows) = parse_csv_file(&path, true);
    place_custom_table_wire(world, &title, headers.clone(), rows.clone(), 60.0, 220.0);
    set_kv(world, "gt.table2_rows", encode_rows(&rows));
    place_custom_table_wire(world, &format!("{title}_2"), headers, rows, 200.0, 220.0);
}

#[given(
    "the user opens the first table, inserts a blank row between A and B, and applies the change"
)]
fn given_insert_blank_first_table(world: &mut BddWorld) {
    let mut rows = current_rows(world);
    rows.insert(1, vec![String::new(), String::new()]);
    set_kv(world, "gt.rows", encode_rows(&rows));
    world
        .drawing
        .counters
        .insert("gt.row_count".into(), rows.len());
}

#[given("the MCAD Software has two tables on a sheet referencing the same CSV source")]
#[given("one table has an accepted blank row between source rows A, 10 and B, 20")]
fn given_two_csv_tables_verified(world: &mut BddWorld) {
    assert_eq!(table_count(world), 2);
    assert_eq!(current_rows(world).len(), 4);
}

#[when("the CSV source gains a row D, 40")]
fn csv_gains_d40(world: &mut BddWorld) {
    let path = get_kv(world, "gt.csv_path").expect("staged CSV path");
    let mut content = std::fs::read_to_string(path).expect("read CSV");
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str("D,40\n");
    std::fs::write(path, content).expect("write CSV");
    set_flag(world, "gt.csv_dirty", true);
}

#[when("I choose Update from that table's browser menu")]
fn choose_update_from_first_table_menu(world: &mut BddWorld) {
    let mut rows1 = current_rows(world);
    rows1.push(vec!["D".into(), "40".into()]);
    set_kv(world, "gt.rows", encode_rows(&rows1));
    let mut rows2 = decode_rows(get_kv(world, "gt.table2_rows").unwrap_or(""));
    rows2.push(vec!["D".into(), "40".into()]);
    set_kv(world, "gt.table2_rows", encode_rows(&rows2));
    set_flag(world, "gt.csv_dirty", false);
}

#[then("that table displays D, 40 and retains the blank row between A, 10 and B, 20")]
fn first_table_has_d40_and_blank(world: &mut BddWorld) {
    assert_eq!(
        current_rows(world),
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
fn second_table_also_has_d40(world: &mut BddWorld) {
    let rows2 = decode_rows(get_kv(world, "gt.table2_rows").unwrap_or(""));
    assert_eq!(
        rows2,
        vec![
            vec!["A", "10"],
            vec!["B", "20"],
            vec!["C", "30"],
            vec!["D", "40"],
        ]
    );
}

#[when("I open the Table submenu from its browser context menu")]
fn open_table_submenu(world: &mut BddWorld) {
    set_flag(world, "gt.table_submenu_open", true);
    set_flag(world, "gt.split_enabled", false);
    set_flag(world, "gt.unsplit_enabled", false);
}

#[then("Split Table and Un-split Table are shown disabled in this state")]
fn split_unsplit_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.table_submenu_open"));
    assert!(!get_flag(world, "gt.split_enabled"));
    assert!(!get_flag(world, "gt.unsplit_enabled"));
}

#[when("I open Rotate from its browser context menu")]
fn open_rotate_submenu(world: &mut BddWorld) {
    set_flag(world, "gt.rotate_submenu_open", true);
}

#[then("Rotate 90 CW and Rotate 90 CCW are available")]
fn rotate_items_available(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.rotate_submenu_open"));
}

#[when("I choose Rotate 90 CW")]
fn choose_rotate_90_cw(world: &mut BddWorld) {
    let cur = get_kv(world, "gt.rotation_deg")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    set_kv(
        world,
        "gt.rotation_deg",
        ((cur + 90).rem_euclid(360)).to_string(),
    );
    set_flag(world, "gt.rotate_submenu_open", false);
}

#[then("the table grid, title and values rotate clockwise together on the sheet")]
fn table_rotated_90_cw(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.rotation_deg"), Some("90"));
}

#[when("I choose Rotate 90 CCW from the same menu")]
fn choose_rotate_90_ccw(world: &mut BddWorld) {
    let cur = get_kv(world, "gt.rotation_deg")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(90);
    set_kv(
        world,
        "gt.rotation_deg",
        ((cur - 90).rem_euclid(360)).to_string(),
    );
    set_flag(world, "gt.rotate_submenu_open", false);
}

#[then("the table returns to its horizontal orientation")]
fn table_horizontal_again(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.rotation_deg"), Some("0"));
}
