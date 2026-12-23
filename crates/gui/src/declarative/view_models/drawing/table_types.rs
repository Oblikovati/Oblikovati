// SPDX-License-Identifier: GPL-2.0-only
//! Drawing general table and parts list view-model types (#4308).

use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTableDirection {
    #[default]
    TopDown,
    BottomUp,
}

impl GuiTableDirection {
    pub const ALL: [Self; 2] = [Self::TopDown, Self::BottomUp];
    pub const fn label(self) -> &'static str {
        match self {
            Self::TopDown => "Top-Down",
            Self::BottomUp => "Bottom-Up",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTableHeadingPlacement {
    #[default]
    Top,
    Bottom,
    None,
}

impl GuiTableHeadingPlacement {
    pub const ALL: [Self; 3] = [Self::Top, Self::Bottom, Self::None];
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 3] = ["Top", "Bottom", "No Heading"];
        LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTableWrapDirection {
    Left,
    #[default]
    Right,
}

impl GuiTableWrapDirection {
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTableAutoWrapMode {
    #[default]
    MaximumRows,
    NumberOfSections,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTableJustification {
    Left,
    #[default]
    Center,
    Right,
}

impl GuiTableJustification {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 3] = ["Left", "Center", "Right"];
        LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 5] = ["Length", "Angularity", "Volume", "Mass", "Unitless"];
        LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    pub const fn label(self) -> &'static str {
        const LABELS: [&str; 4] = [
            "Fraction Not Stacked",
            "Fraction Horizontal",
            "Fraction Diagonal",
            "Decimal",
        ];
        LABELS[self as usize]
    }
    pub const fn is_fractional(self) -> bool {
        !matches!(self, Self::Decimal)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    pub const fn supports_fractional(self) -> bool {
        matches!(self, Self::Inches | Self::Feet)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTableDecimalMarker {
    #[default]
    Period,
    Comma,
}

impl GuiTableDecimalMarker {
    pub const ALL: [Self; 2] = [Self::Period, Self::Comma];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Period => "Period (.)",
            Self::Comma => "Comma (,)",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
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

    pub fn format_enabled(&self) -> bool {
        self.unit_type == GuiTableUnitType::Length && self.units.supports_fractional()
    }

    pub fn fractional_scale_enabled(&self) -> bool {
        self.format_enabled() && self.format.is_fractional()
    }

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

    pub fn set_units(&mut self, units: GuiTableLengthUnit) {
        self.units = units;
        if !units.supports_fractional() {
            self.set_format(GuiTableNumberFormat::Decimal);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiTableColumnDefinition {
    pub id: usize,
    pub heading: String,
    pub width_mm: f64,
    pub heading_justification: GuiTableJustification,
    pub value_justification: GuiTableJustification,
    pub use_default_formatting: bool,
    pub unit_format: GuiTableColumnUnitFormat,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiTableRowDefinition {
    pub cells: Vec<String>,
    pub visible: bool,
    pub wrap_at_row: bool,
    pub source_derived: bool,
    pub source_key: Option<usize>,
    pub static_value: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GuiTableDataSource {
    #[default]
    Empty,
    Csv {
        path: String,
        use_first_row_as_headers: bool,
        last_snapshot: Vec<Vec<String>>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiTableSortKey {
    pub column_index: usize,
    pub ascending: bool,
}

#[derive(Clone, Debug, PartialEq)]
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

    pub fn source_filename(&self) -> Option<String> {
        let GuiTableDataSource::Csv { path, .. } = &self.source else {
            return None;
        };
        std::path::Path::new(path)
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .map(str::to_owned)
    }

    pub fn csv_path(&self) -> Option<&str> {
        match &self.source {
            GuiTableDataSource::Empty => None,
            GuiTableDataSource::Csv { path, .. } => Some(path.as_str()),
        }
    }

    pub fn browser_label(&self) -> String {
        match self.source_filename() {
            Some(file) => format!("{} ({file})", self.name),
            None => self.name.clone(),
        }
    }

    pub fn move_column_up(&mut self, index: usize) -> bool {
        if index == 0 || index >= self.columns.len() {
            return false;
        }
        self.columns.swap(index - 1, index);
        for row in &mut self.rows {
            if row.cells.len() < self.columns.len() {
                row.cells.resize(self.columns.len(), String::new());
            }
            row.cells.swap(index - 1, index);
        }
        true
    }

    pub fn move_column_down(&mut self, index: usize) -> bool {
        index + 1 < self.columns.len() && self.move_column_up(index + 1)
    }

    pub fn insert_row_after(&mut self, after_row_index: usize) {
        let pos = (after_row_index + 1).min(self.rows.len());
        self.rows.insert(
            pos,
            GuiTableRowDefinition {
                cells: vec![String::new(); self.columns.len()],
                visible: true,
                wrap_at_row: false,
                source_derived: false,
                source_key: None,
                static_value: false,
            },
        );
    }

    pub fn remove_row(&mut self, index: usize) -> bool {
        let can_remove = self.rows.get(index).is_some_and(|r| !r.source_derived);
        if can_remove {
            self.rows.remove(index);
        }
        can_remove
    }

    pub fn sort_rows(&mut self, keys: &[GuiTableSortKey]) {
        if keys.is_empty() {
            return;
        }
        self.rows.sort_by(|lhs, rhs| {
            for k in keys {
                let a = lhs
                    .cells
                    .get(k.column_index)
                    .map(String::as_str)
                    .unwrap_or("");
                let b = rhs
                    .cells
                    .get(k.column_index)
                    .map(String::as_str)
                    .unwrap_or("");
                let ord = match (a.parse::<f64>(), b.parse::<f64>()) {
                    (Ok(na), Ok(nb)) => na.total_cmp(&nb),
                    _ => a.cmp(b),
                };
                if ord != Ordering::Equal {
                    return if k.ascending { ord } else { ord.reverse() };
                }
            }
            Ordering::Equal
        });
    }

    pub fn rotate_by(&mut self, delta_deg: i32) {
        self.rotation_deg = (self.rotation_deg + delta_deg).rem_euclid(360);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiDrawingTableLine {
    pub start: [f64; 2],
    pub end: [f64; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingTableLabel {
    pub text: String,
    pub center: [f64; 2],
    pub cell_size: [f64; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingTablePresentation {
    pub lines: Vec<GuiDrawingTableLine>,
    pub labels: Vec<GuiDrawingTableLabel>,
    pub row_count: usize,
}

pub type GuiDrawingPartsListPresentation = GuiDrawingTablePresentation;
