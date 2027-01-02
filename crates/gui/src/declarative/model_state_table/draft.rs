// SPDX-License-Identifier: GPL-2.0-only
//! The table of the model states while a user edits it. The host gets it as one change (#4429).

use super::columns::ColumnKey;
use oblikovati_api::types::{Variant, VariantValue};
use oblikovati_api::wire::{
    ModelStateTableParameterCell, ModelStateTablePropertyCell, ModelStateTableRow,
    ModelStateTableRowRef, ModelStateTableSuppressionCell, ModelStateTableVerification,
    ModelStateTableView, SetModelStateTableArgs,
};

pub(super) const SUPPRESS: &str = "Suppress";
pub(super) const COMPUTE: &str = "Compute";

/// Why a cell has the color of a warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CellFault {
    DuplicateName,
    EmptyName,
    Unevaluable,
}

impl CellFault {
    pub(super) fn text(self) -> &'static str {
        match self {
            Self::DuplicateName => "Duplicate name",
            Self::EmptyName => "Empty name",
            Self::Unevaluable => "Unevaluable",
        }
    }
}

/// The edited copy of the table.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TableDraft {
    pub(super) table: ModelStateTableView,
    /// The number of rows that the user inserted; each one needs its own key.
    inserted: usize,
}

impl TableDraft {
    pub(super) fn new(table: ModelStateTableView) -> Self {
        Self { table, inserted: 0 }
    }

    pub(super) fn rows(&self) -> &[ModelStateTableRow] {
        self.table.rows.as_deref().unwrap_or_default()
    }

    pub(super) fn columns(&self) -> Vec<ColumnKey> {
        let columns = self.table.columns.iter().flatten();
        columns.filter_map(ColumnKey::from_wire).collect()
    }

    pub(super) fn is_active(&self, row: &ModelStateTableRowRef) -> bool {
        row.member_id != 0 && row.member_id == self.table.active_member_id
    }

    pub(super) fn active_row(&self) -> ModelStateTableRowRef {
        ModelStateTableRowRef {
            member_id: self.table.active_member_id,
            ..Default::default()
        }
    }

    pub(super) fn rename(&mut self, row: &ModelStateTableRowRef, name: &str) {
        let rows = self.table.rows.iter_mut().flatten();
        for found in rows.filter(|it| it.ref_ == *row) {
            found.name = name.trim().to_owned();
        }
    }

    pub(super) fn add_column(&mut self, key: &ColumnKey) {
        if self.columns().contains(key) {
            return;
        }
        key.ensure_cells(&mut self.table);
        self.table
            .columns
            .get_or_insert_default()
            .push(key.to_wire());
    }

    /// The values of the column stay in the table, thus the user can show it again.
    pub(super) fn remove_column(&mut self, key: &ColumnKey) {
        let columns = self.table.columns.get_or_insert_default();
        columns.retain(|column| ColumnKey::from_wire(column).as_ref() != Some(key));
    }

    /// The text of one cell: the value of the row, or else the value of the document.
    pub(super) fn cell(&self, row: &ModelStateTableRowRef, key: &ColumnKey) -> String {
        match key {
            ColumnKey::Property { .. } => self.property_cell(row, key),
            ColumnKey::Suppression(id) => self.suppression_cell(row, *id),
            ColumnKey::Parameter(id) => self.parameter_cell(row, *id),
        }
    }

    fn property_cell(&self, row: &ModelStateTableRowRef, key: &ColumnKey) -> String {
        let mut properties = self.table.properties.iter().flatten();
        let Some(found) = properties.find(|it| key.is_property(&it.property)) else {
            return String::new();
        };
        let mut cells = found.cells.iter().flatten();
        let own = cells.find(|cell| cell.row == *row);
        let own = own.and_then(|cell| cell.value.as_deref());
        own.or(found.base.as_deref()).map_or(String::new(), shown)
    }

    fn suppression_cell(&self, row: &ModelStateTableRowRef, id: u64) -> String {
        let mut features = self.table.suppressions.iter().flatten();
        let found = features.find(|it| it.feature_id == id);
        let mut choices = self.table.available_features.iter().flatten();
        let choice = choices.find(|it| it.id == id);
        let base = choice.is_some_and(|it| it.base_suppressed);
        let mut cells = found.iter().flat_map(|it| it.cells.iter().flatten());
        let own = cells.find(|cell| cell.row == *row);
        let own = own.and_then(|cell| cell.suppressed.as_deref().copied());
        let is_suppressed = own.unwrap_or(found.map_or(base, |it| it.base));
        if is_suppressed { SUPPRESS } else { COMPUTE }.to_owned()
    }

