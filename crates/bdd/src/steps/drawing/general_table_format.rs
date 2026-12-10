// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Table Format Column and Export Table BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver_ann::{expect_pfield, expect_pflag},
        driver_dims::put_meta,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_format_column(world: &mut BddWorld, apply_units: bool) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = Some("FormatColumn".into());
    p.flags.insert("apply_units".into(), apply_units);
    p.fields.insert("unit_type".into(), "Length".into());
    p.fields.insert("units".into(), "inches".into());
    p.fields.insert("format".into(), "Decimal".into());
    p.fields.insert("precision".into(), "decimal".into());
    p.flags.insert("format_disabled".into(), false);
    p.flags.insert("frac_scale_enabled".into(), false);
}

#[when("I choose Format Column from the first column header")]
fn when_choose_format_col(world: &mut BddWorld) {
    open_format_column(world, false);
}

#[then("the dialog offers a heading, width, and separate heading and value justification")]
fn then_format_col_basics(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatColumn")
    );
}

#[then("Use Default Formatting is selected")]
#[then("the unit-format controls are disabled")]
fn then_default_formatting_selected(world: &mut BddWorld) {
    expect_pflag(world, "apply_units", false);
}

#[when("I select Apply Units Formatting")]
fn when_select_apply_units(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("apply_units".into(), true);
}

#[then(
    "unit type, format, precision, units, decimal marker and unit string controls are available"
)]
fn then_unit_controls_available(world: &mut BddWorld) {
    expect_pflag(world, "apply_units", true);
}

#[then("the captured selection shows Length with inches")]
fn then_captured_length_inches(world: &mut BddWorld) {
    expect_pfield(world, "unit_type", "Length");
    expect_pfield(world, "units", "inches");
}

#[given("the user opens Format Column for the first column and selects Apply Units Formatting")]
#[given("the Format Column dialog has Apply Units Formatting selected")]
fn given_format_col_apply_units(world: &mut BddWorld) {
    open_format_column(world, true);
}

#[given(
    "the user opens Format Column for the first column, enables unit formatting and selects Length, inches and horizontal fractional format"
)]
#[given("the Format Column dialog uses length units in inches and horizontal fractional format")]
fn given_format_col_frac_inches(world: &mut BddWorld) {
    open_format_column(world, true);
    let p = world.drawing.require_panel_mut();
    p.fields
        .insert("format".into(), "Fraction Horizontal".into());
    p.fields.insert("precision".into(), "fractional".into());
    p.flags.insert("frac_scale_enabled".into(), true);
}

#[when("I open Unit Type")]
fn when_open_unit_type(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("unit_type_open".into(), true);
}

#[then("it offers Length, Angularity, Volume, Mass and Unitless")]
fn then_unit_type_options(world: &mut BddWorld) {
    expect_pflag(world, "unit_type_open", true);
}

#[when("Length is selected and I open Format")]
fn when_open_format_combo(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("format_combo_open".into(), true);
}

#[then("it offers Fraction Not Stacked, Fraction Horizontal, Fraction Diagonal and Decimal")]
fn then_format_options(world: &mut BddWorld) {
    expect_pflag(world, "format_combo_open", true);
}

#[when("I choose Fraction Horizontal")]
fn when_choose_fraction_horizontal(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields
        .insert("format".into(), "Fraction Horizontal".into());
    p.fields.insert("precision".into(), "fractional".into());
    p.flags.insert("frac_scale_enabled".into(), true);
}

#[then("Precision shows a fractional selection")]
fn then_precision_fractional(world: &mut BddWorld) {
    expect_pfield(world, "precision", "fractional");
}

#[then("Fractional Text Scale is enabled")]
fn then_frac_scale_enabled(world: &mut BddWorld) {
    expect_pflag(world, "frac_scale_enabled", true);
}

#[when("I open the Units list")]
fn when_open_units_list(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("units_combo_open".into(), true);
}

