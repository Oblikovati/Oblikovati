// SPDX-License-Identifier: GPL-2.0-only
//! Apply a `modelStates.setTable` request to a part.

use super::decode_column;
use crate::{
    document::PartDocument,
    features::wire_helpers::wire_err,
    model_state::{
        ModelStateParameterBase, ModelStateParameterTable, ModelStateParameterValue,
        ModelStatePropertyBase, ModelStatePropertyTable, ModelStatePropertyValue,
        ModelStateRowEdit, ModelStateTableColumn,
    },
};
use oblikovati_api::{
    types::{ModelStatePropertyKey, Variant},
    wire::*,
};
use oblikovati_foundation::{DatumFeatureId, DomainError};
use std::collections::BTreeMap;

const SUBJECT: &str = "modelStates.setTable";

/// The new members of a request, by the key that the client gave to the row.
#[derive(Default)]
pub(super) struct DraftRows(BTreeMap<String, u64>);

impl DraftRows {
    fn add(&mut self, key: &str, member: u64) -> Result<(), DomainError> {
        if key.is_empty() || self.0.insert(key.to_owned(), member).is_some() {
            let detail = format!("draft key {key:?}: expected a unique key that is not empty");
            return Err(wire_err(SUBJECT, detail));
        }
        Ok(())
    }

    /// The member that a row reference names: one of the part, or a row above in this request.
    fn member(&self, row: &ModelStateTableRowRef) -> Result<u64, DomainError> {
        if row.member_id != 0 {
            return Ok(row.member_id);
        }
        let key = &row.draft_key;
        let found = self.0.get(key).copied();
        found.ok_or_else(|| {
            wire_err(
                SUBJECT,
                format!("row {key:?}: expected a member or a draft key"),
            )
        })
    }

    /// The member that each new row became, thus a client can find its own rows again.
    pub(super) fn created_rows(&self) -> Vec<ModelStateTableCreatedRow> {
        let rows = self.0.iter();
        rows.map(|(key, member)| ModelStateTableCreatedRow {
            draft_key: key.clone(),
            member_id: *member,
        })
        .collect()
    }

    /// The reference by which the client knows a member.
    pub(super) fn row_ref(&self, member: u64) -> ModelStateTableRowRef {
        let draft = self.0.iter().find(|(_, id)| **id == member);
        draft.map_or_else(
            || super::row_ref(member),
            |(key, _)| ModelStateTableRowRef {
                member_id: 0,
                draft_key: key.clone(),
            },
        )
    }
}

/// Replace the rows, the given cells and the visible columns. The answer names the new members.
pub(super) fn apply_table_edit(
    doc: &mut PartDocument,
    req: &SetModelStateTableArgs,
) -> Result<DraftRows, DomainError> {
    doc.keep_live_properties()?;
    let drafts = apply_rows(doc, req.rows.as_deref().unwrap_or_default())?;
    let columns = req.columns.as_deref().unwrap_or_default().iter();
    let columns: Vec<_> = columns.map(decode_column).collect::<Result<_, _>>()?;
    let suppressions = req.suppressions.as_deref().unwrap_or_default();
    apply_suppressions(doc, suppressions, &drafts)?;
    apply_parameters(doc, (req, &columns), &drafts)?;
    apply_properties(doc, (req, &columns), &drafts)?;
    let adopted = doc.model_states_mut().set_table_columns(columns);
    adopted.map_err(|cause| wire_err(SUBJECT, cause))?;
    Ok(drafts)
}

fn apply_rows(
    doc: &mut PartDocument,
    rows: &[ModelStateTableRow],
) -> Result<DraftRows, DomainError> {
    let mut drafts = DraftRows::default();
    let mut edits = Vec::with_capacity(rows.len());
    for row in rows {
        edits.push(row_edit(doc, row, &mut drafts)?);
    }
    if !edits.is_empty() {
        let replaced = doc.model_states_mut().replace_rows(&edits);
        replaced.map_err(|cause| wire_err(SUBJECT, cause))?;
    }
    Ok(drafts)
}

fn row_edit(
    doc: &mut PartDocument,
    row: &ModelStateTableRow,
    drafts: &mut DraftRows,
) -> Result<ModelStateRowEdit, DomainError> {
    // The source comes first: a new row cannot be its own source.
    let source = row.source.as_deref().map(|source| drafts.member(source));
    let source = source.transpose()?;
    let mut id = row.ref_.member_id;
    if id == 0 {
        id = doc.allocate_id_wire()?;
        drafts.add(&row.ref_.draft_key, id)?;
    }
    let name = row.name.clone();
    Ok(ModelStateRowEdit { id, name, source })
}

fn apply_suppressions(
    doc: &mut PartDocument,
    columns: &[ModelStateTableSuppression],
    drafts: &DraftRows,
) -> Result<(), DomainError> {
    for column in columns {
        let authored = authored_suppression(doc, column.feature_id)?;
        for cell in column.cells.as_deref().unwrap_or_default() {
            let member = drafts.member(&cell.row)?;
            // A cell without a value has the state of the feature, and then no override stays.
            let suppressed = cell.suppressed.as_deref().copied().unwrap_or(authored);
            doc.model_states_mut()
                .set_suppressed_for(member, column.feature_id, authored, suppressed)
                .map_err(|cause| wire_err(SUBJECT, cause))?;
        }
    }
    Ok(())
}