    /// A parameter that is not in the table has the equation of the document.
    fn parameter_cell(&self, row: &ModelStateTableRowRef, id: u64) -> String {
        let mut parameters = self.table.parameters.iter().flatten();
        let Some(found) = parameters.find(|it| it.parameter_id == id) else {
            let mut choices = self.table.available_parameters.iter().flatten();
            let choice = choices.find(|it| it.id == id);
            return choice.map_or(String::new(), |it| it.base_expression.clone());
        };
        let mut cells = found.cells.iter().flatten();
        let own = cells.find(|cell| cell.row == *row);
        let own = own.and_then(|cell| cell.expression.as_deref());
        own.unwrap_or(&found.base).clone()
    }

    pub(super) fn set_cell(&mut self, row: &ModelStateTableRowRef, key: &ColumnKey, text: &str) {
        key.ensure_cells(&mut self.table);
        match key {
            ColumnKey::Property { .. } => self.set_property(row, key, text),
            ColumnKey::Suppression(id) => self.set_suppression(row, *id, text == SUPPRESS),
            ColumnKey::Parameter(id) => self.set_parameter(row, *id, text.trim()),
        }
    }

    fn set_property(&mut self, row: &ModelStateTableRowRef, key: &ColumnKey, text: &str) {
        let mut properties = self.table.properties.iter_mut().flatten();
        let Some(found) = properties.find(|it| key.is_property(&it.property)) else {
            return;
        };
        let value = Variant {
            value: VariantValue::String(text.to_owned()),
            unit: String::new(),
        };
        let cells = found.cells.get_or_insert_default();
        cells.retain(|cell| cell.row != *row);
        cells.push(ModelStateTablePropertyCell {
            row: row.clone(),
            value: Some(Box::new(value)),
        });
    }

    fn set_suppression(&mut self, row: &ModelStateTableRowRef, id: u64, is_suppressed: bool) {
        let mut features = self.table.suppressions.iter_mut().flatten();
        let Some(found) = features.find(|it| it.feature_id == id) else {
            return;
        };
        let cells = found.cells.get_or_insert_default();
        cells.retain(|cell| cell.row != *row);
        cells.push(ModelStateTableSuppressionCell {
            row: row.clone(),
            suppressed: Some(Box::new(is_suppressed)),
        });
    }

    fn set_parameter(&mut self, row: &ModelStateTableRowRef, id: u64, text: &str) {
        let mut parameters = self.table.parameters.iter_mut().flatten();
        let Some(found) = parameters.find(|it| it.parameter_id == id) else {
            return;
        };
        let cells = found.cells.get_or_insert_default();
        cells.retain(|cell| cell.row != *row);
        cells.push(ModelStateTableParameterCell {
            row: row.clone(),
            expression: Some(Box::new(text.to_owned())),
        });
    }

    /// Put a copy of the row after it, with a name that no other row has.
    pub(super) fn insert_after(&mut self, row: &ModelStateTableRowRef) {
        let Some(place) = self.rows().iter().position(|it| it.ref_ == *row) else {
            return;
        };
        self.inserted += 1;
        let created = ModelStateTableRowRef {
            draft_key: format!("new-{}", self.inserted),
            ..Default::default()
        };
        self.copy_cells(row, &created);
        let new_row = ModelStateTableRow {
            ref_: created,
            name: self.free_name(),
            source: Some(Box::new(row.clone())),
        };
        let rows = self.table.rows.get_or_insert_default();
        rows.insert(place + 1, new_row);
    }

    fn free_name(&self) -> String {
        let is_free = |name: &String| self.rows().iter().all(|row| row.name != *name);
        let mut names = (1..).map(|number| format!("Model State{number}"));
        names.find(is_free).unwrap_or_default()
    }

    fn copy_cells(&mut self, from: &ModelStateTableRowRef, to: &ModelStateTableRowRef) {
        for property in self.table.properties.iter_mut().flatten() {
            copy_row(&mut property.cells, from, to, |cell| &mut cell.row);
        }
        for feature in self.table.suppressions.iter_mut().flatten() {
            copy_row(&mut feature.cells, from, to, |cell| &mut cell.row);
        }
        for parameter in self.table.parameters.iter_mut().flatten() {
            copy_row(&mut parameter.cells, from, to, |cell| &mut cell.row);
        }
    }

    /// The Primary member is always the first row, and it stays.
    pub(super) fn can_delete(&self, row: &ModelStateTableRowRef) -> bool {
        self.rows().iter().skip(1).any(|it| it.ref_ == *row)
    }

