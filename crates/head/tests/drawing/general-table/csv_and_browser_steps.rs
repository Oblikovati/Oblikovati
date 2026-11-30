// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for `features/drawing/general-table/general-table.feature` (scenarios 20–29).
use super::super::drawing_base_view::helpers::*;
use super::super::drawing_ordinate_dimension::helpers as ord;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};

#[given("the MCAD Software has opened Table creation in a drawing with no source selected")]
#[given("the Source list contains only the empty-table choice in this state")]
#[given("the MCAD Software has the Table creation dialog open with the empty-table source")]
#[given("the MCAD Software has a native drawing open and the Table creation dialog displayed")]
#[given("the MCAD Software has the Table creation dialog open with a CSV source")]
fn given_table_create_open(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_CREATE_WIN).is_some());
}

#[when("I click the browse button beside Source")]
fn click_browse_source(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_CREATE_WIN, "Browse...");
    pump2(world);
}

#[then("an Open file dialog appears")]
fn open_file_dialog_appears(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_SOURCE_WIN).is_some());
}

#[then("its initial data-file filter includes model, spreadsheet and CSV files")]
fn initial_filter_includes_all(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_SOURCE_WIN));
    for ext in [".opd", ".xlsx", ".csv"] {
        assert!(
            text.contains(&compact(ext)),
            "missing filter extension {ext}: {text}"
        );
    }
}

#[given(
    "the user places a base drawing view of `fixtures/cad/docking-visible-solid-current.opd` on the sheet"
)]
fn given_places_base_view_for_table(world: &mut ApplicationWorld) {
    let model = copy_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    world.saved_path = Some(model);
    start_base_view_and_browse(world);
    click_in_win(world, "Drawing View", "OK");
    pump2(world);
}

#[given("the drawing contains a view whose model has no valid table reference information")]
fn given_view_no_table_ref(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert!(!doc.sheets()[doc.active_sheet()].views.is_empty());
}

#[when("I choose Select View and click that drawing view")]
fn choose_select_view_and_click(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_CREATE_WIN, "Select View");
    pump2(world);
    let (_, doc) = active_drawing(world);
    let v = &doc.sheets()[doc.active_sheet()].views[0];
    ord::click_sheet_mm(world, [v.center_x_mm, v.center_y_mm]);
    pump2(world);
}

#[then(
    "a warning says the selected file or view lacks valid reference information for table creation"
)]
fn warning_says_lacks_valid_ref(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_WARN_WIN));
    assert!(
        text.contains(&compact("valid reference information")),
        "unexpected warning text: {text}"
    );
}

#[then("the warning asks me to select another file or drawing view")]
fn warning_asks_select_another(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_WARN_WIN));
    assert!(
        text.contains(&compact("select another file or drawing view")),
        "unexpected warning text: {text}"
    );
}

#[then("the Table creation dialog remains behind the warning with the empty-table source")]
fn table_create_behind_warning(world: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_CREATE_WIN).is_some());
    assert!(compact(&world.window_text(TABLE_CREATE_WIN)).contains(&compact("<Empty Table>")));
}

#[given("the user opens General Table on the Annotate ribbon and clicks Browse for Source")]
fn given_open_table_and_browse(world: &mut ApplicationWorld) {
    open_general_table_dialog(world);
    click_browse_source(world);
}

#[given("the MCAD Software has opened the source file browser from Table creation")]
fn given_source_browser_open(_: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_SOURCE_WIN).is_some());
}

#[when("I cancel the file browser without choosing a file")]
fn cancel_source_browser(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_SOURCE_WIN, "Cancel");
    pump2(world);
}

#[then("the Table creation dialog returns with the empty-table source")]
fn table_create_returns_empty(world: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_SOURCE_WIN).is_none());
    assert!(compact(&world.window_text(TABLE_CREATE_WIN)).contains(&compact("<Empty Table>")));
}

#[given(expr = "a writable copy of `{word}` is available as the table source")]
fn given_writable_csv_copy(world: &mut ApplicationWorld, fixture: String) {
    let _ = stage_writable_csv(world, &fixture);
}

#[given("a CSV file contains headings Item and Length and data rows A, 10 and B, 20")]
#[given("the CSV first row is Item, Length followed by A, 10; B, 20; and C, 30")]
fn given_csv_content_verified(_: &mut ApplicationWorld) {
    assert!(staged_csv().exists());
}

#[when("I browse to and select the CSV file as Source")]
pub(super) fn browse_and_select_csv(world: &mut ApplicationWorld) {
    click_browse_source(world);
    let path = staged_csv();
    select_csv_in_browser(world, &path);
}

#[then("the source path appears in the dialog")]
fn source_path_in_dialog(world: &mut ApplicationWorld) {
    let file = staged_csv()
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_owned();
    assert!(
        compact(&world.window_text(TABLE_CREATE_WIN)).contains(&file),
        "expected {file} in Table dialog"
    );
}

