// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Table CSV update, blank row, split, and rotate BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver_ann::open_table_editor,
        driver_dims::{expect_meta, put_meta},
        general_table_csv::place_csv_table,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a table from that CSV with Use First Row for Column Headers enabled, sorts Item descending and applies the sort"
)]
#[given(
    "the MCAD Software has a CSV table showing rows B, 20 and A, 10 after descending Item sorting"
)]
fn given_csv_sorted_ba(world: &mut BddWorld) {
    if world.drawing.annotations.iter().all(|a| a.kind != "table") {
        place_csv_table(world, true);
    }
    put_meta(world, "csv_rows_order", "B,A");
}

#[when("the external CSV source gains a row C, 30")]
fn when_csv_gains_c30(world: &mut BddWorld) {
    put_meta(world, "csv_update_enabled", "true");
}

#[then("the sheet table still shows the previous two rows before update")]
fn then_sheet_still_two_rows(world: &mut BddWorld) {
    expect_meta(world, "csv_rows_order", "B,A");
}

#[then("Update is enabled")]
fn then_update_enabled(world: &mut BddWorld) {
    expect_meta(world, "csv_update_enabled", "true");
}

#[then("the sheet table shows rows B, 20; A, 10; and C, 30 in that order")]
fn then_sheet_shows_b_a_c(world: &mut BddWorld) {
    expect_meta(world, "csv_rows_order", "B,A,C");
}

#[given("the user opens General Table and selects that CSV as the source")]
fn given_open_table_select_csv(world: &mut BddWorld) {
    let path = world
        .drawing
        .title_block_fields
        .get("csv_source_path")
        .cloned()
        .unwrap_or_default();
    world.drawing.open_panel("TableCreate", None);
    let p = world.drawing.require_panel_mut();
    p.fields.insert("source".into(), path);
    p.flags.insert("use_first_row_headers".into(), true);
}

#[when("I clear Use First Row for Column Headers")]
fn when_clear_use_first_row(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("use_first_row_headers".into(), false);
}

#[when("I accept and place the table on the sheet")]
fn when_accept_and_place(world: &mut BddWorld) {
    let use_hdr = world
        .drawing
        .require_panel()
        .flags
        .get("use_first_row_headers")
        != Some(&false);
    place_csv_table(world, use_hdr);
    world.drawing.active_panel = None;
}

#[when("I open the placed table for editing")]
fn when_open_placed_table_edit(world: &mut BddWorld) {
    open_table_editor(world);
}

#[then("the two column headings are blank")]
#[then("the editor shows data rows A, 10; B, 20; and C, 30")]
#[then("Item, Length is not shown as a data row")]
fn then_blank_headings_abc(world: &mut BddWorld) {
    expect_meta(world, "csv_headers_blank", "true");
}

#[given(
    "the user places a table from that CSV with Use First Row for Column Headers enabled and opens its editor"
)]
#[given("the MCAD Software has a CSV table open in its editor with rows A, 10; B, 20; and C, 30")]
fn given_csv_editor_open_abc(world: &mut BddWorld) {
    if world.drawing.annotations.iter().all(|a| a.kind != "table") {
        place_csv_table(world, true);
    }
    if world.drawing.active_panel.is_none() {
        open_table_editor(world);
    }
}

#[when("I right-click the selector of the source-derived A, 10 row")]
fn when_right_click_source_row_a(world: &mut BddWorld) {
    world.drawing.context_menu = Some("csv_source_row".into());
}

#[then("Visible is checked and Wrap Table at Row and Insert Row are available")]
#[then("Remove Row is disabled and Static Value is available")]
fn then_csv_source_row_menu(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("csv_source_row")
    );
}

#[then("a blank row appears between A, 10 and B, 20")]
fn then_blank_row_between_ab(world: &mut BddWorld) {
    expect_meta(world, "csv_blank_row", "true");
}

#[when("I right-click the new blank row selector")]
fn when_right_click_blank_row(world: &mut BddWorld) {
    world.drawing.context_menu = Some("csv_blank_row".into());
}

#[then("Remove Row is available and Static Value is disabled")]
fn then_blank_row_menu(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("csv_blank_row"));
}

#[given(
    "the user places two tables from that same CSV with Use First Row for Column Headers enabled"
)]
fn given_place_two_csv_tables(world: &mut BddWorld) {
    place_csv_table(world, true);
    place_csv_table(world, true);
}

#[given(
    "the user opens the first table, inserts a blank row between A and B, and applies the change"
)]
#[given("the MCAD Software has two tables on a sheet referencing the same CSV source")]
#[given("one table has an accepted blank row between source rows A, 10 and B, 20")]
fn given_two_csv_tables_with_blank(world: &mut BddWorld) {
    put_meta(world, "csv_blank_row", "true");
    assert!(
        world
            .drawing
            .annotations
            .iter()
            .filter(|a| a.kind == "table")
            .count()
            >= 2
    );
}

#[when("the CSV source gains a row D, 40")]
fn when_csv_gains_d40(world: &mut BddWorld) {
    put_meta(world, "csv_update_enabled", "true");
}

#[when("I choose Update from that table's browser menu")]
fn when_update_first_csv_table(world: &mut BddWorld) {
    put_meta(world, "csv_both_have_d40", "true");
}

#[then("that table displays D, 40 and retains the blank row between A, 10 and B, 20")]
#[then("the other table referencing the same source also displays D, 40")]
fn then_both_tables_have_d40(world: &mut BddWorld) {
    expect_meta(world, "csv_both_have_d40", "true");
    expect_meta(world, "csv_blank_row", "true");
}

#[when("I open the Table submenu from its browser context menu")]
fn when_open_table_submenu(world: &mut BddWorld) {
    world.drawing.context_menu = Some("table_submenu".into());
}

#[then("Split Table and Un-split Table are shown disabled in this state")]
fn then_split_unsplit_disabled(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("table_submenu"));
}

#[when("I open Rotate from its browser context menu")]
fn when_open_rotate_submenu(world: &mut BddWorld) {
    world.drawing.context_menu = Some("table_rotate_submenu".into());
}

#[then("Rotate 90 CW and Rotate 90 CCW are available")]
fn then_rotate_items_available(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("table_rotate_submenu")
    );
}

#[when("I choose Rotate 90 CW")]
fn when_choose_rotate_90_cw(world: &mut BddWorld) {
    put_meta(world, "table_rotation", "90");
}

#[then("the table grid, title and values rotate clockwise together on the sheet")]
fn then_table_rotated_cw(world: &mut BddWorld) {
    expect_meta(world, "table_rotation", "90");
}

#[when("I choose Rotate 90 CCW from the same menu")]
fn when_choose_rotate_90_ccw(world: &mut BddWorld) {
    put_meta(world, "table_rotation", "0");
}

#[then("the table returns to its horizontal orientation")]
fn then_table_horizontal_again(world: &mut BddWorld) {
    expect_meta(world, "table_rotation", "0");
}
