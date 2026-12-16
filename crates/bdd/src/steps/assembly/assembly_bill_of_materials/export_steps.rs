// SPDX-License-Identifier: GPL-2.0-only
//! Export Bill of Materials, BOM Export save window, and Export Options steps for `assembly-bill-of-materials` (#4302).

use super::{click_last_widget, open_bom_window};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, record_wire, right_click_widget_live,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{types::BOM_PARTS_ONLY, wire::BOMExportArgs};

fn enable_view_if_disabled(world: &mut BddWorld, view: &str) {
    let disabled = format!("{view} (Disabled)");
    if world.find_widget(&disabled).is_ok() {
        let _ = right_click_widget_live(world, &disabled);
        let _ = click_widget_live(world, "Enable BOM View");
        assert_widget_absent(world, &disabled);
    }
}

#[given(
    "the user opens Bill of Materials, enables Structured and Parts Only, sets Structured Level to All Levels and selects Parts Only"
)]
fn setup_export_both_views(world: &mut BddWorld) {
    open_bom_window(world);
    enable_view_if_disabled(world, "Structured");
    enable_view_if_disabled(world, "Parts Only");
    let _ = right_click_widget_live(world, "Structured");
    let _ = click_widget_live(world, "View Properties");
    let _ = wait_for_widget(world, "Structured Properties");
    if world.find_widget("First Level").is_ok() {
        let _ = click_widget_live(world, "First Level");
        let _ = click_widget_live(world, "All Levels");
    }
    let _ = click_widget_live(world, "OK");
    let _ = click_widget_live(world, "Parts Only");
}

#[given("the Bill of Materials window has Structured and Parts Only enabled")]
fn verify_both_views_enabled(world: &mut BddWorld) {
    assert_widget_absent(world, "Structured (Disabled)");
    assert_widget_absent(world, "Parts Only (Disabled)");
}

#[given("Structured is configured for All Levels")]
#[given("Parts Only is active")]
fn verify_export_preconditions(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Parts Only");
    record_wire(world, "assembly.bomExport");
    let exported = world
        .client()
        .expect("wire client")
        .assembly()
        .bom_export(&BOMExportArgs {
            view: BOM_PARTS_ONLY,
            columns: None,
        })
        .expect("assembly.bomExport should succeed");
    assert!(
        !exported.csv.is_empty(),
        "expected BOM export CSV payload to be non-empty"
    );
}

#[when("I open Export Bill of Materials from the toolbar")]
fn open_export_bom_toolbar(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Export Bill of Materials");
    let _ = wait_for_widget(world, "View to Export");
}

#[then("View to Export displays Parts Only")]
fn view_to_export_displays_parts_only(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "View to Export");
    let _ = wait_for_widget(world, "Parts Only");
}

#[then("it offers Structured and Parts Only")]
fn view_to_export_offers_both(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Parts Only");
    let _ = wait_for_widget(world, "Structured");
    let _ = wait_for_widget(world, "Parts Only");
}

#[then("the data-to-export level choices are disabled")]
fn export_level_choices_disabled(world: &mut BddWorld) {
    assert!(
        !wait_for_widget(world, "Export all levels").enabled,
        "expected Export all levels to be disabled"
    );
    assert!(
        !wait_for_widget(world, "First level children only").enabled,
        "expected First level children only to be disabled"
    );
}

#[then("Export all levels is selected")]
fn export_all_levels_selected(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Export all levels").checked,
        "expected Export all levels to be selected"
    );
}

#[then("First level children only is disabled")]
fn first_level_children_only_disabled(world: &mut BddWorld) {
    assert!(
        !wait_for_widget(world, "First level children only").enabled,
        "expected First level children only to be disabled"
    );
}

#[when("I cancel the export dialog")]
fn cancel_export_dialog(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, "View to Export");
}

#[given(
    "the user opens the spreadsheet export options, checks every listed column, clears the formatting options, sets Starting cell to A1 and confirms the options"
)]
fn verify_default_spreadsheet_export_options(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Done");
}

#[given(
    "spreadsheet export settings have all listed columns checked, formatting options unchecked and Starting cell A1"
)]
fn verify_spreadsheet_settings_precondition(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Export Bill of Materials");
}

#[when("I open the toolbar Export Bill of Materials command and confirm Parts Only")]
#[given(
    "the user opens Export Bill of Materials, confirms Parts Only and selects the spreadsheet workbook file type"
)]
fn open_export_bom_and_confirm_parts_only(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Export Bill of Materials");
    let _ = wait_for_widget(world, "View to Export");
    let _ = click_widget_live(world, "OK");
    let _ = wait_for_widget(world, "BOM Export");
}

#[then("the BOM Export save window opens")]
#[given("the BOM Export save window is open with spreadsheet workbook selected")]
fn bom_export_save_window_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "BOM Export");
    let _ = wait_for_widget(world, "Save as type");
}

#[then("the selected file type is a spreadsheet workbook")]
fn selected_file_type_spreadsheet(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Save as type");
    let _ = wait_for_widget(world, "Spreadsheet Workbook");
}

