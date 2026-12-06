// SPDX-License-Identifier: GPL-2.0-only
//! Persisted drawing general table definition, sorting, column reordering, and document CRUD.
pub use super::general_table_types::{
    TableAutoWrapMode, TableColumnUnitFormat, TableDecimalMarker, TableDirection,
    TableHeadingPlacement, TableJustification, TableLengthUnit, TableNumberFormat, TableUnitType,
    TableWrapDirection,
};
use super::{
    DrawingAnnotationDefinition, DrawingDocument, DrawingError, validation::require_label,
};
use serde::{Deserialize, Serialize};

/// Column metadata in a drawing general table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnDefinition {
    pub id: usize,
    pub heading: String,
    #[serde(default = "default_column_width_mm")]
    pub width_mm: f64,
    #[serde(default)]
    pub heading_justification: TableJustification,
    #[serde(default)]
    pub value_justification: TableJustification,
    #[serde(default = "default_true")]
    pub use_default_formatting: bool,
    #[serde(default)]
    pub unit_format: TableColumnUnitFormat,
}

/// A single data row in a drawing general table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableRowDefinition {
    pub cells: Vec<String>,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub wrap_at_row: bool,
    #[serde(default)]
    pub source_derived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_key: Option<usize>,
    #[serde(default)]
    pub static_value: bool,
}

/// Backing data source for a drawing general table.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TableDataSource {
    #[default]
    Empty,
    Csv {
        path: String,
        use_first_row_as_headers: bool,
        #[serde(default)]
        last_snapshot: Vec<Vec<String>>,
    },
}

/// Sort key specification used by Sort Table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableSortKey {
    pub column_index: usize,
    pub ascending: bool,
}

/// Complete persisted definition of a drawing general table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingGeneralTableDefinition {
    pub name: String,
    pub origin_mm: [f64; 2],
    #[serde(default = "default_title")]
    pub title: String,
    #[serde(default = "default_true")]
    pub show_title: bool,
    #[serde(default = "default_text_style")]
    pub title_text_style: String,
    #[serde(default = "default_text_style")]
    pub header_text_style: String,
    #[serde(default = "default_text_style")]
    pub data_text_style: String,
    #[serde(default)]
    pub direction: TableDirection,
    #[serde(default)]
    pub heading_placement: TableHeadingPlacement,
    #[serde(default = "default_line_spacing")]
    pub line_spacing: f64,
    #[serde(default)]
    pub wrap_direction: TableWrapDirection,
    #[serde(default)]
    pub auto_wrap_enabled: bool,
    #[serde(default)]
    pub auto_wrap_mode: TableAutoWrapMode,
    #[serde(default = "default_auto_wrap_count")]
    pub auto_wrap_count: u32,
    #[serde(default)]
    pub rotation_deg: i32,
    #[serde(default)]
    pub source: TableDataSource,
    pub columns: Vec<TableColumnDefinition>,
    #[serde(default)]
    pub rows: Vec<TableRowDefinition>,
}

fn default_true() -> bool {
    true
}
fn default_title() -> String {
    "TABLE".into()
}
fn default_text_style() -> String {
    "Note Text (ISO)".into()
}
fn default_line_spacing() -> f64 {
    1.0
}
fn default_column_width_mm() -> f64 {
    28.0
}
fn default_auto_wrap_count() -> u32 {
    20
}

impl DrawingGeneralTableDefinition {
    /// Construct an empty general table with `column_count` columns and `row_count` blank rows.
    pub fn empty(
        name: impl Into<String>,
        origin_mm: [f64; 2],
        column_count: usize,
        row_count: usize,
    ) -> Self {
        let cols = column_count.max(1);
        let columns = (0..cols)
            .map(|idx| TableColumnDefinition {
                id: idx,
                heading: format!("Column {}", idx + 1),
                width_mm: default_column_width_mm(),
                heading_justification: TableJustification::Center,
                value_justification: TableJustification::Left,
                use_default_formatting: true,
                unit_format: TableColumnUnitFormat::default(),
            })
            .collect();
        let rows = (0..row_count)
            .map(|_| TableRowDefinition {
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
            title: default_title(),
            show_title: true,
            title_text_style: default_text_style(),
            header_text_style: default_text_style(),
            data_text_style: default_text_style(),
            direction: TableDirection::TopDown,
            heading_placement: TableHeadingPlacement::Top,
            line_spacing: default_line_spacing(),
            wrap_direction: TableWrapDirection::Right,
            auto_wrap_enabled: false,
            auto_wrap_mode: TableAutoWrapMode::MaximumRows,
            auto_wrap_count: default_auto_wrap_count(),
            rotation_deg: 0,
            source: TableDataSource::Empty,
            columns,
            rows,
        }
    }

    pub fn source_filename(&self) -> Option<String> {
        match &self.source {
            TableDataSource::Empty => None,
            TableDataSource::Csv { path, .. } => std::path::Path::new(path)
                .file_name()
                .and_then(std::ffi::OsStr::to_str)
                .map(str::to_owned),
        }
    }

    pub fn csv_path(&self) -> Option<&str> {
        match &self.source {
            TableDataSource::Empty => None,
            TableDataSource::Csv { path, .. } => Some(path.as_str()),
        }
    }

    pub fn browser_label(&self) -> String {
        match self.source_filename() {
            Some(file) => format!("{} ({file})", self.name),
            None => self.name.clone(),
        }
    }

    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("general table name", &self.name)?;
        if !self.origin_mm[0].is_finite() || !self.origin_mm[1].is_finite() {
            return Err(DrawingError(
                "general table origin: expected finite sheet coordinates".into(),
            ));
        }
        if self.columns.is_empty() {
            return Err(DrawingError(
                "general table columns: expected at least one column".into(),
            ));
        }
        Ok(())
    }

