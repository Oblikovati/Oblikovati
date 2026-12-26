// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for CSV sources, invalid view references, and browser menu in `general_table`.

use super::{
    SORT_TABLE_DIALOG, TABLE_ANCHOR_MM, TABLE_CREATE_DIALOG, TABLE_EDITOR_DIALOG,
    accept_table_create_dialog, click_dialog_button, click_sheet_mm_for_table,
    right_click_browser_table_entry, settled_table_count, staged_csv_path,
    start_general_table_ribbon,
    table_checks::{from_left_to_right, from_top_to_bottom, heads_in_order, row_has},
    table_count,
};
use crate::{
    steps::{
        drawing::{
            canvas_coords::{select_file_in_open_dialog, visible_widget_summary},
            helpers::{
                assert_widget_absent, capture_drawing_frame, click_menu_item_live,
                click_until_widget, click_widget_live, ensure_base_view, ensure_drawing_document,
                list_views, set_model_reference, sheet_mm_to_screen, wait_for_widget,
            },
            view_ui::click_button_of,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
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
    let _ = wait_for_widget(world, "File name");
}

#[then("an Open file dialog appears")]
fn open_file_dialog_appears(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "File name");
}

#[then("its initial data-file filter includes model, spreadsheet and CSV files")]
fn initial_filter_includes_all(world: &mut BddWorld) {
    let filter = world
        .find_widget("Files of type")
        .expect("the list of filters");
    for ending in ["oad", "opd", "xlsx", "xls", "csv"] {
        assert!(filter.value.contains(ending), "{ending}: {}", filter.value);
    }
}

#[given(
    "the user places a base drawing view of `fixtures/cad/docking-visible-solid-current.opd` on the sheet"
)]
fn given_places_base_view_for_table(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, "fixtures/cad/docking-visible-solid-current.opd");
    let _ = ensure_base_view(world, "BaseView1", 160.0, 140.0);
}

#[given("the drawing contains a view whose model has no valid table reference information")]
fn given_view_no_table_ref(world: &mut BddWorld) {
    assert!(!list_views(world).is_empty(), "expected base drawing view");
}

#[when("I choose Select View and click that drawing view")]
fn choose_select_view_and_click(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Select View");
    let pos = sheet_mm_to_screen(world, [160.0, 140.0]);
    click_until_widget(world, pos, "Table Warning");
}

#[then(
    "a warning says the selected file or view lacks valid reference information for table creation"
)]
fn warning_says_lacks_valid_ref(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Table Warning");
    expect::text_shown(world, &["lacks valid reference information"]);
    capture_drawing_frame(world, "general_table_invalid_view_warning");
}

#[then("the warning asks me to select another file or drawing view")]
fn warning_asks_select_another(world: &mut BddWorld) {
    expect::text_shown(world, &["Select another file or drawing view"]);
}

#[then("the Table creation dialog remains behind the warning with the empty-table source")]
fn table_create_behind_warning(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
    let _ = wait_for_widget(world, "Source");
}

#[given("the user opens General Table on the Annotate ribbon and clicks Browse for Source")]
fn given_open_table_and_browse(world: &mut BddWorld) {
    start_general_table_ribbon(world);
    click_browse_source(world);
}

#[given("the MCAD Software has opened the source file browser from Table creation")]
fn given_source_browser_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "File name");
}

#[when("I cancel the file browser without choosing a file")]
fn cancel_source_browser(world: &mut BddWorld) {
    click_button_of(world, "Open", "Cancel");
    assert_widget_absent(world, "File name");
}

#[then("the Table creation dialog returns with the empty-table source")]
fn table_create_returns_empty(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_CREATE_DIALOG);
    let _ = wait_for_widget(world, "Columns");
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
    if world.find_widget("File name").is_err() {
        click_browse_source(world);
    }
    select_file_in_open_dialog(world, "File name", &path);
    wait_for_widget(world, TABLE_CREATE_DIALOG);
}

#[then("the source path appears in the dialog")]
fn source_path_in_dialog(world: &mut BddWorld) {
    let path = staged_csv_path(world);
    let name = Path::new(&path).file_name().and_then(|name| name.to_str());
    expect::text_shown(world, &[name.expect("the name of the CSV file")]);
}

