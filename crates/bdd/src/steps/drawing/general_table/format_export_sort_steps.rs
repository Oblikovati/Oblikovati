// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Format Column and Export Table in `general_table`.

use super::{
    EXPORT_OPTIONS_DIALOG, EXPORT_TABLE_DIALOG, FORMAT_COLUMN_DIALOG, TABLE_EDITOR_DIALOG,
    assert_widget_enabled, click_button_in_dialog, click_dialog_button,
    right_click_editor_col_header,
    steps::{click_apply, confirm_chooser, open_col_chooser_from_header, select_col4_and_move_up},
    table_count,
};
use crate::{
    steps::{
        drawing::helpers::{
            assert_widget_absent, click_menu_item_live, click_widget_live, refresh_drawing_state,
            wait_for_widget,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose Format Column from the first column header")]
fn choose_format_col_first(world: &mut BddWorld) {
    right_click_editor_col_header(world, 0);
    click_menu_item_live(world, "Format Column");
    let _ = wait_for_widget(world, FORMAT_COLUMN_DIALOG);
}

#[then("the dialog offers a heading, width, and separate heading and value justification")]
fn format_col_offers_basics(world: &mut BddWorld) {
    for label in [
        "Heading",
        "Width (mm)",
        "Heading Justification",
        "Value Justification",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("Use Default Formatting is selected")]
fn use_default_formatting_selected(world: &mut BddWorld) {
    expect::radio_chosen(world, "Use Default Formatting");
}

#[then("the unit-format controls are disabled")]
fn unit_format_controls_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Unit Type", false);
    assert_widget_enabled(world, "Units", false);
}

#[when("I select Apply Units Formatting")]
fn select_apply_units_formatting(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Apply Units Formatting");
}

#[then(
    "unit type, format, precision, units, decimal marker and unit string controls are available"
)]
fn unit_format_controls_available(world: &mut BddWorld) {
    for label in [
        "Unit Type",
        "Format",
        "Precision",
        "Units",
        "Decimal Marker",
        "Unit String",
    ] {
        assert_widget_enabled(world, label, true);
    }
}

#[then("the captured selection shows Length with inches")]
fn captured_selection_length_inches(world: &mut BddWorld) {
    expect::field_value(world, "Unit Type", "Length");
    expect::field_value(world, "Units", "inches");
}

#[given("the user opens Format Column for the first column and selects Apply Units Formatting")]
fn given_open_format_col_apply_units(world: &mut BddWorld) {
    choose_format_col_first(world);
    select_apply_units_formatting(world);
}

#[given("the Format Column dialog has Apply Units Formatting selected")]
#[given("the Format Column dialog uses length units in inches and horizontal fractional format")]
fn given_format_col_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_COLUMN_DIALOG);
}

#[when("I open Unit Type")]
fn open_unit_type_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Unit Type");
}

#[then("it offers Length, Angularity, Volume, Mass and Unitless")]
fn unit_type_options(world: &mut BddWorld) {
    for label in ["Length", "Angularity", "Volume", "Mass", "Unitless"] {
        let _ = wait_for_widget(world, label);
    }
    let _ = click_widget_live(world, "Length");
}

#[when("Length is selected and I open Format")]
fn open_format_combo(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Format");
}