fn authored_suppression(doc: &PartDocument, feature: u64) -> Result<bool, DomainError> {
    let mut features = doc.features().features().iter();
    let found = features.find(|own| own.id() == DatumFeatureId(feature));
    let missing = || {
        wire_err(
            SUBJECT,
            format!("feature {feature}: expected a feature of the part"),
        )
    };
    Ok(found.ok_or_else(missing)?.suppressed())
}

type TableRequest<'a> = (&'a SetModelStateTableArgs, &'a [ModelStateTableColumn]);

fn apply_parameters(
    doc: &mut PartDocument,
    (req, columns): TableRequest<'_>,
    drafts: &DraftRows,
) -> Result<(), DomainError> {
    let table = doc.model_states().parameter_table();
    let (mut bases, mut values) = (table.bases().to_vec(), table.values().to_vec());
    for column in req.parameters.as_deref().unwrap_or_default() {
        add_parameter_base(doc, column.parameter_id, &column.base, &mut bases)?;
        put_expressions(column, drafts, &mut values)?;
    }
    for column in columns {
        if let ModelStateTableColumn::Parameter(id) = column {
            add_parameter_base(doc, *id, "", &mut bases)?;
        }
    }
    doc.model_states_mut()
        .set_parameter_table(ModelStateParameterTable::new(bases, values))
        .map_err(|cause| wire_err(SUBJECT, cause))
}

/// Keep the expression that the members without their own one use.
fn add_parameter_base(
    doc: &PartDocument,
    parameter: u64,
    given: &str,
    bases: &mut Vec<ModelStateParameterBase>,
) -> Result<(), DomainError> {
    if bases.iter().any(|base| base.parameter == parameter) {
        return Ok(());
    }
    let missing = || format!("parameter {parameter}: expected a parameter of the part");
    let own = doc.parameters().get(parameter);
    let own = own.ok_or_else(|| wire_err(SUBJECT, missing()))?;
    let expression = if given.is_empty() { &own.source } else { given };
    bases.push(ModelStateParameterBase {
        parameter,
        expression: expression.to_owned(),
    });
    Ok(())
}

fn put_expressions(
    column: &ModelStateTableParameter,
    drafts: &DraftRows,
    values: &mut Vec<ModelStateParameterValue>,
) -> Result<(), DomainError> {
    let parameter = column.parameter_id;
    for cell in column.cells.as_deref().unwrap_or_default() {
        let member = drafts.member(&cell.row)?;
        values.retain(|value| value.member != member || value.parameter != parameter);
        let expression = cell.expression.as_deref().cloned();
        values.extend(expression.map(|expression| ModelStateParameterValue {
            member,
            parameter,
            expression,
        }));
    }
    Ok(())
}

fn apply_properties(
    doc: &mut PartDocument,
    (req, columns): TableRequest<'_>,
    drafts: &DraftRows,
) -> Result<(), DomainError> {
    let table = doc.model_states().property_table();
    let (mut bases, mut values) = (table.bases().to_vec(), table.values().to_vec());
    for column in req.properties.as_deref().unwrap_or_default() {
        add_property_base(doc, &column.property, column.base.as_deref(), &mut bases);
        put_property_values(column, drafts, &mut values)?;
    }
    for column in columns {
        if let ModelStateTableColumn::Property(key) = column {
            add_property_base(doc, key, None, &mut bases);
        }
    }
    let table = ModelStatePropertyTable::new(Vec::new(), values).with_bases(bases);
    let kept = doc.model_states_mut().set_property_table(table);
    kept.map_err(|cause| wire_err(SUBJECT, cause))
}

/// Keep the value that the members without their own one use.
fn add_property_base(
    doc: &PartDocument,
    key: &ModelStatePropertyKey,
    given: Option<&Variant>,
    bases: &mut Vec<ModelStatePropertyBase>,
) {
    if bases.iter().any(|base| base.property == *key) {
        return;
    }
    bases.push(ModelStatePropertyBase {
        property: key.clone(),
        value: given.cloned().or_else(|| doc.property_variant(key)),
    });
}

fn put_property_values(
    column: &ModelStateTableProperty,
    drafts: &DraftRows,
    values: &mut Vec<ModelStatePropertyValue>,
) -> Result<(), DomainError> {
    let property = &column.property;
    for cell in column.cells.as_deref().unwrap_or_default() {
        let member = drafts.member(&cell.row)?;
        values.retain(|value| value.member != member || value.property != *property);
        let value = cell.value.as_deref().cloned();
        values.extend(value.map(|value| ModelStatePropertyValue {
            member,
            property: property.clone(),
            value,
        }));
    }
    Ok(())
}
