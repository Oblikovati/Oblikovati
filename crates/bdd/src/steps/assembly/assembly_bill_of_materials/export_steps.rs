// SPDX-License-Identifier: GPL-2.0-only
//! Export Bill of Materials, BOM Export save window, and Export Options steps for `assembly-bill-of-materials` (#4302).

use super::{choose, enable_view, leave_dialog, open_bom_window, open_view_properties, select_tab};
use crate::{
    steps::{
        assembly::{
            assembly_constraint_dialog::type_into_widget,
            helpers::{click_widget_live, wait_for_widget},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const VIEW_DIALOG: &str = "Export Bill of Materials";
const SAVE_DIALOG: &str = "BOM Export";
const OPTIONS: &str = "BOM Export Options";
const WORKBOOK: &str = "Spreadsheet Workbook (*.xlsx)";
const TAB_TEXT: &str = "Tab-Delimited Text (*.txt)";
const FORMATTING: [&str; 3] = [
    "Apply cell formatting",
    "Force cell to Text",
    "Autofit column width",
];
pub(super) const EXPORT_COLUMNS: [&str; 9] = [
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

#[given(
    "the user opens Bill of Materials, enables Structured and Parts Only, sets Structured Level to All Levels and selects Parts Only"
)]
fn setup_export_both_views(world: &mut BddWorld) {
    open_bom_window(world);
    enable_view(world, "Structured", true);
    enable_view(world, "Parts Only", true);
    open_view_properties(world, "Structured");
    choose(world, "Level", "All Levels");
    leave_dialog(world, "Structured Properties", "OK");
    select_tab(world, "Parts Only");
}

#[given("the Bill of Materials window has Structured and Parts Only enabled")]
fn verify_both_views_enabled(world: &mut BddWorld) {
    expect::label_shown(world, "Structured");
    expect::label_shown(world, "Parts Only");
}

#[given("Structured is configured for All Levels")]
fn verify_structured_all_levels(world: &mut BddWorld) {
    open_view_properties(world, "Structured");
    expect::field_value(world, "Level", "All Levels");
    leave_dialog(world, "Structured Properties", "Cancel");
    // A right-click also selects the tab.
    select_tab(world, "Parts Only");
}

#[when("I open Export Bill of Materials from the toolbar")]
fn open_export_bom_toolbar(world: &mut BddWorld) {
    let _ = click_widget_live(world, VIEW_DIALOG);
    let _ = wait_for_widget(world, "View to Export");
}

#[then("View to Export displays Parts Only")]
fn view_to_export_displays_parts_only(world: &mut BddWorld) {
    expect::field_value(world, "View to Export", "Parts Only");
}

#[then("it offers Structured and Parts Only")]
fn view_to_export_offers_both(world: &mut BddWorld) {
    super::open_list(world, "View to Export", &["Structured", "Parts Only"]);
    super::click_row(world, "Parts Only");
}

#[then("the data-to-export level choices are disabled")]
fn export_level_choices_disabled(world: &mut BddWorld) {
    let levels = ["Export all levels", "First level children only"];
    expect::widget_enabled(world, &levels, false);
}

#[then("Export all levels is selected")]
fn export_all_levels_selected(world: &mut BddWorld) {
    expect::radio_chosen(world, "Export all levels");
}

#[then("First level children only is disabled")]
fn first_level_children_only_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["First level children only"], false);
}

#[when("I cancel the export dialog")]
fn cancel_export_dialog(world: &mut BddWorld) {
    leave_dialog(world, VIEW_DIALOG, "Cancel");
}

fn set_check(world: &mut BddWorld, name: &str, on: bool) {
    if wait_for_widget(world, name).checked != on {
        let _ = click_widget_live(world, name);
    }
    expect::widget_checked(world, &[name], on);
}

#[given(
    "the user opens the spreadsheet export options, checks every listed column, clears the formatting options, sets Starting cell to A1 and confirms the options"
)]
fn set_spreadsheet_export_options(world: &mut BddWorld) {
    open_export_bom_and_confirm_parts_only(world);
    open_bom_export_options(world);
    EXPORT_COLUMNS
        .iter()
        .for_each(|name| set_check(world, name, true));
    FORMATTING
        .iter()
        .for_each(|name| set_check(world, name, false));
    type_into_widget(world, "Starting cell", "A1");
    leave_dialog(world, OPTIONS, "OK");
    leave_dialog(world, SAVE_DIALOG, "Cancel");
}

