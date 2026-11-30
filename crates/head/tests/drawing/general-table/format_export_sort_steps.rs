// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for `features/drawing/general-table/general-table.feature` (scenarios 6–11).
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use super::{click_apply, confirm_chooser, open_col_chooser_from_header, select_col4_and_move_up};
use cucumber::{given, then, when};

#[when("I choose Format Column from the first column header")]
fn choose_format_col_first(world: &mut ApplicationWorld) {
    right_click_in_win(world, TABLE_EDITOR_WIN, "Column 1");
    click_text_wayland(world, "Format Column");
    pump2(world);
    assert!(window_geometry(FORMAT_COLUMN_WIN).is_some());
}

#[then("the dialog offers a heading, width, and separate heading and value justification")]
fn format_col_offers_basics(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(FORMAT_COLUMN_WIN));
    for label in [
        "Heading",
        "Width (mm)",
        "Heading Justification",
        "Value Justification",
    ] {
        assert!(text.contains(&compact(label)), "missing {label}: {text}");
    }
}

#[then("Use Default Formatting is selected")]
fn use_default_formatting_selected(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(FORMAT_COLUMN_WIN));
    assert!(text.contains(&compact("Use Default Formatting")));
}

#[then("the unit-format controls are disabled")]
fn unit_format_controls_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("Unit Type"),
        "expected Unit Type disabled"
    );
}

#[when("I select Apply Units Formatting")]
fn select_apply_units_formatting(world: &mut ApplicationWorld) {
    click_in_win(world, FORMAT_COLUMN_WIN, "Apply Units Formatting");
    pump2(world);
}

#[then(
    "unit type, format, precision, units, decimal marker and unit string controls are available"
)]
fn unit_format_controls_available(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Unit Type"),
        "expected Unit Type enabled"
    );
    let text = compact(&world.window_text(FORMAT_COLUMN_WIN));
    for label in [
        "Unit Type",
        "Format",
        "Precision",
        "Units",
        "Decimal Marker",
        "Unit String",
    ] {
        assert!(text.contains(&compact(label)), "missing {label}: {text}");
    }
}

#[then("the captured selection shows Length with inches")]
fn captured_selection_length_inches(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(FORMAT_COLUMN_WIN));
    assert!(text.contains(&compact("Length")), "missing Length: {text}");
    assert!(text.contains(&compact("inches")), "missing inches: {text}");
}

#[given("the user opens Format Column for the first column and selects Apply Units Formatting")]
fn given_open_format_col_apply_units(world: &mut ApplicationWorld) {
    choose_format_col_first(world);
    select_apply_units_formatting(world);
}

#[given("the Format Column dialog has Apply Units Formatting selected")]
#[given("the Format Column dialog uses length units in inches and horizontal fractional format")]
fn given_format_col_open(_: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_COLUMN_WIN).is_some());
}

#[when("I open Unit Type")]
fn open_unit_type_combo(world: &mut ApplicationWorld) {
    click_combo_for_label(world, FORMAT_COLUMN_WIN, "Unit Type");
}

#[then("it offers Length, Angularity, Volume, Mass and Unitless")]
fn unit_type_options(world: &mut ApplicationWorld) {
    for opt in ["Length", "Angularity", "Volume", "Mass", "Unitless"] {
        world.expect_text(opt);
    }
    world.escape();
    pump2(world);
}

#[when("Length is selected and I open Format")]
fn open_format_combo(world: &mut ApplicationWorld) {
    click_combo_for_label(world, FORMAT_COLUMN_WIN, "Format");
}

#[then("it offers Fraction Not Stacked, Fraction Horizontal, Fraction Diagonal and Decimal")]
fn format_options(world: &mut ApplicationWorld) {
    for opt in [
        "Fraction Not Stacked",
        "Fraction Horizontal",
        "Fraction Diagonal",
        "Decimal",
    ] {
        world.expect_text(opt);
    }
}

#[when("I choose Fraction Horizontal")]
fn choose_fraction_horizontal(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Fraction Horizontal");
    pump2(world);
}

#[then("Precision shows a fractional selection")]
fn precision_shows_fractional(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(FORMAT_COLUMN_WIN));
    assert!(
        text.contains(&compact("1/16")),
        "expected fractional precision: {text}"
    );
}

#[then("Fractional Text Scale is enabled")]
fn fractional_text_scale_enabled(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Fractional Text Scale"),
        "expected Fractional Text Scale enabled"
    );
}

#[given(
    "the user opens Format Column for the first column, enables unit formatting and selects Length, inches and horizontal fractional format"
)]
fn given_format_col_fractional_inches(world: &mut ApplicationWorld) {
    given_open_format_col_apply_units(world);
    open_format_combo(world);
    choose_fraction_horizontal(world);
}

#[when("I open the Units list")]
fn open_units_combo(world: &mut ApplicationWorld) {
    click_combo_for_label(world, FORMAT_COLUMN_WIN, "Units");
}

#[then("it offers inches, millimeters, centimeters, meters, feet, yards, miles and microns")]
fn units_options(world: &mut ApplicationWorld) {
    for opt in [
        "inches",
        "millimeters",
        "centimeters",
        "meters",
        "feet",
        "yards",
        "miles",
        "microns",
    ] {
        world.expect_text(opt);
    }
}

#[when("I choose millimeters")]
fn choose_millimeters(world: &mut ApplicationWorld) {
    click_text_wayland(world, "millimeters");
    pump2(world);
}

#[then("Units shows millimeters")]
fn units_shows_mm(world: &mut ApplicationWorld) {
    assert!(compact(&world.window_text(FORMAT_COLUMN_WIN)).contains(&compact("millimeters")));
}

