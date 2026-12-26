// SPDX-License-Identifier: GPL-2.0-only
//! A column with its own format for units changes the numbers and not the names (#4399).

use super::shown_value;
use crate::model::{
    DrawingGeneralTableDefinition, TableColumnDefinition, TableDecimalMarker, TableLengthUnit,
    TableNumberFormat, TableUnitType,
};

fn column(units: TableLengthUnit) -> TableColumnDefinition {
    let mut table = DrawingGeneralTableDefinition::empty("T", [0.0; 2], 1, 0);
    let mut column = table.columns.remove(0);
    column.use_default_formatting = false;
    column.unit_format.units = units;
    column
}

#[test]
fn a_length_shows_in_the_unit_of_its_column() {
    let mut inches = column(TableLengthUnit::Inches);
    let shown = ["10", "50.8 mm", "BOLT", "", "3 parrots"].map(|cell| shown_value(&inches, cell));
    assert_eq!(shown, ["10.00", "2.00", "BOLT", "", "3 parrots"]);
    inches.unit_format.unit_string = true;
    inches.unit_format.decimal_marker = TableDecimalMarker::Comma;
    assert_eq!(shown_value(&inches, "1 ft"), "12,00 in");
    assert_eq!(shown_value(&column(TableLengthUnit::Yards), "6 ft"), "2.00");
    inches.use_default_formatting = true;
    assert_eq!(shown_value(&inches, "1 ft"), "1 ft");
}

#[test]
fn a_fraction_rounds_to_its_denominator() {
    let mut inches = column(TableLengthUnit::Inches);
    let format = &mut inches.unit_format;
    format.format = TableNumberFormat::FractionHorizontal;
    format.precision = "1/16".into();
    let shown = ["2.5", "0.26", "-1"].map(|cell| shown_value(&inches, cell));
    assert_eq!(shown, ["2-1/2", "1/4", "-1"]);
}

#[test]
fn a_mass_keeps_its_own_unit() {
    let mut mass = column(TableLengthUnit::Inches);
    mass.unit_format.unit_type = TableUnitType::Mass;
    mass.unit_format.precision = "0.1".into();
    assert_eq!(shown_value(&mass, "2.55 kg"), "2.6 kg");
}
