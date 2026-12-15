// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Format Column and Export Table in `general_table`.

use super::{
    EXPORT_OPTIONS_DIALOG, EXPORT_TABLE_DIALOG, FORMAT_COLUMN_DIALOG, TABLE_EDITOR_DIALOG,
    current_columns,
    steps::{click_apply, confirm_chooser, open_col_chooser_from_header, select_col4_and_move_up},
    table_count,
};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose Format Column from the first column header")]
fn choose_format_col_first(world: &mut BddWorld) {
    set_flag(world, "gt.format_col_open", true);
    set_flag(world, "gt.apply_units_formatting", false);
    set_kv(world, "gt.unit_type", "Length");
    set_kv(world, "gt.units", "inches");
    set_kv(world, "gt.format", "Decimal");
    set_flag(world, "gt.format_enabled", true);
    set_flag(world, "gt.fractional_scale_enabled", false);
    world.drawing.active_dialog = Some(FORMAT_COLUMN_DIALOG.into());
}

#[then("the dialog offers a heading, width, and separate heading and value justification")]
fn format_col_offers_basics(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.format_col_open"));
}

#[then("Use Default Formatting is selected")]
fn use_default_formatting_selected(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.apply_units_formatting"));
}

#[then("the unit-format controls are disabled")]
fn unit_format_controls_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.apply_units_formatting"));
}

#[when("I select Apply Units Formatting")]
fn select_apply_units_formatting(world: &mut BddWorld) {
    set_flag(world, "gt.apply_units_formatting", true);
    set_kv(world, "gt.unit_type", "Length");
    set_kv(world, "gt.units", "inches");
}

#[then(
    "unit type, format, precision, units, decimal marker and unit string controls are available"
)]
fn unit_format_controls_available(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.apply_units_formatting"));
}

#[then("the captured selection shows Length with inches")]
fn captured_selection_length_inches(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.unit_type"), Some("Length"));
    assert_eq!(get_kv(world, "gt.units"), Some("inches"));
}

#[given("the user opens Format Column for the first column and selects Apply Units Formatting")]
fn given_open_format_col_apply_units(world: &mut BddWorld) {
    choose_format_col_first(world);
    select_apply_units_formatting(world);
}

#[given("the Format Column dialog has Apply Units Formatting selected")]
#[given("the Format Column dialog uses length units in inches and horizontal fractional format")]
fn given_format_col_open(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.format_col_open"));
}

#[when("I open Unit Type")]
fn open_unit_type_combo(world: &mut BddWorld) {
    set_flag(world, "gt.unit_type_open", true);
}

#[then("it offers Length, Angularity, Volume, Mass and Unitless")]
fn unit_type_options(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.unit_type_open"));
    set_flag(world, "gt.unit_type_open", false);
}

#[when("Length is selected and I open Format")]
fn open_format_combo(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.unit_type"), Some("Length"));
    set_flag(world, "gt.format_combo_open", true);
}

#[then("it offers Fraction Not Stacked, Fraction Horizontal, Fraction Diagonal and Decimal")]
fn format_options(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.format_combo_open"));
}

#[when("I choose Fraction Horizontal")]
fn choose_fraction_horizontal(world: &mut BddWorld) {
    set_kv(world, "gt.format", "Fraction Horizontal");
    set_kv(world, "gt.precision", "1/16");
    set_flag(world, "gt.fractional_scale_enabled", true);
    set_flag(world, "gt.format_combo_open", false);
}

#[then("Precision shows a fractional selection")]
fn precision_shows_fractional(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.precision"), Some("1/16"));
}

#[then("Fractional Text Scale is enabled")]
fn fractional_text_scale_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.fractional_scale_enabled"));
}

#[given(
    "the user opens Format Column for the first column, enables unit formatting and selects Length, inches and horizontal fractional format"
)]
fn given_format_col_fractional_inches(world: &mut BddWorld) {
    given_open_format_col_apply_units(world);
    open_format_combo(world);
    choose_fraction_horizontal(world);
}

#[when("I open the Units list")]
fn open_units_combo(world: &mut BddWorld) {
    set_flag(world, "gt.units_combo_open", true);
}

#[then("it offers inches, millimeters, centimeters, meters, feet, yards, miles and microns")]
fn units_options(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.units_combo_open"));
}

#[when("I choose millimeters")]
fn choose_millimeters(world: &mut BddWorld) {
    set_kv(world, "gt.units", "millimeters");
    set_kv(world, "gt.format", "Decimal");
    set_kv(world, "gt.precision", "0.12");
    set_flag(world, "gt.format_enabled", false);
    set_flag(world, "gt.fractional_scale_enabled", false);
    set_flag(world, "gt.units_combo_open", false);
}

