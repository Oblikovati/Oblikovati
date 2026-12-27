// SPDX-License-Identifier: GPL-2.0-only
//! The table in the document: read it, store it, and use the values of one member.

use super::{TABLE_VALUE, draft::IpartDraft, tool::IpartAuthor};
use crate::{
    document::PartDocument,
    document_editor::{EditorTool, EditorValues},
    feature::FeatureId,
    ipart_factory::{IpartColumnKind, IpartFactory, IpartMember, suppression_text},
};
use oblikovati_api::types::VariantValue;
use oblikovati_command_core::{InteractiveTool, PanelValue};
use oblikovati_foundation::{DESIGN_TRACKING, Document, DomainError};
use oblikovati_parameters::ParameterSheet;

impl PartDocument {
    /// The editor of the member table, with a new table when the part has none.
    pub(crate) fn ipart_author(&self) -> Box<dyn InteractiveTool> {
        Box::new(EditorTool(IpartAuthor::new(IpartDraft::of(self))))
    }

    /// Store the table that the editor made, and use the values of its active member.
    pub(crate) fn adopt_ipart_table(&mut self, values: &EditorValues) -> Result<(), DomainError> {
        let Some(PanelValue::Text(table)) = values.get(TABLE_VALUE) else {
            return Err(refused(format!(
                "values {:?}: expected the member table in {TABLE_VALUE:?}",
                values.keys()
            )));
        };
        let table: IpartFactory = serde_json::from_str(table)
            .map_err(|cause| refused(format!("table {table:?}: expected a table: {cause}")))?;
        self.use_table(table)
    }

    /// Make another member of the table the active one: its values drive the part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Bolt");
    /// let refused = part.activate_ipart_member(2).unwrap_err().to_string();
    /// assert!(refused.contains("expected a part with a member table"));
    /// ```
    pub fn activate_ipart_member(&mut self, member: u64) -> Result<(), DomainError> {
        let table = self.current_table();
        let mut table = table.ok_or_else(|| {
            refused(format!(
                "member {member}: expected a part with a member table"
            ))
        })?;
        table.activate(member).map_err(refused)?;
        self.use_table(table)
    }

    /// The members of the table: identity, name, and whether the member is active.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Bolt");
    /// assert!(part.ipart_members().is_empty());
    /// ```
    pub fn ipart_members(&self) -> Vec<(u64, String, bool)> {
        let table = self.ipart_factory().into_iter();
        let rows = table.flat_map(|table| table.members.iter().map(move |row| (table, row)));
        rows.map(|(table, row)| {
            (
                row.id,
                row.member_name.clone(),
                row.id == table.active_member,
            )
        })
        .collect()
    }

    /// The stored table with the present values of the part in the row of the active member.
    /// A parameter that the user changed after the last activation is thus not lost, and a
    /// column goes away with its parameter or its feature.
    pub(super) fn current_table(&self) -> Option<IpartFactory> {
        let mut table = self.ipart_factory()?.clone();
        let shown: Vec<_> = table
            .columns
            .iter()
            .map(|column| (column.id.clone(), self.shown_value(&column.kind)))
            .collect();
        let active = table.active_member;
        for (column, value) in shown {
            apply_shown_column(&mut table, active, column, value);
        }
        Some(table)
    }

    /// `None` when the source of the column is gone, `Some(None)` when the part has no value.
    fn shown_value(&self, kind: &IpartColumnKind) -> Option<Option<String>> {
        match kind {
            IpartColumnKind::Parameter { parameter_id } => {
                let parameter = self.parameters().get(*parameter_id)?;
                Some(Some(parameter.source.clone()))
            }
            IpartColumnKind::Suppression { feature_id } => {
                let suppressed = self.feature_suppressed(FeatureId(*feature_id)).ok()?;
                Some(Some(suppression_text(suppressed).to_owned()))
            }
            IpartColumnKind::Property { set, name } => Some(self.property_text(set, name)),
            IpartColumnKind::Other { .. } => Some(None),
        }
    }

    pub(super) fn property_text(&self, set: &str, name: &str) -> Option<String> {
        let property = self.base().metadata().properties.get(set, name)?;
        Some(property.text())
    }

    fn use_table(&mut self, table: IpartFactory) -> Result<(), DomainError> {
        table.validate().map_err(refused)?;
        let row = table.active().cloned().ok_or_else(|| {
            let member = &table.active_member;
            refused(format!("active member {member}: expected a row"))
        })?;
        let parameters = self.row_parameters(&table, &row)?;
        self.put_row_properties(&table, &row)?;
        self.set_ipart_factory(Some(table));
        self.replace_parameters(parameters)
    }

    /// The parameters of the part with the values of `row`.
    fn row_parameters(
        &self,
        table: &IpartFactory,
        row: &IpartMember,
    ) -> Result<ParameterSheet, DomainError> {
        let mut parameters = self.parameters().clone();
        for column in &table.columns {
            let (IpartColumnKind::Parameter { parameter_id }, Some(value)) =
                (&column.kind, row.values.get(&column.id))
            else {
                continue;
            };
            parameters
                .set_source(*parameter_id, value)
                .map_err(|cause| refused(format!("{} {value:?}: {cause}", column.header)))?;
        }
        Ok(parameters)
    }

    /// Store the part number and the property columns of `row`. The evaluation reads the other
    /// columns from the table.
    fn put_row_properties(
        &mut self,
        table: &IpartFactory,
        row: &IpartMember,
    ) -> Result<(), DomainError> {
        let number = (DESIGN_TRACKING, "Part Number", &row.part_number);
        let columns = table.columns.iter().filter_map(|column| {
            let IpartColumnKind::Property { set, name } = &column.kind else {
                return None;
            };
            Some((set.as_str(), name.as_str(), row.values.get(&column.id)?))
        });
        let sheet = &mut self.base_mut().metadata_mut().properties;
        for (set, name, value) in std::iter::once(number).chain(columns) {
            let stored = sheet.put(set, name, VariantValue::String(value.clone()));
            stored.map_err(|cause| refused(cause.to_string()))?;
        }
        Ok(())
    }
}

fn apply_shown_column(
    table: &mut IpartFactory,
    active: u64,
    column: String,
    value: Option<Option<String>>,
) {
    match value {
        None => {
            table.remove_column(&column);
        }
        Some(None) => {}
        Some(Some(value)) => {
            if let Some(row) = table.members.iter_mut().find(|row| row.id == active) {
                row.values.insert(column, value);
            }
        }
    }
}

pub(super) fn refused(expected: impl Into<String>) -> DomainError {
    DomainError::Validation {
        subject: "iPart".into(),
        expected: expected.into(),
    }
}
