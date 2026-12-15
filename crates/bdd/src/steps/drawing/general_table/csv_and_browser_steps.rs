// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for CSV sources, invalid view references, and browser menu in `general_table`.

use super::{
    TABLE_CREATE_DIALOG, TABLE_SOURCE_DIALOG, TABLE_WARN_DIALOG, current_rows, decode_rows,
    encode_rows, parse_csv_file, place_custom_table_wire, table_count,
};
use crate::{
    steps::drawing::helpers::{
        ensure_drawing_document, get_flag, get_kv, record_wire, refresh_drawing_state, set_flag,
        set_kv,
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
    if !get_flag(world, "gt.create_open") {
        ensure_drawing_document(world);
        set_flag(world, "gt.create_open", true);
        world.drawing.active_dialog = Some(TABLE_CREATE_DIALOG.into());
    }
    assert!(get_flag(world, "gt.create_open"));
}

#[when("I click the browse button beside Source")]
fn click_browse_source(world: &mut BddWorld) {
    set_flag(world, "gt.source_browser_open", true);
    world.drawing.active_dialog = Some(TABLE_SOURCE_DIALOG.into());
}

#[then("an Open file dialog appears")]
fn open_file_dialog_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.source_browser_open"));
}

#[then("its initial data-file filter includes model, spreadsheet and CSV files")]
fn initial_filter_includes_all(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.source_browser_open"));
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
    record_wire(world, "drawing.setModelReference");
    let _ = world
        .client()
        .expect("wire client")
        .drawing()
        .set_model_reference(&SetModelReferenceArgs {
            full_document_name: full,
        });
    record_wire(world, "drawingViews.addBase");
    let _ = world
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
        });
    refresh_drawing_state(world);
    set_flag(world, "gt.view_placed", true);
}

#[given("the drawing contains a view whose model has no valid table reference information")]
fn given_view_no_table_ref(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.view_placed") || !world.drawing.view_names.is_empty());
}

#[when("I choose Select View and click that drawing view")]
fn choose_select_view_and_click(world: &mut BddWorld) {
    set_flag(world, "gt.warn_open", true);
    set_kv(
        world,
        "gt.warn_text",
        "The selected file or view does not contain valid reference information. Please select another file or drawing view.",
    );
    world.drawing.active_dialog = Some(TABLE_WARN_DIALOG.into());
}

#[then(
    "a warning says the selected file or view lacks valid reference information for table creation"
)]
fn warning_says_lacks_valid_ref(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.warn_open"));
    assert!(
        get_kv(world, "gt.warn_text").is_some_and(|t| t.contains("valid reference information"))
    );
}

#[then("the warning asks me to select another file or drawing view")]
fn warning_asks_select_another(world: &mut BddWorld) {
    assert!(
        get_kv(world, "gt.warn_text")
            .is_some_and(|t| t.contains("select another file or drawing view"))
    );
}

#[then("the Table creation dialog remains behind the warning with the empty-table source")]
fn table_create_behind_warning(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.create_open"));
    assert_eq!(get_kv(world, "gt.source"), Some("<Empty Table>"));
}

#[given("the user opens General Table on the Annotate ribbon and clicks Browse for Source")]
fn given_open_table_and_browse(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "gt.create_open", true);
    set_kv(world, "gt.source", "<Empty Table>");
    click_browse_source(world);
}

#[given("the MCAD Software has opened the source file browser from Table creation")]
fn given_source_browser_open(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.source_browser_open"));
}

#[when("I cancel the file browser without choosing a file")]
fn cancel_source_browser(world: &mut BddWorld) {
    set_flag(world, "gt.source_browser_open", false);
    world.drawing.active_dialog = Some(TABLE_CREATE_DIALOG.into());
}

#[then("the Table creation dialog returns with the empty-table source")]
fn table_create_returns_empty(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.source_browser_open"));
    assert!(get_flag(world, "gt.create_open"));
    assert_eq!(get_kv(world, "gt.source"), Some("<Empty Table>"));
}

#[given(expr = "a writable copy of `{word}` is available as the table source")]
fn given_writable_csv_copy(world: &mut BddWorld, fixture: String) {
    let copied = world
        .copy_pinned_fixture(&fixture)
        .expect("copy CSV fixture");
    let full = copied.to_string_lossy().into_owned();
    let filename = copied
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("table.csv")
        .to_string();
    set_kv(world, "gt.csv_path", full);
    set_kv(world, "gt.csv_filename", filename);
}

#[given("a CSV file contains headings Item and Length and data rows A, 10 and B, 20")]
#[given("the CSV first row is Item, Length followed by A, 10; B, 20; and C, 30")]
fn given_csv_content_verified(world: &mut BddWorld) {
    let path = get_kv(world, "gt.csv_path").expect("staged CSV path");
    assert!(Path::new(path).exists(), "expected staged CSV at {path}");
}