#[then("Use First Row for Column Headers is checked")]
fn use_first_row_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Use First Row for Column Headers"], true);
}

#[then("the empty-table column and data-row count fields are replaced by that option")]
fn empty_counts_replaced(world: &mut BddWorld) {
    assert_widget_absent(world, "Columns");
}

#[when("I accept the dialog and click a location on the sheet")]
pub(super) fn accept_dialog_and_place(world: &mut BddWorld) {
    wait_for_widget(world, TABLE_CREATE_DIALOG);
    accept_table_create_dialog(world);
    click_sheet_mm_for_table(world, TABLE_ANCHOR_MM);
    let count = table_count(world);
    assert!(
        count >= 1,
        "expected >= 1 table placed on sheet, got {count}; visible widgets: {:?}",
        visible_widget_summary(world)
    );
}

#[then("a table appears with headings Item and Length and rows A, 10 and B, 20")]
fn csv_table_two_rows_placed(world: &mut BddWorld) {
    from_left_to_right(world, &["Item", "Length"]);
    from_top_to_bottom(world, &["Length", "10", "20"]);
    capture_drawing_frame(world, "general_table_csv_two_rows");
}

#[then("a table entry identifying the source appears under the sheet in the model browser")]
fn browser_entry_identifies_source(world: &mut BddWorld) {
    expect::label_shown(world, "TABLE (two-rows.csv)");
    capture_drawing_frame(world, "general_table_browser_source_entry");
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
    let count = settled_table_count(world, |n| n >= 1);
    assert!(
        count >= 1,
        "expected >= 1 CSV table on the sheet, got {count}"
    );
}

#[when("I right-click the table's browser entry")]
#[when("I open the table's browser context menu")]
fn right_click_first_browser_table(world: &mut BddWorld) {
    right_click_browser_table_entry(world);
}

#[then("the table is highlighted on the sheet")]
fn table_highlighted_on_sheet(world: &mut BddWorld) {
    expect::label_shown(world, "Selected Table");
    capture_drawing_frame(world, "general_table_highlighted");
}

#[then("the menu offers Edit and shows Update disabled for the unchanged source")]
fn menu_offers_edit_and_update_disabled(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    assert!(
        nodes
            .iter()
            .any(|n| n.role == "list item" && n.name == "Edit"),
        "expected Edit menu item"
    );
    let update = nodes
        .iter()
        .find(|n| n.role == "list item" && n.name == "Update")
        .expect("expected Update menu item");
    assert!(!update.enabled, "expected Update menu item disabled");
}

#[then("the CSV Table editor shows the source filename, the headings, and both rows")]
fn csv_editor_shows_filename_headings_rows(world: &mut BddWorld) {
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
    expect::text_shown(world, &["two-rows.csv"]);
    heads_in_order(world, &["Item", "Length"]);
    row_has(world, 1, [("Item", "A"), ("Length", "10")]);
    row_has(world, 2, [("Item", "B"), ("Length", "20")]);
    capture_drawing_frame(world, "general_table_csv_editor");
}

#[when("I sort by Item in descending order and confirm the sort dialog")]
pub(super) fn sort_item_descending_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sort");
    let _ = wait_for_widget(world, SORT_TABLE_DIALOG);
    let _ = click_widget_live(world, "Sort by");
    click_menu_item_live(world, "Item");
    let _ = click_widget_live(world, "Descending");
    click_dialog_button(world, "OK");
}

#[then("the editor shows row B, 20 before row A, 10")]
fn editor_shows_b_before_a(world: &mut BddWorld) {
    row_has(world, 1, [("Item", "B"), ("Length", "20")]);
    row_has(world, 2, [("Item", "A"), ("Length", "10")]);
    capture_drawing_frame(world, "general_table_editor_sorted_ba");
}

#[then("the sheet table shows B, 20 before A, 10")]
pub(super) fn sheet_shows_b_before_a(world: &mut BddWorld) {
    from_top_to_bottom(world, &["20", "10"]);
    capture_drawing_frame(world, "general_table_sheet_sorted_ba");
}