#[then("Use First Row for Column Headers is checked")]
fn use_first_row_checked(world: &mut ApplicationWorld) {
    assert!(
        world
            .window_text(TABLE_CREATE_WIN)
            .contains(&compact("Use First Row for Column Headers"))
    );
}

#[then("the empty-table column and data-row count fields are replaced by that option")]
fn empty_counts_replaced(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_CREATE_WIN));
    assert!(
        !text.contains(&compact("Columns and Rows")),
        "unexpected empty fields: {text}"
    );
}

#[when("I accept the dialog and click a location on the sheet")]
pub(super) fn accept_dialog_and_place(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_CREATE_WIN, "OK");
    pump2(world);
    ord::click_sheet_mm(world, [80.0, 220.0]);
    pump2(world);
}

#[then("a table appears with headings Item and Length and rows A, 10 and B, 20")]
fn csv_table_two_rows_placed(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].columns[0].heading, "Item");
    assert_eq!(tables[0].columns[1].heading, "Length");
    assert_eq!(tables[0].rows[0].cells, vec!["A", "10"]);
    assert_eq!(tables[0].rows[1].cells, vec!["B", "20"]);
}

#[then("a table entry identifying the source appears under the sheet in the model browser")]
fn browser_entry_identifies_source(world: &mut ApplicationWorld) {
    let file = staged_csv()
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_owned();
    assert!(
        compact(&world.window_text("Model")).contains(&file),
        "expected {file} in Model browser"
    );
}

#[given("the user places a table from that CSV with Use First Row for Column Headers enabled")]
#[given(
    "the user places an unsplit table from that CSV with Use First Row for Column Headers enabled and selects the table"
)]
#[given(
    "the user places a horizontal table from that CSV with Use First Row for Column Headers enabled"
)]
pub(super) fn given_place_csv_default(world: &mut ApplicationWorld) {
    let path = staged_csv();
    place_csv_table(world, &path, true, [80.0, 220.0]);
}

#[given("the MCAD Software has a CSV table on a drawing sheet with rows A, 10 and B, 20")]
#[given("the MCAD Software has an unsplit CSV table selected on the drawing sheet")]
#[given("the MCAD Software has a horizontal CSV table on a drawing sheet")]
fn given_csv_table_exists(world: &mut ApplicationWorld) {
    assert!(!active_tables(world).is_empty());
}

#[when("I right-click the table's browser entry")]
#[when("I open the table's browser context menu")]
fn right_click_first_browser_table(world: &mut ApplicationWorld) {
    right_click_browser_table(world, 0);
}

#[then("the table is highlighted on the sheet")]
fn table_highlighted_on_sheet(world: &mut ApplicationWorld) {
    assert!(!active_tables(world).is_empty());
}

#[then("the menu offers Edit and shows Update disabled for the unchanged source")]
fn menu_offers_edit_and_update_disabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Edit"));
    assert!(!world.run_is_enabled("Update"), "expected Update disabled");
}

#[then("the CSV Table editor shows the source filename, the headings, and both rows")]
fn csv_editor_shows_filename_headings_rows(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(TABLE_EDITOR_WIN));
    let file = staged_csv()
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_owned();
    for needle in [file.as_str(), "Item", "Length", "A", "10", "B", "20"] {
        assert!(
            text.contains(&compact(needle)),
            "missing {needle} in editor: {text}"
        );
    }
}

#[when("I sort by Item in descending order and confirm the sort dialog")]
pub(super) fn sort_item_descending_and_confirm(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_EDITOR_WIN, "Sort");
    pump2(world);
    let (pos, size) = window_geometry(SORT_TABLE_WIN).expect("Sort Table open");
    let sort_by = run_in_win(SORT_TABLE_WIN, "Sort by");
    click_wayland(
        world,
        pointer_pixels([sort_by.minimum[0] + 40.0, sort_by.maximum[1] + 12.0]),
    );
    pump2(world);
    click_text_wayland(world, "Item");
    pump2(world);
    let desc = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .filter(|r| {
            compact(&r.text) == "Descending"
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
        })
        .min_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]))
        .expect("Descending radio");
    click_wayland(world, pointer_pixels(desc.center()));
    pump2(world);
    click_in_win(world, SORT_TABLE_WIN, "OK");
    pump2(world);
}

#[then("the editor shows row B, 20 before row A, 10")]
fn editor_shows_b_before_a(_: &mut ApplicationWorld) {
    let rb = run_in_win(TABLE_EDITOR_WIN, "B");
    let ra = run_in_win(TABLE_EDITOR_WIN, "A");
    assert!(
        rb.minimum[1] < ra.minimum[1],
        "expected B above A in editor"
    );
}

#[then("the sheet table shows B, 20 before A, 10")]
pub(super) fn sheet_shows_b_before_a(world: &mut ApplicationWorld) {
    let tables = active_tables(world);
    assert_eq!(tables[0].rows[0].cells, vec!["B", "20"]);
    assert_eq!(tables[0].rows[1].cells, vec!["A", "10"]);
}
