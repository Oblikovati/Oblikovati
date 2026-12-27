// SPDX-License-Identifier: GPL-2.0-only
//! The general table of a sheet, in the same form as the drawing file has it (#4308, #4399). The host
//! reads and writes it as JSON, because this crate does not know the drawing model.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableDirection {
    #[default]
    TopDown,
    BottomUp,
}

impl GuiTableDirection {
    pub const ALL: [Self; 2] = [Self::TopDown, Self::BottomUp];
    /// Returns the display label for this table growth direction.
    pub const fn label(self) -> &'static str {
        match self {
            Self::TopDown => "Top-Down",
            Self::BottomUp => "Bottom-Up",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableHeadingPlacement {
    #[default]
    Top,
    Bottom,
    None,
}

impl GuiTableHeadingPlacement {
    pub const ALL: [Self; 3] = [Self::Top, Self::Bottom, Self::None];
    /// Returns the display label for this heading placement option.
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 3] = ["Top", "Bottom", "No Heading"];
        LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableWrapDirection {
    Left,
    #[default]
    Right,
}

impl GuiTableWrapDirection {
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];
    /// Returns the display label for this table wrap direction.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableAutoWrapMode {
    #[default]
    MaximumRows,
    NumberOfSections,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableJustification {
    Left,
    #[default]
    Center,
    Right,
}

impl GuiTableJustification {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];
    /// Returns the display label for this horizontal text justification.
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 3] = ["Left", "Center", "Right"];
        LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableUnitType {
    #[default]
    Length,
    Angularity,
    Volume,
    Mass,
    Unitless,
}

impl GuiTableUnitType {
    pub const ALL: [Self; 5] = [
        Self::Length,
        Self::Angularity,
        Self::Volume,
        Self::Mass,
        Self::Unitless,
    ];
    /// Returns the display label for this column unit category.
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 5] = ["Length", "Angularity", "Volume", "Mass", "Unitless"];
        LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableNumberFormat {
    FractionNotStacked,
    FractionHorizontal,
    FractionDiagonal,
    #[default]
    Decimal,
}

impl GuiTableNumberFormat {
    pub const ALL: [Self; 4] = [
        Self::FractionNotStacked,
        Self::FractionHorizontal,
        Self::FractionDiagonal,
        Self::Decimal,
    ];
    /// Returns the display label for this number format.
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 4] = [
            "Fraction Not Stacked",
            "Fraction Horizontal",
            "Fraction Diagonal",
            "Decimal",
        ];
        LABELS[self as usize]
    }
    /// Returns whether this number format displays values as fractions.
    pub const fn is_fractional(self) -> bool {
        !matches!(self, Self::Decimal)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableLengthUnit {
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

impl GuiTableLengthUnit {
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
    /// Returns the display label for this length unit.
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 8] = [
            "inches",
            "millimeters",
            "centimeters",
            "meters",
            "feet",
            "yards",
            "miles",
            "microns",
        ];
        LABELS[self as usize]
    }
    /// Returns whether this length unit supports fractional number formatting.
    pub const fn supports_fractional(self) -> bool {
        matches!(self, Self::Inches | Self::Feet)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuiTableDecimalMarker {
    #[default]
    Period,
    Comma,
}

impl GuiTableDecimalMarker {
    pub const ALL: [Self; 2] = [Self::Period, Self::Comma];
    /// Returns the display label for this decimal separator.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Period => "Period (.)",
            Self::Comma => "Comma (,)",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuiTableColumnUnitFormat {
    pub unit_type: GuiTableUnitType,
    pub format: GuiTableNumberFormat,
    pub precision: String,
    pub units: GuiTableLengthUnit,
    pub decimal_marker: GuiTableDecimalMarker,
    pub unit_string: bool,
    pub fractional_text_scale: f64,
}

impl Default for GuiTableColumnUnitFormat {
    fn default() -> Self {
        Self {
            unit_type: GuiTableUnitType::Length,
            format: GuiTableNumberFormat::Decimal,
            precision: "0.12".into(),
            units: GuiTableLengthUnit::Inches,
            decimal_marker: GuiTableDecimalMarker::Period,
            unit_string: false,
            fractional_text_scale: 0.7,
        }
    }
}

impl GuiTableColumnUnitFormat {
    pub const DECIMAL_PRECISIONS: [&'static str; 5] = ["0", "0.1", "0.12", "0.123", "0.1234"];
    pub const FRACTIONAL_PRECISIONS: [&'static str; 6] =
        ["1/2", "1/4", "1/8", "1/16", "1/32", "1/64"];

    /// Returns whether fractional number formatting options are enabled for the current unit settings.
    pub fn format_enabled(&self) -> bool {
        self.unit_type == GuiTableUnitType::Length && self.units.supports_fractional()
    }

    /// Returns whether fractional text scaling is enabled for the current format and unit settings.
    pub fn fractional_scale_enabled(&self) -> bool {
        self.format_enabled() && self.format.is_fractional()
    }

    /// Updates the number format and resets the precision string if it is incompatible.
    pub fn set_format(&mut self, fmt: GuiTableNumberFormat) {
        self.format = fmt;
        let allowed = if fmt.is_fractional() {
            &Self::FRACTIONAL_PRECISIONS[..]
        } else {
            &Self::DECIMAL_PRECISIONS[..]
        };
        if !allowed.contains(&self.precision.as_str()) {
            self.precision = if fmt.is_fractional() { "1/16" } else { "0.12" }.into();
        }
    }

    /// Updates the length unit and falls back to decimal formatting if fractions are unsupported.
    pub fn set_units(&mut self, units: GuiTableLengthUnit) {
        self.units = units;
        if !units.supports_fractional() {
            self.set_format(GuiTableNumberFormat::Decimal);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuiTableColumnDefinition {
    pub id: usize,
    pub heading: String,
    pub width_mm: f64,
    pub heading_justification: GuiTableJustification,
    pub value_justification: GuiTableJustification,
    pub use_default_formatting: bool,
    pub unit_format: GuiTableColumnUnitFormat,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuiTableRowDefinition {
    pub cells: Vec<String>,
    pub visible: bool,
    pub wrap_at_row: bool,
    pub source_derived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_key: Option<usize>,
    pub static_value: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum GuiTableDataSource {
    #[default]
    Empty,
    Csv {
        path: String,
        use_first_row_as_headers: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        first_row_is_data: bool,
        last_snapshot: Vec<Vec<String>>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiTableSortKey {
    pub column_index: usize,
    pub ascending: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuiDrawingGeneralTableDefinition {
    pub name: String,
    pub origin_mm: [f64; 2],
    pub title: String,
    pub show_title: bool,
    pub title_text_style: String,
    pub header_text_style: String,
    pub data_text_style: String,
    pub direction: GuiTableDirection,
    pub heading_placement: GuiTableHeadingPlacement,
    pub line_spacing: f64,
    pub wrap_direction: GuiTableWrapDirection,
    pub auto_wrap_enabled: bool,
    pub auto_wrap_mode: GuiTableAutoWrapMode,
    pub auto_wrap_count: u32,
    pub rotation_deg: i32,
    pub source: GuiTableDataSource,
    pub columns: Vec<GuiTableColumnDefinition>,
    pub rows: Vec<GuiTableRowDefinition>,
}

impl GuiDrawingGeneralTableDefinition {
    /// Constructs an empty general table definition with the requested column and row counts.
    pub fn empty(
        name: impl Into<String>,
        origin_mm: [f64; 2],
        col_count: usize,
        row_count: usize,
    ) -> Self {
        let cols = col_count.max(1);
        let columns = (0..cols)
            .map(|id| GuiTableColumnDefinition {
                id,
                heading: format!("Column {}", id + 1),
                width_mm: 28.0,
                heading_justification: GuiTableJustification::Center,
                value_justification: GuiTableJustification::Left,
                use_default_formatting: true,
                unit_format: GuiTableColumnUnitFormat::default(),
            })
            .collect();
        let rows = (0..row_count)
            .map(|_| GuiTableRowDefinition {
                cells: vec![String::new(); cols],
                visible: true,
                wrap_at_row: false,
                source_derived: false,
                source_key: None,
                static_value: false,
            })
            .collect();
        Self {
            name: name.into(),
            origin_mm,
            title: "TABLE".into(),
            show_title: true,
            title_text_style: "Note Text (ISO)".into(),
            header_text_style: "Note Text (ISO)".into(),
            data_text_style: "Note Text (ISO)".into(),
            direction: GuiTableDirection::TopDown,
            heading_placement: GuiTableHeadingPlacement::Top,
            line_spacing: 1.0,
            wrap_direction: GuiTableWrapDirection::Right,
            auto_wrap_enabled: false,
            auto_wrap_mode: GuiTableAutoWrapMode::MaximumRows,
            auto_wrap_count: 20,
            rotation_deg: 0,
            source: GuiTableDataSource::Empty,
            columns,
            rows,
        }
    }

    /// Returns the basename of the linked CSV file, if this table is CSV-backed.
    pub fn source_filename(&self) -> Option<String> {
        let GuiTableDataSource::Csv { path, .. } = &self.source else {
            return None;
        };
        std::path::Path::new(path)
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .map(str::to_owned)
    }

    /// Returns the full linked CSV file path, if this table is CSV-backed.
    pub fn csv_path(&self) -> Option<&str> {
        match &self.source {
            GuiTableDataSource::Empty => None,
            GuiTableDataSource::Csv { path, .. } => Some(path.as_str()),
        }
    }

    /// Formats the browser tree label for this general table.
    pub fn browser_label(&self) -> String {
        match self.source_filename() {
            Some(file) => format!("{} ({file})", self.name),
            None => self.name.clone(),
        }
    }
}