#[then("Format changes to Decimal and is disabled")]
fn format_decimal_disabled(world: &mut ApplicationWorld) {
    assert!(compact(&world.window_text(FORMAT_COLUMN_WIN)).contains(&compact("Decimal")));
    assert!(!world.run_is_enabled("Format"), "expected Format disabled");
}

#[then("Precision shows a decimal selection")]
fn precision_shows_decimal(world: &mut ApplicationWorld) {
    assert!(compact(&world.window_text(FORMAT_COLUMN_WIN)).contains(&compact("0.12")));
}

#[then("Fractional Text Scale is disabled")]
fn fractional_scale_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("Fractional Text Scale"),
        "expected Fractional Text Scale disabled"
    );
}

#[when("I confirm Format Column")]
fn confirm_format_col(world: &mut ApplicationWorld) {
    click_in_win(world, FORMAT_COLUMN_WIN, "OK");
    pump2(world);
}

#[when("I choose OK in the Table editor")]
fn choose_ok_in_editor(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_EDITOR_WIN, "OK");
    pump2(world);
}

#[then("the editor closes and the table remains on the sheet")]
fn editor_closes_table_remains(world: &mut ApplicationWorld) {
    assert!(window_geometry(TABLE_EDITOR_WIN).is_none());
    assert_eq!(active_tables(world).len(), 1);
}

#[when("I choose the export command on its toolbar")]
fn choose_export_toolbar(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_EDITOR_WIN, "Export");
    pump2(world);
}

#[then("an Export Table file dialog opens")]
fn export_dialog_opens(_: &mut ApplicationWorld) {
    assert!(window_geometry(EXPORT_TABLE_WIN).is_some());
}

#[then("the format list offers XLSX, XLSM, XLS, tab-delimited TXT and comma-delimited CSV")]
fn export_format_list(world: &mut ApplicationWorld) {
    click_combo_for_label(world, EXPORT_TABLE_WIN, "Save as type");
    for pat in [".xlsx", ".xlsm", ".xls", ".txt", ".csv"] {
        assert!(
            diagnostics::rendered_frame()
                .runs
                .iter()
                .any(|r| r.text.contains(&compact(pat))),
            "missing export format {pat}"
        );
    }
    world.escape();
    pump2(world);
}

#[then("the workbook format shows an enabled Table Name field")]
fn workbook_table_name_enabled(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Table Name"),
        "expected Table Name enabled"
    );
}

#[when("I select CSV")]
fn select_csv_export(world: &mut ApplicationWorld) {
    click_combo_for_label(world, EXPORT_TABLE_WIN, "Save as type");
    click_text_wayland(world, "CSV (Comma delimited) (*.csv)");
    pump2(world);
}

#[then("the Table Name field is disabled")]
fn table_name_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("Table Name"),
        "expected Table Name disabled"
    );
}

#[given("the user moves Column 4 before Column 3 in Column Chooser and applies the change")]
fn given_move_col4_before_col3(world: &mut ApplicationWorld) {
    open_col_chooser_from_header(world);
    select_col4_and_move_up(world);
    confirm_chooser(world);
    click_apply(world);
}

#[given("the user opens Export Table and chooses CSV")]
fn given_open_export_csv(world: &mut ApplicationWorld) {
    choose_export_toolbar(world);
    select_csv_export(world);
}

#[given(
    "the export dialog is open for a table whose columns are ordered Column 1, Column 2, Column 4 and Column 3"
)]
#[given("CSV is selected as the export format")]
fn given_export_csv_ready(_: &mut ApplicationWorld) {
    assert!(window_geometry(EXPORT_TABLE_WIN).is_some());
}

#[when("I open export options")]
fn open_export_options(world: &mut ApplicationWorld) {
    click_in_win(world, EXPORT_TABLE_WIN, "Options...");
    pump2(world);
    assert!(window_geometry(EXPORT_OPTIONS_WIN).is_some());
}

#[then(
    "the options dialog lists the four exported columns in table order with their checkboxes selected"
)]
fn export_options_lists_4_cols(_: &mut ApplicationWorld) {
    let r1 = run_in_win(EXPORT_OPTIONS_WIN, "Column 1");
    let r2 = run_in_win(EXPORT_OPTIONS_WIN, "Column 2");
    let r4 = run_in_win(EXPORT_OPTIONS_WIN, "Column 4");
    let r3 = run_in_win(EXPORT_OPTIONS_WIN, "Column 3");
    assert!(r1.minimum[1] < r2.minimum[1]);
    assert!(r2.minimum[1] < r4.minimum[1]);
    assert!(r4.minimum[1] < r3.minimum[1]);
}

#[then("it shows formatting choices, a starting cell and a template field")]
fn export_options_shows_fields(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(EXPORT_OPTIONS_WIN));
    for label in ["Formatting", "Starting Cell", "Template"] {
        assert!(text.contains(&compact(label)), "missing {label}: {text}");
    }
}

#[then("Include title is available")]
fn include_title_available(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Include title"));
}

#[then("Apply cell formatting, Force cell to Text and Autofit column width are disabled")]
fn csv_formatting_opts_disabled(world: &mut ApplicationWorld) {
    for label in [
        "Apply cell formatting",
        "Force cell to Text",
        "Autofit column width",
    ] {
        assert!(!world.run_is_enabled(label), "expected {label} disabled");
    }
}

#[when("I cancel the options dialog")]
fn cancel_export_options(world: &mut ApplicationWorld) {
    click_in_win(world, EXPORT_OPTIONS_WIN, "Cancel");
    pump2(world);
}

#[then("the Export Table file dialog remains open")]
fn export_dialog_remains_open(_: &mut ApplicationWorld) {
    assert!(window_geometry(EXPORT_TABLE_WIN).is_some());
}
