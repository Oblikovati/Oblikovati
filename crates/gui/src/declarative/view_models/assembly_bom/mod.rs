// SPDX-License-Identifier: GPL-2.0-only
//! Assembly Bill of Materials domain model: views, numbering, sorting, and export options.
mod ops;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use ops::{
    build_model_data_rows, build_parts_only_rows, build_structured_rows, format_bom_csv,
    format_bom_tsv, renumber_rows, sort_rows,
};

/// Tab shown in the Assembly Bill of Materials window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BomViewTab {
    #[default]
    ModelData,
    Structured,
    PartsOnly,
}

impl BomViewTab {
    /// Tab title without the disabled suffix; example: `BomViewTab::Structured.base_label()`.
    pub fn base_label(self) -> &'static str {
        match self {
            Self::ModelData => "Model Data",
            Self::Structured => "Structured",
            Self::PartsOnly => "Parts Only",
        }
    }
}

/// Hierarchy level for the Structured BOM view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StructuredLevel {
    #[default]
    FirstLevel,
    AllLevels,
}

impl StructuredLevel {
    /// User-facing label; example: `StructuredLevel::AllLevels.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::FirstLevel => "First Level",
            Self::AllLevels => "All Levels",
        }
    }
}

/// Item numbering mode for the Parts Only BOM view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BomNumberingKind {
    #[default]
    Numeric,
    Alpha,
}

impl BomNumberingKind {
    /// User-facing label; example: `BomNumberingKind::Alpha.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Numeric => "Numeric",
            Self::Alpha => "Alpha",
        }
    }
}

/// Letter case for alphabetic Parts Only numbering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BomAlphaCase {
    #[default]
    Upper,
    Lower,
}

impl BomAlphaCase {
    /// User-facing label; example: `BomAlphaCase::Lower.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Upper => "Upper",
            Self::Lower => "Lower",
        }
    }
}

/// Configuration for the Structured BOM view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructuredViewProperties {
    pub level: StructuredLevel,
    pub min_digits: u8,
    pub delimiter: String,
}

impl Default for StructuredViewProperties {
    fn default() -> Self {
        Self {
            level: StructuredLevel::FirstLevel,
            min_digits: 1,
            delimiter: ".".into(),
        }
    }
}

/// Configuration for the Parts Only BOM view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartsOnlyViewProperties {
    pub numbering: BomNumberingKind,
    pub min_digits: u8,
    pub alpha_case: BomAlphaCase,
}

impl Default for PartsOnlyViewProperties {
    fn default() -> Self {
        Self {
            numbering: BomNumberingKind::Numeric,
            min_digits: 1,
            alpha_case: BomAlphaCase::Upper,
        }
    }
}

/// Column identity in a Bill of Materials table.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BomColumnId {
    Item,
    PartNumber,
    Thumbnail,
    BomStructure,
    UnitQty,
    Qty,
    StockNumber,
    Description,
    Rev,
    Custom(String),
}

impl BomColumnId {
    /// Standard columns shown in Model Data.
    pub fn model_data_columns() -> Vec<Self> {
        vec![
            Self::PartNumber,
            Self::Thumbnail,
            Self::BomStructure,
            Self::UnitQty,
            Self::Qty,
            Self::StockNumber,
            Self::Description,
            Self::Rev,
        ]
    }

    /// Standard columns shown in Structured and Parts Only views.
    pub fn numbered_view_columns() -> Vec<Self> {
        vec![
            Self::Item,
            Self::PartNumber,
            Self::Thumbnail,
            Self::BomStructure,
            Self::UnitQty,
            Self::Qty,
            Self::StockNumber,
            Self::Description,
            Self::Rev,
        ]
    }

    /// Display header for this column; example: `BomColumnId::PartNumber.label()`.
    pub fn label(&self) -> &str {
        match self {
            Self::Item => "Item",
            Self::PartNumber => "Part Number",
            Self::Thumbnail => "Thumbnail",
            Self::BomStructure => "BOM Structure",
            Self::UnitQty => "Unit QTY",
            Self::Qty => "QTY",
            Self::StockNumber => "Stock Number",
            Self::Description => "Description",
            Self::Rev => "REV",
            Self::Custom(name) => name.as_str(),
        }
    }

    /// Default column width in logical pixels.
    pub fn default_width(&self) -> f32 {
        match self {
            Self::Item => 48.,
            Self::PartNumber => 142.,
            Self::Thumbnail => 76.,
            Self::BomStructure => 104.,
            Self::UnitQty => 70.,
            Self::Qty => 48.,
            Self::StockNumber => 100.,
            Self::Description => 112.,
            Self::Rev => 54.,
            Self::Custom(_) => 110.,
        }
    }
}