    /// Move column at `index` one slot earlier, keeping every row's cell values aligned.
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

    /// Move column at `index` one slot later, keeping every row's cell values aligned.
    pub fn move_column_down(&mut self, index: usize) -> bool {
        if index + 1 >= self.columns.len() {
            return false;
        }
        self.move_column_up(index + 1)
    }

    /// Insert a new blank local row immediately after `after_row_index` (or at the end).
    pub fn insert_row_after(&mut self, after_row_index: usize) {
        let insert_at = (after_row_index + 1).min(self.rows.len());
        self.rows.insert(
            insert_at,
            TableRowDefinition {
                cells: vec![String::new(); self.columns.len()],
                visible: true,
                wrap_at_row: false,
                source_derived: false,
                source_key: None,
                static_value: false,
            },
        );
    }

    /// Remove a row if it is not source-derived.
    pub fn remove_row(&mut self, index: usize) -> bool {
        if let Some(row) = self.rows.get(index)
            && !row.source_derived
        {
            self.rows.remove(index);
            return true;
        }
        false
    }

    /// Sort data rows in place according to ordered sort keys.
    pub fn sort_rows(&mut self, keys: &[TableSortKey]) {
        if keys.is_empty() {
            return;
        }
        self.rows.sort_by(|a, b| {
            for key in keys {
                let va = a
                    .cells
                    .get(key.column_index)
                    .map(String::as_str)
                    .unwrap_or("");
                let vb = b
                    .cells
                    .get(key.column_index)
                    .map(String::as_str)
                    .unwrap_or("");
                let ord = match (va.parse::<f64>(), vb.parse::<f64>()) {
                    (Ok(na), Ok(nb)) => na.total_cmp(&nb),
                    _ => va.cmp(vb),
                };
                if ord != std::cmp::Ordering::Equal {
                    return if key.ascending { ord } else { ord.reverse() };
                }
            }
            std::cmp::Ordering::Equal
        });
    }

    /// Rotate the table by `delta_deg` (+90 for CW, -90 for CCW).
    pub fn rotate_by(&mut self, delta_deg: i32) {
        self.rotation_deg = (self.rotation_deg + delta_deg).rem_euclid(360);
    }
}

impl DrawingDocument {
    pub fn general_tables_on_sheet(&self, sheet: usize) -> Vec<&DrawingGeneralTableDefinition> {
        let Some(recipe) = self.sheets().get(sheet) else {
            return Vec::new();
        };
        recipe
            .annotations
            .iter()
            .filter_map(|ann| match ann {
                DrawingAnnotationDefinition::GeneralTable(table) => Some(table.as_ref()),
                _ => None,
            })
            .collect()
    }

    pub fn general_table(
        &self,
        sheet: usize,
        name: &str,
    ) -> Option<&DrawingGeneralTableDefinition> {
        self.general_tables_on_sheet(sheet)
            .into_iter()
            .find(|t| t.name == name)
    }

    pub fn next_general_table_name(&self, sheet: usize, base: &str) -> String {
        let Some(recipe) = self.sheets().get(sheet) else {
            return base.to_owned();
        };
        let exists = |candidate: &str| recipe.annotations.iter().any(|ann| ann.name() == candidate);
        if !exists(base) {
            return base.to_owned();
        }
        let mut idx = 2usize;
        loop {
            let candidate = format!("{base}:{idx}");
            if !exists(&candidate) {
                return candidate;
            }
            idx += 1;
        }
    }

    pub fn add_general_table(
        &mut self,
        sheet: usize,
        mut table: DrawingGeneralTableDefinition,
    ) -> Result<String, DrawingError> {
        let base = if table.name.trim().is_empty() {
            "TABLE".to_owned()
        } else {
            table.name.clone()
        };
        table.name = self.next_general_table_name(sheet, &base);
        table.validate()?;
        let name = table.name.clone();
        self.add_annotation_definition(
            sheet,
            DrawingAnnotationDefinition::GeneralTable(Box::new(table)),
        )?;
        Ok(name)
    }

    pub fn update_general_table(
        &mut self,
        sheet: usize,
        table: DrawingGeneralTableDefinition,
    ) -> Result<(), DrawingError> {
        table.validate()?;
        let target = table.name.clone();
        let sheet_recipe = self.sheet_mut(sheet)?;
        let Some(slot) = sheet_recipe.annotations.iter_mut().find(|ann| {
            matches!(ann, DrawingAnnotationDefinition::GeneralTable(existing) if existing.name == target)
        }) else {
            return Err(DrawingError(format!(
                "general table {target:?}: not found on sheet"
            )));
        };
        *slot = DrawingAnnotationDefinition::GeneralTable(Box::new(table));
        Ok(())
    }

    pub fn update_general_tables_for_csv(
        &mut self,
        sheet: usize,
        csv_path: &str,
        content: &str,
    ) -> Result<usize, DrawingError> {
        let sheet_recipe = self.sheet_mut(sheet)?;
        let mut updated = 0usize;
        for ann in &mut sheet_recipe.annotations {
            if let DrawingAnnotationDefinition::GeneralTable(table) = ann
                && table.csv_path() == Some(csv_path)
                && table.apply_csv_update(content)
            {
                updated += 1;
            }
        }
        Ok(updated)
    }

    pub fn delete_general_table(&mut self, sheet: usize, name: &str) -> Result<bool, DrawingError> {
        let sheet_recipe = self.sheet_mut(sheet)?;
        let before = sheet_recipe.annotations.len();
        sheet_recipe.annotations.retain(|ann| {
            !matches!(ann, DrawingAnnotationDefinition::GeneralTable(existing) if existing.name == name)
        });
        Ok(sheet_recipe.annotations.len() < before)
    }
}