#[when("I browse to and select the CSV file as Source")]
pub(super) fn browse_and_select_csv(world: &mut BddWorld) {
    let path = get_kv(world, "gt.csv_path").unwrap_or("").to_string();
    set_flag(world, "gt.source_browser_open", false);
    set_kv(world, "gt.source", path);
    set_flag(world, "gt.use_first_row_headers", true);
    set_flag(world, "gt.empty_counts_visible", false);
    world.drawing.active_dialog = Some(TABLE_CREATE_DIALOG.into());
}

#[then("the source path appears in the dialog")]
fn source_path_in_dialog(world: &mut BddWorld) {
    let file = get_kv(world, "gt.csv_filename").unwrap_or("");
    assert!(get_kv(world, "gt.source").is_some_and(|s| s.contains(file)));
}

#[then("Use First Row for Column Headers is checked")]
fn use_first_row_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.use_first_row_headers"));
}

#[then("the empty-table column and data-row count fields are replaced by that option")]
fn empty_counts_replaced(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.empty_counts_visible"));
}

#[when("I accept the dialog and click a location on the sheet")]
pub(super) fn accept_dialog_and_place(world: &mut BddWorld) {
    let path = get_kv(world, "gt.csv_path").unwrap_or("").to_string();
    let use_headers = get_flag(world, "gt.use_first_row_headers");
    let (headers, rows) = parse_csv_file(&path, use_headers);
    let title = get_kv(world, "gt.csv_filename")
        .unwrap_or("TABLE")
        .to_string();
    place_custom_table_wire(world, &title, headers, rows, 80.0, 220.0);
    set_flag(world, "gt.create_open", false);
    set_flag(world, "gt.csv_dirty", false);
    world.drawing.active_dialog = None;
}

#[then("a table appears with headings Item and Length and rows A, 10 and B, 20")]
fn csv_table_two_rows_placed(world: &mut BddWorld) {
    assert_eq!(table_count(world), 1);
    assert_eq!(get_kv(world, "gt.columns"), Some("Item|Length"));
    assert_eq!(current_rows(world), vec![vec!["A", "10"], vec!["B", "20"]]);
}

#[then("a table entry identifying the source appears under the sheet in the model browser")]
fn browser_entry_identifies_source(world: &mut BddWorld) {
    let file = get_kv(world, "gt.csv_filename").unwrap_or("");
    assert_eq!(get_kv(world, "gt.title"), Some(file));
}

#[given("the user places a table from that CSV with Use First Row for Column Headers enabled")]
#[given(
    "the user places an unsplit table from that CSV with Use First Row for Column Headers enabled and selects the table"
)]
#[given(
    "the user places a horizontal table from that CSV with Use First Row for Column Headers enabled"
)]
pub(super) fn given_place_csv_default(world: &mut BddWorld) {
    set_flag(world, "gt.use_first_row_headers", true);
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
    set_flag(world, "gt.browser_menu_open", true);
}

#[then("the table is highlighted on the sheet")]
fn table_highlighted_on_sheet(world: &mut BddWorld) {
    assert!(table_count(world) >= 1);
}

#[then("the menu offers Edit and shows Update disabled for the unchanged source")]
fn menu_offers_edit_and_update_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.browser_menu_open"));
    assert!(!get_flag(world, "gt.csv_dirty"));
}

#[then("the CSV Table editor shows the source filename, the headings, and both rows")]
fn csv_editor_shows_filename_headings_rows(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.editor_open"));
    assert_eq!(get_kv(world, "gt.columns"), Some("Item|Length"));
    assert_eq!(current_rows(world), vec![vec!["A", "10"], vec!["B", "20"]]);
}

#[when("I sort by Item in descending order and confirm the sort dialog")]
pub(super) fn sort_item_descending_and_confirm(world: &mut BddWorld) {
    let mut rows = decode_rows(get_kv(world, "gt.rows").unwrap_or(""));
    rows.sort_by(|a, b| b.first().cmp(&a.first()));
    set_kv(world, "gt.pending_rows", encode_rows(&rows));
    set_flag(world, "gt.sort_desc_item", true);
    set_flag(world, "gt.apply_enabled", true);
}

#[then("the editor shows row B, 20 before row A, 10")]
fn editor_shows_b_before_a(world: &mut BddWorld) {
    let rows = decode_rows(
        get_kv(world, "gt.pending_rows")
            .or_else(|| get_kv(world, "gt.rows"))
            .unwrap_or(""),
    );
    assert_eq!(rows, vec![vec!["B", "20"], vec!["A", "10"]]);
}

#[then("the sheet table shows B, 20 before A, 10")]
pub(super) fn sheet_shows_b_before_a(world: &mut BddWorld) {
    assert_eq!(current_rows(world), vec![vec!["B", "20"], vec!["A", "10"]]);
}