#[then("it offers Fraction Not Stacked, Fraction Horizontal, Fraction Diagonal and Decimal")]
fn format_options(world: &mut BddWorld) {
    for label in [
        "Fraction Not Stacked",
        "Fraction Horizontal",
        "Fraction Diagonal",
        "Decimal",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I choose Fraction Horizontal")]
fn choose_fraction_horizontal(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Fraction Horizontal");
}

#[then("Precision shows a fractional selection")]
fn precision_shows_fractional(world: &mut BddWorld) {
    expect::field_value(world, "Precision", "1/16");
}

#[then("Fractional Text Scale is enabled")]
fn fractional_text_scale_enabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Fractional Text Scale", true);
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
    let _ = click_widget_live(world, "Units");
}

#[then("it offers inches, millimeters, centimeters, meters, feet, yards, miles and microns")]
fn units_options(world: &mut BddWorld) {
    for label in [
        "inches",
        "millimeters",
        "centimeters",
        "meters",
        "feet",
        "yards",
        "miles",
        "microns",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I choose millimeters")]
fn choose_millimeters(world: &mut BddWorld) {
    let _ = click_widget_live(world, "millimeters");
}

#[then("Units shows millimeters")]
fn units_shows_mm(world: &mut BddWorld) {
    expect::field_value(world, "Units", "millimeters");
}

#[then("Format changes to Decimal and is disabled")]
fn format_decimal_disabled(world: &mut BddWorld) {
    expect::field_value(world, "Format", "Decimal");
    assert_widget_enabled(world, "Format", false);
}

#[then("Precision shows a decimal selection")]
fn precision_shows_decimal(world: &mut BddWorld) {
    expect::field_value(world, "Precision", "0.12");
}

#[then("Fractional Text Scale is disabled")]
fn fractional_scale_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Fractional Text Scale", false);
}

#[when("I confirm Format Column")]
fn confirm_format_col(world: &mut BddWorld) {
    click_dialog_button(world, "OK");
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

#[when("I choose OK in the Table editor")]
fn choose_ok_in_editor(world: &mut BddWorld) {
    click_dialog_button(world, "OK");
    refresh_drawing_state(world);
}

#[then("the editor closes and the table remains on the sheet")]
fn editor_closes_table_remains(world: &mut BddWorld) {
    assert_widget_absent(world, TABLE_EDITOR_DIALOG);
    assert!(table_count(world) >= 1);
}

#[when("I choose the export command on its toolbar")]
fn choose_export_toolbar(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Export");
    let _ = wait_for_widget(world, EXPORT_TABLE_DIALOG);
}

#[then("an Export Table file dialog opens")]
fn export_dialog_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, EXPORT_TABLE_DIALOG);
}

#[then("the format list offers XLSX, XLSM, XLS, tab-delimited TXT and comma-delimited CSV")]
fn export_format_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Files of type");
    for label in [
        "Excel Workbook (*.xlsx)",
        "Excel Macro-Enabled Workbook (*.xlsm)",
        "Excel 97-2003 Workbook (*.xls)",
        "Text File (Tab delimited) (*.txt)",
        "CSV (Comma delimited) (*.csv)",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("the workbook format shows an enabled Table Name field")]
fn workbook_table_name_enabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Table Name", true);
}

#[when("I select CSV")]
fn select_csv_export(world: &mut BddWorld) {
    if world.find_widget("CSV (Comma delimited) (*.csv)").is_err() {
        let _ = click_widget_live(world, "Files of type");
    }
    click_menu_item_live(world, "CSV (Comma delimited) (*.csv)");
}

#[then("the Table Name field is disabled")]
fn table_name_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Table Name", false);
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
    let _ = wait_for_widget(world, EXPORT_TABLE_DIALOG);
    assert_widget_enabled(world, "Table Name", false);
}

#[when("I open export options")]
fn open_export_options(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Options...");
    let _ = wait_for_widget(world, EXPORT_OPTIONS_DIALOG);
}

#[then(
    "the options dialog lists the four exported columns in table order with their checkboxes selected"
)]
fn export_options_lists_4_cols(world: &mut BddWorld) {
    let c4 = wait_for_widget(world, "Column 4");
    let c3 = wait_for_widget(world, "Column 3");
    let y4 = c4.center().expect("Column 4 checkbox bounds")[1];
    let y3 = c3.center().expect("Column 3 checkbox bounds")[1];
    assert!(
        y4 < y3,
        "expected Column 4 before Column 3 in export options"
    );
    let columns = ["Column 1", "Column 2", "Column 3", "Column 4"];
    expect::widget_checked(world, &columns, true);
}

#[then("it shows formatting choices, a starting cell and a template field")]
fn export_options_shows_fields(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Starting Cell");
    let _ = wait_for_widget(world, "Template");
}

#[then("Include title is available")]
fn include_title_available(world: &mut BddWorld) {
    assert_widget_enabled(world, "Include title", true);
}

#[then("Apply cell formatting, Force cell to Text and Autofit column width are disabled")]
fn csv_formatting_opts_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Apply cell formatting", false);
    assert_widget_enabled(world, "Force cell to Text", false);
    assert_widget_enabled(world, "Autofit column width", false);
}

#[when("I cancel the options dialog")]
fn cancel_export_options(world: &mut BddWorld) {
    click_button_in_dialog(world, EXPORT_OPTIONS_DIALOG, "Cancel");
    assert_widget_absent(world, EXPORT_OPTIONS_DIALOG);
}

#[then("the Export Table file dialog remains open")]
fn export_dialog_remains_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, EXPORT_TABLE_DIALOG);
}