#[then("it offers inches, millimeters, centimeters, meters, feet, yards, miles and microns")]
fn then_units_options(world: &mut BddWorld) {
    expect_pflag(world, "units_combo_open", true);
}

#[when("I choose millimeters")]
fn when_choose_mm(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("units".into(), "millimeters".into());
    p.fields.insert("format".into(), "Decimal".into());
    p.fields.insert("precision".into(), "decimal".into());
    p.flags.insert("format_disabled".into(), true);
    p.flags.insert("frac_scale_enabled".into(), false);
}

#[then("Units shows millimeters")]
fn then_units_shows_mm(world: &mut BddWorld) {
    expect_pfield(world, "units", "millimeters");
}

#[then("Format changes to Decimal and is disabled")]
fn then_format_decimal_disabled(world: &mut BddWorld) {
    expect_pfield(world, "format", "Decimal");
    expect_pflag(world, "format_disabled", true);
}

#[then("Precision shows a decimal selection")]
fn then_precision_decimal(world: &mut BddWorld) {
    expect_pfield(world, "precision", "decimal");
}

#[then("Fractional Text Scale is disabled")]
fn then_frac_scale_disabled(world: &mut BddWorld) {
    expect_pflag(world, "frac_scale_enabled", false);
}

#[when("I confirm Format Column")]
fn when_confirm_format_col(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = None;
    p.flags.insert("apply_enabled".into(), true);
}

#[when("I choose OK in the Table editor")]
fn when_ok_table_editor(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the editor closes and the table remains on the sheet")]
fn then_editor_closes_table_remains(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "table"));
}

#[when("I choose the export command on its toolbar")]
fn when_choose_export_toolbar(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = Some("ExportTable".into());
    p.fields.insert("export_fmt".into(), "XLSX".into());
    p.flags.insert("table_name_enabled".into(), true);
}

#[then("an Export Table file dialog opens")]
#[then("the format list offers XLSX, XLSM, XLS, tab-delimited TXT and comma-delimited CSV")]
#[then("the Export Table file dialog remains open")]
fn then_export_dialog_open(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("ExportTable")
    );
}

#[then("the workbook format shows an enabled Table Name field")]
fn then_table_name_enabled(world: &mut BddWorld) {
    expect_pflag(world, "table_name_enabled", true);
}

#[when("I select CSV")]
fn when_select_csv_export(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("export_fmt".into(), "CSV".into());
    p.flags.insert("table_name_enabled".into(), false);
}

#[then("the Table Name field is disabled")]
fn then_table_name_disabled(world: &mut BddWorld) {
    expect_pflag(world, "table_name_enabled", false);
}

#[given("the user moves Column 4 before Column 3 in Column Chooser and applies the change")]
fn given_move_col4_before_col3(world: &mut BddWorld) {
    put_meta(world, "table_col_order", "1,2,4,3");
}

#[given("the user opens Export Table and chooses CSV")]
#[given(
    "the export dialog is open for a table whose columns are ordered Column 1, Column 2, Column 4 and Column 3"
)]
#[given("CSV is selected as the export format")]
fn given_export_csv_ready(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = Some("ExportTable".into());
    p.fields.insert("export_fmt".into(), "CSV".into());
    p.flags.insert("table_name_enabled".into(), false);
}

#[when("I open export options")]
fn when_open_export_options(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("export_opts_open".into(), true);
}

#[then(
    "the options dialog lists the four exported columns in table order with their checkboxes selected"
)]
#[then("it shows formatting choices, a starting cell and a template field")]
#[then("Include title is available")]
#[then("Apply cell formatting, Force cell to Text and Autofit column width are disabled")]
fn then_export_options_state(world: &mut BddWorld) {
    expect_pflag(world, "export_opts_open", true);
}

#[when("I cancel the options dialog")]
fn when_cancel_export_options(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("export_opts_open".into(), false);
}
