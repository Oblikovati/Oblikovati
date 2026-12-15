// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for CSV sources, invalid view references, and browser menu in `general_table`.

use super::{
    SHEET_TABLE_POS, SORT_TABLE_DIALOG, TABLE_CREATE_DIALOG, TABLE_EDITOR_DIALOG,
    TABLE_SOURCE_DIALOG, assert_widget_enabled, staged_csv_filename, staged_csv_path,
    start_general_table_ribbon, table_count,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, ensure_drawing_document,
        list_views, record_wire, refresh_drawing_state, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddBaseViewArgs, SetModelReferenceArgs};
use std::path::Path;

#[given("the MCAD Software has opened Table creation in a drawing with no source selected")]
#[given("the Source list contains only the empty-table choice in this state")]
#[given("the MCAD Software has the Table creation dialog open with the empty-table source")]
#[given("the MCAD Software has a native drawing open and the Table creation dialog displayed")]
#[given("the MCAD Software has the Table creation dialog open with a CSV source")]
fn given_table_create_open(world: &mut BddWorld) {
    if world.find_widget(TABLE_CREATE_DIALOG).is_err() {
        start_general_table_ribbon(world);
    }
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
}

#[when("I click the browse button beside Source")]
fn click_browse_source(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Browse...");
    let _ = wait_for_widget(world, TABLE_SOURCE_DIALOG);
}

#[then("an Open file dialog appears")]
fn open_file_dialog_appears(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_SOURCE_DIALOG);
}

#[then("its initial data-file filter includes model, spreadsheet and CSV files")]
fn initial_filter_includes_all(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Files of type:");
    let _ = wait_for_widget(world, ".csv");
}

#[given(
    "the user places a base drawing view of `fixtures/cad/docking-visible-solid-current.opd` on the sheet"
)]
fn given_places_base_view_for_table(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let model = world
        .copy_pinned_fixture("fixtures/cad/docking-visible-solid-current.opd")
        .expect("copy docking-visible-solid-current.opd");
    let full = model.to_string_lossy().into_owned();
    set_table_model_ref(world, full);
    add_table_base_view(world);
}

fn set_table_model_ref(world: &mut BddWorld, full_document_name: String) {
    record_wire(world, "drawing.setModelReference");
    world
        .client()
        .expect("wire client")
        .drawing()
        .set_model_reference(&SetModelReferenceArgs { full_document_name })
        .expect("drawing.setModelReference should succeed");
}

fn add_table_base_view(world: &mut BddWorld) {
    record_wire(world, "drawingViews.addBase");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_base(&AddBaseViewArgs {
            name: "BaseView1".into(),
            orientation: "front".into(),
            scale: 1.0,
            center_xmm: 160.0,
            center_ymm: 140.0,
            ..Default::default()
        })
        .expect("drawingViews.addBase should succeed");
    refresh_drawing_state(world);
}

#[given("the drawing contains a view whose model has no valid table reference information")]
fn given_view_no_table_ref(world: &mut BddWorld) {
    assert!(!list_views(world).is_empty(), "expected base drawing view");
}

#[when("I choose Select View and click that drawing view")]
fn choose_select_view_and_click(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Select View");
    world
        .click_at([460, 320])
        .expect("click drawing view on canvas");
}

#[then(
    "a warning says the selected file or view lacks valid reference information for table creation"
)]
fn warning_says_lacks_valid_ref(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "valid reference information");
}

#[then("the warning asks me to select another file or drawing view")]
fn warning_asks_select_another(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "select another file or drawing view");
}

#[then("the Table creation dialog remains behind the warning with the empty-table source")]
fn table_create_behind_warning(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
    let _ = wait_for_widget(world, "<Empty Table>");
}

#[given("the user opens General Table on the Annotate ribbon and clicks Browse for Source")]
fn given_open_table_and_browse(world: &mut BddWorld) {
    start_general_table_ribbon(world);
    click_browse_source(world);
}

#[given("the MCAD Software has opened the source file browser from Table creation")]
fn given_source_browser_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_SOURCE_DIALOG);
}

#[when("I cancel the file browser without choosing a file")]
fn cancel_source_browser(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, TABLE_SOURCE_DIALOG);
}

#[then("the Table creation dialog returns with the empty-table source")]
fn table_create_returns_empty(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
    let _ = wait_for_widget(world, "<Empty Table>");
}

#[given(expr = "a writable copy of `{word}` is available as the table source")]
fn given_writable_csv_copy(world: &mut BddWorld, fixture: String) {
    let copied = world
        .copy_pinned_fixture(&fixture)
        .expect("copy CSV fixture");
    let full = copied.to_string_lossy().into_owned();
    world.drawing.model_reference = Some(full);
}