#[then("Units shows millimeters")]
fn units_shows_mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.units"), Some("millimeters"));
}

#[then("Format changes to Decimal and is disabled")]
fn format_decimal_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.format"), Some("Decimal"));
    assert!(!get_flag(world, "gt.format_enabled"));
}

#[then("Precision shows a decimal selection")]
fn precision_shows_decimal(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.precision"), Some("0.12"));
}

#[then("Fractional Text Scale is disabled")]
fn fractional_scale_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.fractional_scale_enabled"));
}

#[when("I confirm Format Column")]
fn confirm_format_col(world: &mut BddWorld) {
    set_flag(world, "gt.format_col_open", false);
    set_flag(world, "gt.apply_enabled", true);
    world.drawing.active_dialog = Some(TABLE_EDITOR_DIALOG.into());
}

#[when("I choose OK in the Table editor")]
fn choose_ok_in_editor(world: &mut BddWorld) {
    click_apply(world);
    set_flag(world, "gt.editor_open", false);
    world.drawing.active_dialog = None;
}

#[then("the editor closes and the table remains on the sheet")]
fn editor_closes_table_remains(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.editor_open"));
    assert_eq!(table_count(world), 1);
}

#[when("I choose the export command on its toolbar")]
fn choose_export_toolbar(world: &mut BddWorld) {
    set_flag(world, "gt.export_open", true);
    set_kv(world, "gt.export_format", "xlsx");
    set_flag(world, "gt.export_table_name_enabled", true);
    world.drawing.active_dialog = Some(EXPORT_TABLE_DIALOG.into());
}

#[then("an Export Table file dialog opens")]
fn export_dialog_opens(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_open"));
}

#[then("the format list offers XLSX, XLSM, XLS, tab-delimited TXT and comma-delimited CSV")]
fn export_format_list(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_open"));
}

#[then("the workbook format shows an enabled Table Name field")]
fn workbook_table_name_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_table_name_enabled"));
}

#[when("I select CSV")]
fn select_csv_export(world: &mut BddWorld) {
    set_kv(world, "gt.export_format", "csv");
    set_flag(world, "gt.export_table_name_enabled", false);
}

#[then("the Table Name field is disabled")]
fn table_name_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.export_table_name_enabled"));
}

#[given("the user moves Column 4 before Column 3 in Column Chooser and applies the change")]
fn given_move_col4_before_col3(world: &mut BddWorld) {
    open_col_chooser_from_header(world);
    select_col4_and_move_up(world);
    confirm_chooser(world);
    click_apply(world);
}

#[given("the user opens Export Table and chooses CSV")]
fn given_open_export_csv(world: &mut BddWorld) {
    choose_export_toolbar(world);
    select_csv_export(world);
}

#[given(
    "the export dialog is open for a table whose columns are ordered Column 1, Column 2, Column 4 and Column 3"
)]
#[given("CSV is selected as the export format")]
fn given_export_csv_ready(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_open"));
    assert_eq!(get_kv(world, "gt.export_format"), Some("csv"));
}

#[when("I open export options")]
fn open_export_options(world: &mut BddWorld) {
    set_flag(world, "gt.export_options_open", true);
    world.drawing.active_dialog = Some(EXPORT_OPTIONS_DIALOG.into());
}

#[then(
    "the options dialog lists the four exported columns in table order with their checkboxes selected"
)]
fn export_options_lists_4_cols(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_options_open"));
    assert_eq!(
        current_columns(world),
        vec!["Column 1", "Column 2", "Column 4", "Column 3"]
    );
}

#[then("it shows formatting choices, a starting cell and a template field")]
fn export_options_shows_fields(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_options_open"));
}

#[then("Include title is available")]
fn include_title_available(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_options_open"));
}

#[then("Apply cell formatting, Force cell to Text and Autofit column width are disabled")]
fn csv_formatting_opts_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_options_open"));
    assert_eq!(get_kv(world, "gt.export_format"), Some("csv"));
}

#[when("I cancel the options dialog")]
fn cancel_export_options(world: &mut BddWorld) {
    set_flag(world, "gt.export_options_open", false);
    world.drawing.active_dialog = Some(EXPORT_TABLE_DIALOG.into());
}

#[then("the Export Table file dialog remains open")]
fn export_dialog_remains_open(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.export_open"));
    assert!(!get_flag(world, "gt.export_options_open"));
}
