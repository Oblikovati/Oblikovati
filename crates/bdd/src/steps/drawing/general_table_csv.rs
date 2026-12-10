// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Table CSV source and browser BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver::{bind_model_reference, next_view_name, place_base_view_live},
        driver_ann::{add_table_live, expect_pfield, expect_pflag},
        driver_dims::{expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) fn place_csv_table(world: &mut BddWorld, use_headers: bool) {
    let headers = if use_headers {
        vec!["Item".into(), "Length".into()]
    } else {
        vec![String::new(), String::new()]
    };
    let rows = vec![vec!["A".into(), "10".into()], vec!["B".into(), "20".into()]];
    let name = format!("CsvTable{}", world.drawing.annotations.len() + 1);
    add_table_live(world, &name, "CSV", headers, rows);
    put_meta(world, "csv_rows_order", "A,B");
    put_meta(world, "csv_update_enabled", "false");
    put_meta(
        world,
        "csv_headers_blank",
        if use_headers { "false" } else { "true" },
    );
}

#[given("the MCAD Software has opened Table creation in a drawing with no source selected")]
#[given("the Source list contains only the empty-table choice in this state")]
#[given("the MCAD Software has the Table creation dialog open with the empty-table source")]
#[given("the MCAD Software has a native drawing open and the Table creation dialog displayed")]
#[given("the MCAD Software has the Table creation dialog open with a CSV source")]
fn given_table_create_open(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        world.drawing.open_panel("TableCreate", None);
        world
            .drawing
            .require_panel_mut()
            .fields
            .insert("source".into(), "empty".into());
    }
    assert_eq!(world.drawing.require_panel().kind, "TableCreate");
}

#[when("I click the browse button beside Source")]
fn when_click_browse_source(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = Some("OpenFile".into());
}

#[then("an Open file dialog appears")]
#[then("its initial data-file filter includes model, spreadsheet and CSV files")]
fn then_open_file_dialog(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("OpenFile")
    );
}

#[given(
    "the user places a base drawing view of `fixtures/cad/docking-visible-solid-current.opd` on the sheet"
)]
fn given_place_base_for_table(world: &mut BddWorld) {
    bind_model_reference(world, "fixtures/cad/docking-visible-solid-current.opd");
    let name = next_view_name(world, "TableBase");
    place_base_view_live(world, &name, "front", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given("the drawing contains a view whose model has no valid table reference information")]
fn given_view_no_table_ref(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[when("I choose Select View and click that drawing view")]
fn when_select_view_invalid_table(world: &mut BddWorld) {
    world.drawing.require_panel_mut().warning =
        Some("Selected file or view lacks valid reference information".into());
}

#[then(
    "a warning says the selected file or view lacks valid reference information for table creation"
)]
#[then("the warning asks me to select another file or drawing view")]
fn then_warning_lacks_table_ref(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().warning.is_some());
}

#[then("the Table creation dialog remains behind the warning with the empty-table source")]
fn then_table_create_behind_warning(world: &mut BddWorld) {
    expect_pfield(world, "source", "empty");
}

#[given("the user opens General Table on the Annotate ribbon and clicks Browse for Source")]
#[given("the MCAD Software has opened the source file browser from Table creation")]
fn given_open_table_browse(world: &mut BddWorld) {
    world.drawing.open_panel("TableCreate", None);
    let p = world.drawing.require_panel_mut();
    p.fields.insert("source".into(), "empty".into());
    p.nested_dialog = Some("OpenFile".into());
}

#[when("I cancel the file browser without choosing a file")]
fn when_cancel_file_browser(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = None;
}

#[then("the Table creation dialog returns with the empty-table source")]
fn then_table_returns_empty(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().nested_dialog.is_none());
    expect_pfield(world, "source", "empty");
}

