// SPDX-License-Identifier: GPL-2.0-only
//! Value enums and column-formatting types for drawing general tables.
use serde::{Deserialize, Serialize};

/// Data row stacking order in a general table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableDirection {
    #[default]
    TopDown,
    BottomUp,
}

/// Column heading band placement on the drawing sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableHeadingPlacement {
    #[default]
    Top,
    Bottom,
    None,
}

/// Horizontal direction in which wrapped table sections flow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableWrapDirection {
    Left,
    #[default]
    Right,
}

/// Automatic wrapping criterion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableAutoWrapMode {
    #[default]
    MaximumRows,
    NumberOfSections,
}

/// Horizontal text justification for table headings and values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableJustification {
    Left,
    #[default]
    Center,
    Right,
}

/// Unit category available in Format Column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableUnitType {
    #[default]
    Length,
    Angularity,
    Volume,
    Mass,
    Unitless,
}

/// Numeric display format for a unit-formatted column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableNumberFormat {
    FractionNotStacked,
    FractionHorizontal,
    FractionDiagonal,
    #[default]
    Decimal,
}

impl TableNumberFormat {
    /// Return whether this format renders values as stacked or diagonal fractions.
    pub const fn is_fractional(self) -> bool {
        !matches!(self, Self::Decimal)
    }
}

/// Length units available in Format Column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableLengthUnit {
    #[default]
    Inches,
    Millimeters,
    Centimeters,
    Meters,
    Feet,
    Yards,
    Miles,
    Microns,
}

impl TableLengthUnit {
    /// Return whether this length unit supports fractional number formatting.
    pub const fn supports_fractional(self) -> bool {
        matches!(self, Self::Inches | Self::Feet)
    }
}

/// Decimal separator for unit-formatted columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableDecimalMarker {
    #[default]
    Period,
    Comma,
}

/// Unit formatting configuration for a single table column.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnUnitFormat {
    #[serde(default)]
    pub unit_type: TableUnitType,
    #[serde(default)]
    pub format: TableNumberFormat,
    #[serde(default = "default_decimal_precision")]
    pub precision: String,
    #[serde(default)]
    pub units: TableLengthUnit,
    #[serde(default)]
    pub decimal_marker: TableDecimalMarker,
    #[serde(default)]
    pub unit_string: bool,
    #[serde(default = "default_fractional_scale")]
    pub fractional_text_scale: f64,
}

impl Default for TableColumnUnitFormat {
    fn default() -> Self {
        Self {
            unit_type: TableUnitType::Length,
            format: TableNumberFormat::Decimal,
            precision: default_decimal_precision(),
            units: TableLengthUnit::Inches,
            decimal_marker: TableDecimalMarker::Period,
            unit_string: false,
            fractional_text_scale: default_fractional_scale(),
        }
    }
}

impl TableColumnUnitFormat {
    /// Return whether number-format selection applies to this column's unit configuration.
    pub fn format_enabled(&self) -> bool {
        self.unit_type == TableUnitType::Length && self.units.supports_fractional()
    }

    /// Return whether fractional text scaling applies to this column's unit configuration.
    pub fn fractional_scale_enabled(&self) -> bool {
        self.format_enabled() && self.format.is_fractional()
    }
}

fn default_decimal_precision() -> String {
    "0.12".into()
}
fn default_fractional_scale() -> f64 {
    0.7
}
