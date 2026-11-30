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

impl TableDirection {
    pub const ALL: [Self; 2] = [Self::TopDown, Self::BottomUp];

    pub const fn label(self) -> &'static str {
        match self {
            Self::TopDown => "Top-Down",
            Self::BottomUp => "Bottom-Up",
        }
    }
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

impl TableHeadingPlacement {
    pub const ALL: [Self; 3] = [Self::Top, Self::Bottom, Self::None];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::None => "No Heading",
        }
    }
}

/// Horizontal direction in which wrapped table sections flow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableWrapDirection {
    Left,
    #[default]
    Right,
}

impl TableWrapDirection {
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }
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

impl TableJustification {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Center => "Center",
            Self::Right => "Right",
        }
    }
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

impl TableUnitType {
    pub const ALL: [Self; 5] = [
        Self::Length,
        Self::Angularity,
        Self::Volume,
        Self::Mass,
        Self::Unitless,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Length => "Length",
            Self::Angularity => "Angularity",
            Self::Volume => "Volume",
            Self::Mass => "Mass",
            Self::Unitless => "Unitless",
        }
    }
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
    pub const ALL: [Self; 4] = [
        Self::FractionNotStacked,
        Self::FractionHorizontal,
        Self::FractionDiagonal,
        Self::Decimal,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::FractionNotStacked => "Fraction Not Stacked",
            Self::FractionHorizontal => "Fraction Horizontal",
            Self::FractionDiagonal => "Fraction Diagonal",
            Self::Decimal => "Decimal",
        }
    }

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
    pub const ALL: [Self; 8] = [
        Self::Inches,
        Self::Millimeters,
        Self::Centimeters,
        Self::Meters,
        Self::Feet,
        Self::Yards,
        Self::Miles,
        Self::Microns,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Inches => "inches",
            Self::Millimeters => "millimeters",
            Self::Centimeters => "centimeters",
            Self::Meters => "meters",
            Self::Feet => "feet",
            Self::Yards => "yards",
            Self::Miles => "miles",
            Self::Microns => "microns",
        }
    }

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

impl TableDecimalMarker {
    pub const ALL: [Self; 2] = [Self::Period, Self::Comma];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Period => "Period (.)",
            Self::Comma => "Comma (,)",
        }
    }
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
    pub const DECIMAL_PRECISIONS: [&'static str; 5] = ["0", "0.1", "0.12", "0.123", "0.1234"];
    pub const FRACTIONAL_PRECISIONS: [&'static str; 6] =
        ["1/2", "1/4", "1/8", "1/16", "1/32", "1/64"];

    pub fn format_enabled(&self) -> bool {
        self.unit_type == TableUnitType::Length && self.units.supports_fractional()
    }

    pub fn fractional_scale_enabled(&self) -> bool {
        self.format_enabled() && self.format.is_fractional()
    }

    pub fn set_format(&mut self, format: TableNumberFormat) {
        self.format = format;
        if format.is_fractional() {
            if !Self::FRACTIONAL_PRECISIONS.contains(&self.precision.as_str()) {
                self.precision = "1/16".into();
            }
        } else if !Self::DECIMAL_PRECISIONS.contains(&self.precision.as_str()) {
            self.precision = default_decimal_precision();
        }
    }

    pub fn set_units(&mut self, units: TableLengthUnit) {
        self.units = units;
        if !units.supports_fractional() {
            self.format = TableNumberFormat::Decimal;
            if !Self::DECIMAL_PRECISIONS.contains(&self.precision.as_str()) {
                self.precision = default_decimal_precision();
            }
        }
    }
}

fn default_decimal_precision() -> String {
    "0.12".into()
}
fn default_fractional_scale() -> f64 {
    0.7
}