    pub(super) fn delete_row(&mut self, row: &ModelStateTableRowRef) {
        if !self.can_delete(row) {
            return;
        }
        let gone = self.rows().iter().find(|it| it.ref_ == *row).cloned();
        let source = gone.and_then(|gone| gone.source);
        let source = source.or_else(|| Some(Box::new(self.rows()[0].ref_.clone())));
        let rows = self.table.rows.get_or_insert_default();
        rows.retain(|it| it.ref_ != *row);
        for copy in rows
            .iter_mut()
            .filter(|it| it.source.as_deref() == Some(row))
        {
            copy.source.clone_from(&source);
        }
        self.delete_cells(row);
    }

    fn delete_cells(&mut self, row: &ModelStateTableRowRef) {
        for property in self.table.properties.iter_mut().flatten() {
            property
                .cells
                .iter_mut()
                .for_each(|cells| cells.retain(|it| it.row != *row));
        }
        for feature in self.table.suppressions.iter_mut().flatten() {
            feature
                .cells
                .iter_mut()
                .for_each(|cells| cells.retain(|it| it.row != *row));
        }
        for parameter in self.table.parameters.iter_mut().flatten() {
            parameter
                .cells
                .iter_mut()
                .for_each(|cells| cells.retain(|it| it.row != *row));
        }
    }

    pub(super) fn name_fault(&self, row: &ModelStateTableRow) -> Option<CellFault> {
        if row.name.is_empty() {
            return Some(CellFault::EmptyName);
        }
        let same = self.rows().iter().filter(|it| it.name == row.name);
        (same.count() > 1).then_some(CellFault::DuplicateName)
    }

    /// The first name that more than one row has.
    pub(super) fn duplicate_name(&self) -> Option<&str> {
        let is_double =
            |row: &&ModelStateTableRow| self.name_fault(row) == Some(CellFault::DuplicateName);
        self.rows()
            .iter()
            .find(is_double)
            .map(|row| row.name.as_str())
    }

    /// Keep the first row of each name.
    pub(super) fn delete_duplicates(&mut self) {
        let mut names = std::collections::BTreeSet::new();
        let is_double = |row: &&ModelStateTableRow| !names.insert(row.name.clone());
        let doubles: Vec<_> = self.rows().iter().filter(is_double).cloned().collect();
        for row in doubles {
            self.delete_row(&row.ref_);
        }
    }

    /// The host refused the equation that is in this cell now. An old answer does not count.
    pub(super) fn cell_fault(
        &self,
        row: &ModelStateTableRowRef,
        key: &ColumnKey,
        check: Option<&ModelStateTableVerification>,
    ) -> Option<CellFault> {
        let ColumnKey::Parameter(id) = key else {
            return None;
        };
        let text = self.cell(row, key);
        let mut refused = check?.diagnostics.iter().flatten();
        let is_it = refused.any(|fault| {
            fault.parameter_id == *id
                && fault.row.as_deref() == Some(row)
                && fault.expression == text
        });
        (is_it || text.is_empty()).then_some(CellFault::Unevaluable)
    }

    /// The change that the host adopts, or refuses, as one edit.
    pub(super) fn request(&self) -> SetModelStateTableArgs {
        let table = &self.table;
        SetModelStateTableArgs {
            expected_generation: table.generation,
            rows: table.rows.clone(),
            columns: table.columns.clone(),
            properties: table.properties.clone(),
            suppressions: table.suppressions.clone(),
            parameters: table.parameters.clone(),
        }
    }
}

fn copy_row<C: Clone>(
    cells: &mut Option<Vec<C>>,
    from: &ModelStateTableRowRef,
    to: &ModelStateTableRowRef,
    row: fn(&mut C) -> &mut ModelStateTableRowRef,
) {
    let cells = cells.get_or_insert_default();
    let own = cells.iter_mut().find_map(|cell| {
        let is_own = row(cell) == from;
        is_own.then(|| cell.clone())
    });
    cells.extend(own.map(|mut cell| {
        row(&mut cell).clone_from(to);
        cell
    }));
}

fn shown(value: &Variant) -> String {
    match &value.value {
        VariantValue::String(text) => text.clone(),
        VariantValue::Integer(number) => number.to_string(),
        VariantValue::Double(number) => format!("{number} {}", value.unit).trim_end().to_owned(),
        VariantValue::Boolean(is_on) => if *is_on { "Yes" } else { "No" }.to_owned(),
        VariantValue::Bytes(_) | VariantValue::Uninitialized => String::new(),
    }
}
