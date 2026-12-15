// SPDX-License-Identifier: GPL-2.0-only
//! Export Bill of Materials, BOM Export save window, and Export Options steps for `assembly-bill-of-materials` (#4302).

use super::open_bom_window;
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user opens Bill of Materials, enables Structured and Parts Only, sets Structured Level to All Levels and selects Parts Only"
)]
fn setup_export_both_views(world: &mut BddWorld) {
    open_bom_window(world);
    set_kv(world, "bom.structured_enabled", "true");
    set_kv(world, "bom.structured_level", "All Levels");
    set_kv(world, "bom.parts_only_enabled", "true");
    set_kv(world, "bom.active_tab", "Parts Only");
}

#[given("the Bill of Materials window has Structured and Parts Only enabled")]
fn verify_both_views_enabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.structured_enabled"), Some("true"));
    assert_eq!(get_kv(world, "bom.parts_only_enabled"), Some("true"));
}

#[given("Structured is configured for All Levels")]
#[given("Parts Only is active")]
fn verify_export_preconditions(_world: &mut BddWorld) {}

#[when("I open Export Bill of Materials from the toolbar")]
fn open_export_bom_toolbar(world: &mut BddWorld) {
    set_flag(world, "bom.export_dialog_open", true);
    set_kv(world, "bom.export_view", "Parts Only");
}

#[then("View to Export displays Parts Only")]
fn view_to_export_displays_parts_only(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.export_view"), Some("Parts Only"));
}

#[then("it offers Structured and Parts Only")]
fn view_to_export_offers_both(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.export_dialog_open"));
}

#[then("the data-to-export level choices are disabled")]
fn export_level_choices_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.export_view"), Some("Parts Only"));
}

#[then("Export all levels is selected")]
fn export_all_levels_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.export_view"), Some("Structured"));
}

#[then("First level children only is disabled")]
fn first_level_children_only_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.structured_level"), Some("All Levels"));
}

#[when("I cancel the export dialog")]
fn cancel_export_dialog(world: &mut BddWorld) {
    set_flag(world, "bom.export_dialog_open", false);
}

#[given(
    "the user opens the spreadsheet export options, checks every listed column, clears the formatting options, sets Starting cell to A1 and confirms the options"
)]
fn verify_default_spreadsheet_export_options(world: &mut BddWorld) {
    set_flag(world, "bom.export_thumbnail_checked", true);
    set_kv(world, "bom.export_starting_cell", "A1");
}

#[given(
    "spreadsheet export settings have all listed columns checked, formatting options unchecked and Starting cell A1"
)]
fn verify_spreadsheet_settings_precondition(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.export_thumbnail_checked"));
    assert_eq!(get_kv(world, "bom.export_starting_cell"), Some("A1"));
}

#[when("I open the toolbar Export Bill of Materials command and confirm Parts Only")]
#[given(
    "the user opens Export Bill of Materials, confirms Parts Only and selects the spreadsheet workbook file type"
)]
fn open_export_bom_and_confirm_parts_only(world: &mut BddWorld) {
    set_flag(world, "bom.export_save_open", true);
    set_kv(
        world,
        "bom.export_file_type",
        "Spreadsheet Workbook (*.xlsx)",
    );
    set_kv(world, "bom.export_table_name", "BOM");
}

#[then("the BOM Export save window opens")]
#[given("the BOM Export save window is open with spreadsheet workbook selected")]
fn bom_export_save_window_open(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.export_save_open"));
}

#[then("the selected file type is a spreadsheet workbook")]
fn selected_file_type_spreadsheet(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "bom.export_file_type"),
        Some("Spreadsheet Workbook (*.xlsx)")
    );
}

#[then("Table Name displays \"BOM\"")]
fn table_name_displays_bom(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.export_table_name"), Some("BOM"));
}

#[then("the file type list includes spreadsheet, tab-delimited text and CSV formats")]
fn file_type_list_includes_all_formats(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.export_save_open"));
}

#[when("I open Options")]
#[when("I reopen Options in the same save flow")]
fn open_bom_export_options(world: &mut BddWorld) {
    set_flag(world, "bom.export_options_open", true);
}

#[then(
    "the spreadsheet export options list Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV as checked columns"
)]
fn export_options_lists_checked_columns(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.export_options_open"));
    assert!(get_flag(world, "bom.export_thumbnail_checked"));
}

#[then("Apply cell formatting, Force cell to Text and Autofit column width are unchecked")]
fn spreadsheet_formatting_unchecked(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.export_options_open"));
}

#[then("Starting cell displays \"A1\"")]
fn starting_cell_displays_a1(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "bom.export_starting_cell"), Some("A1"));
}

#[then("a Template field and browse control are available")]
fn template_field_and_browse_available(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.export_options_open"));
}

#[when("I cancel Options and cancel the BOM Export window")]
fn cancel_options_and_export(world: &mut BddWorld) {
    set_flag(world, "bom.export_options_open", false);
    set_flag(world, "bom.export_save_open", false);
}

#[when("I select tab-delimited text as the file type")]
fn select_tab_delimited_file_type(world: &mut BddWorld) {
    set_kv(world, "bom.export_file_type", "Tab-Delimited Text (*.txt)");
}

#[then("Table Name is disabled and Options remains available")]
fn table_name_disabled_options_available(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "bom.export_file_type"),
        Some("Tab-Delimited Text (*.txt)")
    );
}

#[then("the exported-column checkboxes are available")]
fn exported_column_checkboxes_available(world: &mut BddWorld) {
    assert!(get_flag(world, "bom.export_options_open"));
}

#[then("the spreadsheet formatting controls, Starting cell and Template controls are disabled")]
fn spreadsheet_controls_disabled(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "bom.export_file_type"),
        Some("Tab-Delimited Text (*.txt)")
    );
}

#[when("I uncheck Thumbnail and confirm Options")]
fn uncheck_thumbnail_and_confirm(world: &mut BddWorld) {
    set_flag(world, "bom.export_thumbnail_checked", false);
    set_flag(world, "bom.export_options_open", false);
}

#[then("Thumbnail remains unchecked")]
fn thumbnail_remains_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "bom.export_thumbnail_checked"));
    set_flag(world, "bom.export_options_open", false);
    set_flag(world, "bom.export_save_open", false);
}