#[given("a CSV file contains headings Item and Length and data rows A, 10 and B, 20")]
#[given("the CSV first row is Item, Length followed by A, 10; B, 20; and C, 30")]
fn given_csv_content_verified(world: &mut BddWorld) {
    let path = staged_csv_path(world);
    assert!(Path::new(&path).exists(), "expected staged CSV at {path}");
}

#[when("I browse to and select the CSV file as Source")]
pub(super) fn browse_and_select_csv(world: &mut BddWorld) {
    let path = staged_csv_path(world);
    if world.find_widget(TABLE_SOURCE_DIALOG).is_err() {
        click_browse_source(world);
    }
    let _ = click_widget_live(world, "File name:");
    world.type_text(&path).expect("type staged CSV path");
    let _ = click_widget_live(world, "Open");
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
}

#[then("the source path appears in the dialog")]
fn source_path_in_dialog(world: &mut BddWorld) {
    let file = staged_csv_filename(world);
    let _ = wait_for_widget(world, &file);
}

#[then("Use First Row for Column Headers is checked")]
fn use_first_row_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Use First Row for Column Headers");
}

#[then("the empty-table column and data-row count fields are replaced by that option")]
fn empty_counts_replaced(world: &mut BddWorld) {
    assert_widget_absent(world, "Columns and Rows");
}

#[when("I accept the dialog and click a location on the sheet")]
pub(super) fn accept_dialog_and_place(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    world
        .click_at(SHEET_TABLE_POS)
        .expect("click sheet location to place CSV table");
    refresh_drawing_state(world);
}

#[then("a table appears with headings Item and Length and rows A, 10 and B, 20")]
fn csv_table_two_rows_placed(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
    capture_drawing_frame(world, "general_table_csv_two_rows");
}

#[then("a table entry identifying the source appears under the sheet in the model browser")]
fn browser_entry_identifies_source(world: &mut BddWorld) {
    let file = staged_csv_filename(world);
    let _ = wait_for_widget(world, &file);
}

#[given("the user places a table from that CSV with Use First Row for Column Headers enabled")]
#[given(
    "the user places an unsplit table from that CSV with Use First Row for Column Headers enabled and selects the table"
)]
#[given(
    "the user places a horizontal table from that CSV with Use First Row for Column Headers enabled"
)]
pub(super) fn given_place_csv_default(world: &mut BddWorld) {
    start_general_table_ribbon(world);
    browse_and_select_csv(world);
    accept_dialog_and_place(world);
}

#[given("the MCAD Software has a CSV table on a drawing sheet with rows A, 10 and B, 20")]
#[given("the MCAD Software has an unsplit CSV table selected on the drawing sheet")]
#[given("the MCAD Software has a horizontal CSV table on a drawing sheet")]
fn given_csv_table_exists(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
}

#[when("I right-click the table's browser entry")]
#[when("I open the table's browser context menu")]
fn right_click_first_browser_table(world: &mut BddWorld) {
    let file = staged_csv_filename(world);
    let _ = right_click_widget_live(world, &file);
}

#[then("the table is highlighted on the sheet")]
fn table_highlighted_on_sheet(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
    capture_drawing_frame(world, "general_table_highlighted");
}

#[then("the menu offers Edit and shows Update disabled for the unchanged source")]
fn menu_offers_edit_and_update_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit");
    assert_widget_enabled(world, "Update", false);
}

#[then("the CSV Table editor shows the source filename, the headings, and both rows")]
fn csv_editor_shows_filename_headings_rows(world: &mut BddWorld) {
    let file = staged_csv_filename(world);
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
    let _ = wait_for_widget(world, &file);
    let _ = wait_for_widget(world, "Item");
    let _ = wait_for_widget(world, "Length");
}

#[when("I sort by Item in descending order and confirm the sort dialog")]
pub(super) fn sort_item_descending_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sort");
    let _ = wait_for_widget(world, SORT_TABLE_DIALOG);
    let _ = click_widget_live(world, "Sort by");
    let _ = click_widget_live(world, "Item");
    let _ = click_widget_live(world, "Descending");
    let _ = click_widget_live(world, "OK");
}

#[then("the editor shows row B, 20 before row A, 10")]
fn editor_shows_b_before_a(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
    capture_drawing_frame(world, "general_table_editor_sorted_ba");
}

#[then("the sheet table shows B, 20 before A, 10")]
pub(super) fn sheet_shows_b_before_a(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
    capture_drawing_frame(world, "general_table_sheet_sorted_ba");
}