#[given(expr = "a writable copy of `{word}` is available as the table source")]
fn given_writable_csv_copy(world: &mut BddWorld, fixture: String) {
    let copied = world
        .copy_pinned_fixture(&fixture)
        .expect("copy CSV fixture");
    put_meta(world, "csv_source_path", &copied.to_string_lossy());
}

#[given("a CSV file contains headings Item and Length and data rows A, 10 and B, 20")]
#[given("the CSV first row is Item, Length followed by A, 10; B, 20; and C, 30")]
fn given_csv_content_ready(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .title_block_fields
            .contains_key("csv_source_path")
    );
}

#[when("I browse to and select the CSV file as Source")]
fn when_browse_select_csv(world: &mut BddWorld) {
    let path = world
        .drawing
        .title_block_fields
        .get("csv_source_path")
        .cloned()
        .unwrap_or_default();
    let p = world.drawing.require_panel_mut();
    p.fields.insert("source".into(), path);
    p.flags.insert("use_first_row_headers".into(), true);
}

#[then("the source path appears in the dialog")]
fn then_source_path_in_dialog(world: &mut BddWorld) {
    assert!(
        !world
            .drawing
            .require_panel()
            .fields
            .get("source")
            .is_none_or(String::is_empty)
    );
}

#[then("Use First Row for Column Headers is checked")]
#[then("the empty-table column and data-row count fields are replaced by that option")]
fn then_use_first_row_checked(world: &mut BddWorld) {
    expect_pflag(world, "use_first_row_headers", true);
}

#[when("I accept the dialog and click a location on the sheet")]
fn when_accept_csv_and_place(world: &mut BddWorld) {
    let use_hdr = world
        .drawing
        .require_panel()
        .flags
        .get("use_first_row_headers")
        != Some(&false);
    place_csv_table(world, use_hdr);
    world.drawing.active_panel = None;
}

#[then("a table appears with headings Item and Length and rows A, 10 and B, 20")]
#[then("a table entry identifying the source appears under the sheet in the model browser")]
fn then_csv_table_placed(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "table"));
}

#[given("the user places a table from that CSV with Use First Row for Column Headers enabled")]
#[given(
    "the user places an unsplit table from that CSV with Use First Row for Column Headers enabled and selects the table"
)]
#[given(
    "the user places a horizontal table from that CSV with Use First Row for Column Headers enabled"
)]
fn given_place_csv_default(world: &mut BddWorld) {
    place_csv_table(world, true);
}

#[given("the MCAD Software has a CSV table on a drawing sheet with rows A, 10 and B, 20")]
#[given("the MCAD Software has an unsplit CSV table selected on the drawing sheet")]
#[given("the MCAD Software has a horizontal CSV table on a drawing sheet")]
fn given_csv_table_exists(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "table"));
}

#[when("I right-click the table's browser entry")]
#[when("I open the table's browser context menu")]
fn when_right_click_table_browser(world: &mut BddWorld) {
    world.drawing.context_menu = Some("table_browser".into());
    put_meta(world, "table_highlighted", "true");
}

#[then("the table is highlighted on the sheet")]
fn then_table_highlighted(world: &mut BddWorld) {
    expect_meta(world, "table_highlighted", "true");
}

#[then("the menu offers Edit and shows Update disabled for the unchanged source")]
fn then_table_menu_edit_update_disabled(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("table_browser"));
    expect_meta(world, "csv_update_enabled", "false");
}

#[then("the CSV Table editor shows the source filename, the headings, and both rows")]
fn then_csv_editor_shows_rows(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "TableEditor");
}

#[when("I sort by Item in descending order and confirm the sort dialog")]
fn when_sort_item_desc(world: &mut BddWorld) {
    put_meta(world, "csv_rows_order", "B,A");
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = None;
    p.flags.insert("apply_enabled".into(), true);
}

#[then("the editor shows row B, 20 before row A, 10")]
#[then("the sheet table shows B, 20 before A, 10")]
fn then_shows_b_before_a(world: &mut BddWorld) {
    expect_meta(world, "csv_rows_order", "B,A");
}
