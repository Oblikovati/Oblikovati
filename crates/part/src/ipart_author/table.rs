// SPDX-License-Identifier: GPL-2.0-only
//! The table in the document: read it, store it, and use the values of one member.

use super::{TABLE_VALUE, draft::IpartDraft, tool::IpartAuthor};
use crate::{
    document::PartDocument,
    feature::FeatureId,
    ipart_factory::{IpartColumnKind, IpartFactory, suppression_text},
};
use oblikovati_api::types::VariantValue;
use oblikovati_command_core::{InteractiveTool, PanelValue};
use oblikovati_foundation::{DESIGN_TRACKING, Document, DomainError};
use std::collections::BTreeMap;

impl PartDocument {
    /// The editor of the member table, with a new table when the part has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Bolt");
    /// assert_eq!(part.ipart_author().panel_spec().title, "iPart Author");
    /// ```
    pub fn ipart_author(&self) -> Box<dyn InteractiveTool> {
        Box::new(IpartAuthor::new(IpartDraft::of(self)))
    }

    /// Store the table that the editor made, and use the values of its active member.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Bolt");
    /// let values = part.ipart_author().commit_values();
    /// part.adopt_ipart_table(&values).unwrap();
    /// assert_eq!(part.ipart_factory().unwrap().members[0].member_name, "Bolt-01");
    /// ```
    pub fn adopt_ipart_table(
        &mut self,
        values: &BTreeMap<String, PanelValue>,
    ) -> Result<(), DomainError> {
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
        let columns = table.columns.iter();
        let shown = columns.map(|column| (column.id.clone(), self.shown_value(&column.kind)));
        let shown: Vec<_> = shown.collect();
        let active = table.active_member;
        for (column, value) in shown {
            match value {
                None => {
                    table.remove_column(&column);
                }
                Some(None) => {}
                Some(Some(value)) => {
                    let mut rows = table.members.iter_mut();
                    if let Some(row) = rows.find(|row| row.id == active) {
                        row.values.insert(column, value);
                    }
                }
            }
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
        match &property.value {
            VariantValue::String(text) => Some(text.clone()),
            other => Some(format!("{other:?}")),
        }
    }

    fn use_table(&mut self, table: IpartFactory) -> Result<(), DomainError> {
        table.validate().map_err(refused)?;
        let active = table.active().cloned();
        let row = active.ok_or_else(|| {
            refused(format!(
                "active member {}: expected a row",
                table.active_member
            ))
        })?;
        let mut parameters = self.parameters().clone();
        let mut properties = vec![(DESIGN_TRACKING, "Part Number", row.part_number.clone())];
        for column in &table.columns {
            let Some(value) = row.values.get(&column.id) else {
                continue;
            };
            match &column.kind {
                IpartColumnKind::Parameter { parameter_id } => parameters
                    .set_source(*parameter_id, value)
                    .map_err(|cause| refused(format!("{} {value:?}: {cause}", column.header)))?,
                IpartColumnKind::Property { set, name } => {
                    properties.push((set, name, value.clone()));
                }
                // The evaluation reads these from the table.
                IpartColumnKind::Suppression { .. } | IpartColumnKind::Other { .. } => {}
            }
        }
        for (set, name, value) in properties {
            let sheet = &mut self.base_mut().metadata_mut().properties;
            let stored = sheet.put(set, name, VariantValue::String(value));
            stored.map_err(|cause| refused(cause.to_string()))?;
        }
        self.set_ipart_factory(Some(table.clone()));
        self.replace_parameters(parameters)
    }
}

pub(super) fn refused(expected: impl Into<String>) -> DomainError {
    DomainError::Validation {
        subject: "iPart".into(),
        expected: expected.into(),
    }
}