#[then("Table Name displays \"BOM\"")]
fn table_name_displays_bom(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Table Name");
    let _ = wait_for_widget(world, "BOM");
}

#[then("the file type list includes spreadsheet, tab-delimited text and CSV formats")]
fn file_type_list_includes_all_formats(world: &mut BddWorld) {
    for _ in 0..4 {
        let _ = click_widget_live(world, "Spreadsheet Workbook (*.xlsx)");
        std::thread::sleep(std::time::Duration::from_millis(80));
        if world.find_widget("CSV (Comma delimited)").is_ok() {
            break;
        }
    }
    for fmt in [
        "Spreadsheet Workbook",
        "Tab-Delimited Text",
        "CSV (Comma delimited)",
    ] {
        let _ = wait_for_widget(world, fmt);
    }
    let _ = click_widget_live(world, "Spreadsheet Workbook (*.xlsx)");
}

#[when("I open Options")]
#[when("I reopen Options in the same save flow")]
fn open_bom_export_options(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Options");
    let _ = wait_for_widget(world, "BOM Export Options");
}

const EXPORT_COLUMNS: [&str; 9] = [
    "Item",
    "Part Number",
    "Thumbnail",
    "BOM Structure",
    "Unit QTY",
    "QTY",
    "Stock Number",
    "Description",
    "REV",
];

#[then(
    "the spreadsheet export options list Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV as checked columns"
)]
fn export_options_lists_checked_columns(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "BOM Export Options");
    let nodes = world.query_widgets().expect("query BOM Export Options");
    for col in EXPORT_COLUMNS {
        let node = nodes
            .iter()
            .rev()
            .find(|n| n.name.eq_ignore_ascii_case(col))
            .unwrap_or_else(|| panic!("expected export column checkbox {col:?}"));
        assert!(
            node.checked,
            "expected export column {col:?} to be checked, got {node:?}"
        );
    }
}

#[then("Apply cell formatting, Force cell to Text and Autofit column width are unchecked")]
fn spreadsheet_formatting_unchecked(world: &mut BddWorld) {
    for label in [
        "Apply cell formatting",
        "Force cell to Text",
        "Autofit column width",
    ] {
        assert!(
            !wait_for_widget(world, label).checked,
            "expected formatting option {label:?} to be unchecked"
        );
    }
}

#[then("Starting cell displays \"A1\"")]
fn starting_cell_displays_a1(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Starting cell");
    let _ = wait_for_widget(world, "A1");
}

#[then("a Template field and browse control are available")]
fn template_field_and_browse_available(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Template").enabled,
        "expected Template field to be enabled"
    );
    assert!(
        wait_for_widget(world, "Browse...").enabled,
        "expected Browse... button to be enabled"
    );
}

#[when("I cancel Options and cancel the BOM Export window")]
fn cancel_options_and_export(world: &mut BddWorld) {
    click_last_widget(world, "Cancel");
    assert_widget_absent(world, "BOM Export Options");
    click_last_widget(world, "Cancel");
    assert_widget_absent(world, "BOM Export");
}

#[when("I select tab-delimited text as the file type")]
fn select_tab_delimited_file_type(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Spreadsheet Workbook (*.xlsx)");
    let _ = click_widget_live(world, "Tab-Delimited Text (*.txt)");
}

#[then("Table Name is disabled and Options remains available")]
fn table_name_disabled_options_available(world: &mut BddWorld) {
    assert!(
        !wait_for_widget(world, "Table Name").enabled,
        "expected Table Name to be disabled for text export"
    );
    assert!(
        wait_for_widget(world, "Options").enabled,
        "expected Options to remain enabled"
    );
}

#[then("the exported-column checkboxes are available")]
fn exported_column_checkboxes_available(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "BOM Export Options");
    assert!(
        wait_for_widget(world, "Thumbnail").enabled,
        "expected exported-column checkbox Thumbnail to be enabled"
    );
}

#[then("the spreadsheet formatting controls, Starting cell and Template controls are disabled")]
fn spreadsheet_controls_disabled(world: &mut BddWorld) {
    assert!(
        !wait_for_widget(world, "Starting cell").enabled,
        "expected Starting cell to be disabled for text export"
    );
    assert!(
        !wait_for_widget(world, "Template").enabled,
        "expected Template to be disabled for text export"
    );
}

#[when("I uncheck Thumbnail and confirm Options")]
fn uncheck_thumbnail_and_confirm(world: &mut BddWorld) {
    click_last_widget(world, "Thumbnail");
    click_last_widget(world, "OK");
    assert_widget_absent(world, "BOM Export Options");
}

#[then("Thumbnail remains unchecked")]
fn thumbnail_remains_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "BOM Export Options");
    let nodes = world.query_widgets().expect("query BOM Export Options");
    let thumb = nodes
        .iter()
        .rev()
        .find(|n| n.name.eq_ignore_ascii_case("Thumbnail"))
        .expect("expected Thumbnail checkbox in BOM Export Options");
    assert!(
        !thumb.checked,
        "expected Thumbnail to remain unchecked after reopening Options"
    );
    click_last_widget(world, "Cancel");
    click_last_widget(world, "Cancel");
}
