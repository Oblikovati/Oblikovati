// SPDX-License-Identifier: GPL-2.0-only
//! The text of a cell in a column that has its own format for units.

use crate::model::{
    TableColumnDefinition, TableColumnUnitFormat, TableDecimalMarker, TableLengthUnit,
    TableUnitType,
};
use oblikovati_foundation::{
    convert_value, format_fixed_decimal, format_fraction, format_with_unit, numeric_prefix_len,
};

/// The text that the sheet shows for a cell. A text that is not a number stays as it is.
pub(super) fn shown_value(column: &TableColumnDefinition, cell: &str) -> String {
    if column.use_default_formatting {
        return cell.to_owned();
    }
    formatted(&column.unit_format, cell.trim()).unwrap_or_else(|| cell.to_owned())
}

fn formatted(format: &TableColumnUnitFormat, cell: &str) -> Option<String> {
    let (number, own_unit) = cell.split_at(numeric_prefix_len(cell));
    let number: f64 = number.parse().ok()?;
    let own_unit = own_unit.trim();
    if format.unit_type != TableUnitType::Length {
        // Only a length has a unit in the format, thus a different value keeps its own unit.
        return Some(format_with_unit(rounded(format, number)?, own_unit));
    }
    let text = rounded(format, in_unit(number, own_unit, format.units)?)?;
    let unit = if format.unit_string {
        unit_name(format.units)
    } else {
        ""
    };
    Some(format_with_unit(text, unit))
}

fn rounded(format: &TableColumnUnitFormat, value: f64) -> Option<String> {
    if format.fractional_scale_enabled() {
        let denominator = format.precision.strip_prefix("1/")?.parse().ok()?;
        return format_fraction(value, denominator).ok();
    }
    // "0.12" is the pattern of two decimal places.
    let (_, places) = format.precision.split_once('.').unwrap_or_default();
    let text = format_fixed_decimal(value, i64::try_from(places.len()).ok()?).ok()?;
    Some(match format.decimal_marker {
        TableDecimalMarker::Period => text,
        TableDecimalMarker::Comma => text.replace('.', ","),
    })
}

/// A number without a unit already has the unit of the column.
fn in_unit(value: f64, own_unit: &str, unit: TableLengthUnit) -> Option<f64> {
    if own_unit.is_empty() || own_unit == unit_name(unit) {
        return Some(value);
    }
    let (base, count) = base_unit(unit);
    let own_unit = match own_unit {
        "\"" => "in",
        "'" => "ft",
        own => own,
    };
    Some(convert_value(value, own_unit, base).ok()? / count)
}

/// The application has no yard and no mile, thus these are a number of feet.
fn base_unit(unit: TableLengthUnit) -> (&'static str, f64) {
    match unit {
        TableLengthUnit::Yards => ("ft", 3.0),
        TableLengthUnit::Miles => ("ft", 5280.0),
        _ => (unit_name(unit), 1.0),
    }
}

fn unit_name(unit: TableLengthUnit) -> &'static str {
    match unit {
        TableLengthUnit::Inches => "in",
        TableLengthUnit::Millimeters => "mm",
        TableLengthUnit::Centimeters => "cm",
        TableLengthUnit::Meters => "m",
        TableLengthUnit::Feet => "ft",
        TableLengthUnit::Yards => "yd",
        TableLengthUnit::Miles => "mi",
        TableLengthUnit::Microns => "um",
    }
}

#[cfg(test)]
#[path = "table_values_tests.rs"]
mod tests;