#[given(
    "spreadsheet export settings have all listed columns checked, formatting options unchecked and Starting cell A1"
)]
fn verify_spreadsheet_settings_precondition(world: &mut BddWorld) {
    open_export_bom_and_confirm_parts_only(world);
    open_bom_export_options(world);
    export_options_lists_checked_columns(world);
    spreadsheet_formatting_unchecked(world);
    starting_cell_displays_a1(world);
    cancel_options_and_export(world);
}

#[when("I open the toolbar Export Bill of Materials command and confirm Parts Only")]
fn open_export_bom_and_confirm_parts_only(world: &mut BddWorld) {
    open_export_bom_toolbar(world);
    view_to_export_displays_parts_only(world);
    leave_dialog(world, VIEW_DIALOG, "OK");
    let _ = wait_for_widget(world, SAVE_DIALOG);
}

#[given(
    "the user opens Export Bill of Materials, confirms Parts Only and selects the spreadsheet workbook file type"
)]
fn open_export_with_workbook(world: &mut BddWorld) {
    open_export_bom_and_confirm_parts_only(world);
    choose(world, "Files of type", WORKBOOK);
}

#[then("the BOM Export save window opens")]
fn bom_export_save_window_open(world: &mut BddWorld) {
    assert!(wait_for_widget(world, SAVE_DIALOG).modal, "a save window");
    expect::text_shown(world, &["File name", "Save"]);
}

#[given("the BOM Export save window is open with spreadsheet workbook selected")]
#[then("the selected file type is a spreadsheet workbook")]
fn selected_file_type_spreadsheet(world: &mut BddWorld) {
    bom_export_save_window_open(world);
    expect::field_value(world, "Files of type", WORKBOOK);
}

#[then("Table Name displays \"BOM\"")]
fn table_name_displays_bom(world: &mut BddWorld) {
    expect::field_value(world, "Table Name", "BOM");
}

#[then("the file type list includes spreadsheet, tab-delimited text and CSV formats")]
fn file_type_list_includes_all_formats(world: &mut BddWorld) {
    let formats = [WORKBOOK, TAB_TEXT, "CSV (Comma delimited) (*.csv)"];
    super::open_list(world, "Files of type", &formats);
    super::click_row(world, WORKBOOK);
}

#[when("I open Options")]
#[when("I reopen Options in the same save flow")]
fn open_bom_export_options(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Options");
    let _ = wait_for_widget(world, OPTIONS);
}

#[then(
    "the spreadsheet export options list Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV as checked columns"
)]
fn export_options_lists_checked_columns(world: &mut BddWorld) {
    expect::widget_checked(world, &EXPORT_COLUMNS, true);
}

#[then("Apply cell formatting, Force cell to Text and Autofit column width are unchecked")]
fn spreadsheet_formatting_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &FORMATTING, false);
}

#[then("Starting cell displays \"A1\"")]
fn starting_cell_displays_a1(world: &mut BddWorld) {
    expect::field_value(world, "Starting cell", "A1");
}

#[then("a Template field and browse control are available")]
fn template_field_and_browse_available(world: &mut BddWorld) {
    expect::field_enabled(world, "Template", true);
    expect::widget_enabled(world, &["Browse..."], true);
}

#[when("I cancel Options and cancel the BOM Export window")]
fn cancel_options_and_export(world: &mut BddWorld) {
    leave_dialog(world, OPTIONS, "Cancel");
    leave_dialog(world, SAVE_DIALOG, "Cancel");
}

#[when("I select tab-delimited text as the file type")]
fn select_tab_delimited_file_type(world: &mut BddWorld) {
    choose(world, "Files of type", TAB_TEXT);
}

#[then("Table Name is disabled and Options remains available")]
fn table_name_disabled_options_available(world: &mut BddWorld) {
    expect::field_enabled(world, "Table Name", false);
    expect::widget_enabled(world, &["Options"], true);
}

#[then("the exported-column checkboxes are available")]
fn exported_column_checkboxes_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &EXPORT_COLUMNS, true);
}

#[then("the spreadsheet formatting controls, Starting cell and Template controls are disabled")]
fn spreadsheet_controls_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &FORMATTING, false);
    expect::field_enabled(world, "Starting cell", false);
    expect::field_enabled(world, "Template", false);
    expect::widget_enabled(world, &["Browse..."], false);
}

#[when("I uncheck Thumbnail and confirm Options")]
fn uncheck_thumbnail_and_confirm(world: &mut BddWorld) {
    set_check(world, "Thumbnail", false);
    leave_dialog(world, OPTIONS, "OK");
}

#[then("Thumbnail remains unchecked")]
fn thumbnail_remains_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Thumbnail"], false);
    cancel_options_and_export(world);
}