/// Sort direction for a single BOM sort key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BomSortDirection {
    #[default]
    Ascending,
    Descending,
}

/// One sort key in the BOM Sort dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BomSortKey {
    pub column: Option<BomColumnId>,
    pub direction: BomSortDirection,
}

/// Primary and secondary sort configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BomSortSpec {
    pub keys: [BomSortKey; 3],
}

impl BomSortSpec {
    /// Reset all sort keys to None; example: `spec.clear()`.
    pub fn clear(&mut self) {
        self.keys = Default::default();
    }
}

/// Data type for a custom property column added in BOM.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BomCustomPropertyType {
    #[default]
    Text,
    Date,
    Number,
    YesNo,
}

impl BomCustomPropertyType {
    /// All selectable custom property types in UI order.
    pub const ALL: [Self; 4] = [Self::Text, Self::Date, Self::Number, Self::YesNo];

    /// Display label; example: `BomCustomPropertyType::Text.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Date => "Date",
            Self::Number => "Number",
            Self::YesNo => "Yes or No",
        }
    }
}

/// One custom property column definition.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BomCustomPropertyColumn {
    pub name: String,
    pub data_type: BomCustomPropertyType,
}

/// File format offered in the BOM Export save dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BomExportFileFormat {
    #[default]
    SpreadsheetWorkbook,
    TabDelimitedText,
    Csv,
}

impl BomExportFileFormat {
    /// All formats offered by the BOM Export save window.
    pub const ALL: [Self; 3] = [Self::SpreadsheetWorkbook, Self::TabDelimitedText, Self::Csv];

    /// User-facing file type filter label.
    pub fn label(self) -> &'static str {
        match self {
            Self::SpreadsheetWorkbook => "Spreadsheet Workbook (*.xlsx)",
            Self::TabDelimitedText => "Tab-Delimited Text (*.txt)",
            Self::Csv => "CSV (Comma delimited) (*.csv)",
        }
    }

    /// Whether spreadsheet-only controls (Table Name, formatting, Starting cell, Template) are enabled.
    pub fn supports_spreadsheet_options(self) -> bool {
        self == Self::SpreadsheetWorkbook
    }
}

/// Configurable BOM export options shared across spreadsheet and text exports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BomExportOptions {
    pub columns: Vec<(BomColumnId, bool)>,
    pub apply_cell_formatting: bool,
    pub force_cell_to_text: bool,
    pub autofit_column_width: bool,
    pub starting_cell: String,
    pub template_path: String,
}

impl Default for BomExportOptions {
    fn default() -> Self {
        let columns = BomColumnId::numbered_view_columns()
            .into_iter()
            .map(|col| (col, true))
            .collect();
        Self {
            columns,
            apply_cell_formatting: false,
            force_cell_to_text: false,
            autofit_column_width: false,
            starting_cell: "A1".into(),
            template_path: String::new(),
        }
    }
}

/// Component occurrence metadata projected from the active assembly document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BomSourceComponent {
    pub occurrence_name: String,
    pub component_path: String,
    pub part_number: String,
    pub stock_number: String,
    pub description: String,
    pub revision: String,
    pub bom_structure: String,
    pub unit_qty: String,
    pub qty: u32,
    pub suppressed: bool,
    pub virtual_: bool,
    pub children: Vec<BomSourceComponent>,
}

/// One display row in a BOM table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BomRow {
    pub item: String,
    pub part_number: String,
    pub thumbnail: String,
    pub bom_structure: String,
    pub unit_qty: String,
    pub qty: u32,
    pub stock_number: String,
    pub description: String,
    pub rev: String,
    pub virtual_: bool,
    pub custom_values: BTreeMap<String, String>,
}

impl BomRow {
    /// Read the cell display string for a column; example: `row.cell_text(&BomColumnId::PartNumber)`.
    pub fn cell_text(&self, column: &BomColumnId) -> String {
        match column {
            BomColumnId::Item => self.item.clone(),
            BomColumnId::PartNumber => self.part_number.clone(),
            BomColumnId::Thumbnail => self.thumbnail.clone(),
            BomColumnId::BomStructure => self.bom_structure.clone(),
            BomColumnId::UnitQty => self.unit_qty.clone(),
            BomColumnId::Qty => self.qty.to_string(),
            BomColumnId::StockNumber => self.stock_number.clone(),
            BomColumnId::Description => self.description.clone(),
            BomColumnId::Rev => self.rev.clone(),
            BomColumnId::Custom(name) => self.custom_values.get(name).cloned().unwrap_or_default(),
        }
    }
}
