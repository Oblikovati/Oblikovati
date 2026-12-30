// SPDX-License-Identifier: GPL-2.0-only
//! The answer of `modelStates.getTable`: the cells of all members and the possible columns.

use super::{check::member_values, encode_column, row_ref};
use crate::{
    document::PartDocument,
    ipart_author::property_keys,
    model_state::{ModelStateMembers, ModelStateParameterTable, ModelStatePropertyTable},
};
use oblikovati_api::{
    types::{MODEL_PARAM, ModelStatePropertyKey},
    wire::*,
};
use oblikovati_foundation::DomainError;

pub(super) fn build_table_view(doc: &PartDocument) -> Result<ModelStateTableView, DomainError> {
    let members = &doc.members_with_live_properties()?;
    let columns = members.table_columns().iter().map(encode_column).collect();
    Ok(ModelStateTableView {
        generation: doc.generation(),
        active_member_id: members.active().map_or(1, |member| member.id),
        rows: Some(table_rows(members)),
        columns: Some(columns),
        properties: Some(table_properties(members.property_table())),
        suppressions: Some(table_suppressions(doc, members)),
        parameters: Some(table_parameters(members.parameter_table())),
        available_properties: Some(available_properties(doc, members.property_table())),
        available_features: Some(available_features(doc)),
        available_parameters: Some(available_parameters(doc)),
        evaluations: Some(evaluations(doc, members)),
    })
}

fn table_rows(members: &ModelStateMembers) -> Vec<ModelStateTableRow> {
    let row = |member: &crate::model_state::ModelStateMember| ModelStateTableRow {
        ref_: row_ref(member.id),
        name: member.name.clone(),
        source: None,
    };
    members.list().iter().map(row).collect()
}

fn table_properties(table: &ModelStatePropertyTable) -> Vec<ModelStateTableProperty> {
    let column = |base: &crate::model_state::ModelStatePropertyBase| ModelStateTableProperty {
        property: base.property.clone(),
        base: base.value.clone().map(Box::new),
        cells: Some(property_cells(table, &base.property)),
    };
    table.bases().iter().map(column).collect()
}

fn property_cells(
    table: &ModelStatePropertyTable,
    key: &ModelStatePropertyKey,
) -> Vec<ModelStateTablePropertyCell> {
    let own = table.values().iter().filter(|value| value.property == *key);
    own.map(|value| ModelStateTablePropertyCell {
        row: row_ref(value.member),
        value: Some(Box::new(value.value.clone())),
    })
    .collect()
}

fn table_parameters(table: &ModelStateParameterTable) -> Vec<ModelStateTableParameter> {
    let column = |base: &crate::model_state::ModelStateParameterBase| ModelStateTableParameter {
        parameter_id: base.parameter,
        base: base.expression.clone(),
        cells: Some(parameter_cells(table, base.parameter)),
    };
    table.bases().iter().map(column).collect()
}

fn parameter_cells(
    table: &ModelStateParameterTable,
    parameter: u64,
) -> Vec<ModelStateTableParameterCell> {
    let own = table.values().iter();
    let own = own.filter(|value| value.parameter == parameter);
    own.map(|value| ModelStateTableParameterCell {
        row: row_ref(value.member),
        expression: Some(Box::new(value.expression.clone())),
    })
    .collect()
}

fn table_suppressions(
    doc: &PartDocument,
    members: &ModelStateMembers,
) -> Vec<ModelStateTableSuppression> {
    let features = doc.features().features().iter();
    let column = |feature: &crate::AuthoredFeature<_>| {
        let cells = suppression_cells(members, feature.id().0);
        (!cells.is_empty()).then(|| ModelStateTableSuppression {
            feature_id: feature.id().0,
            base: feature.suppressed(),
            cells: Some(cells),
        })
    };
    features.filter_map(column).collect()
}

fn suppression_cells(
    members: &ModelStateMembers,
    feature: u64,
) -> Vec<ModelStateTableSuppressionCell> {
    let cell = |member: &crate::model_state::ModelStateMember| {
        let own = members.suppression_override(member.id, feature).ok()??;
        Some(ModelStateTableSuppressionCell {
            row: row_ref(member.id),
            suppressed: Some(Box::new(own)),
        })
    };
    members.list().iter().filter_map(cell).collect()
}

/// The usual properties, the ones that the user made, and the ones that the table has already.
fn available_properties(
    doc: &PartDocument,
    table: &ModelStatePropertyTable,
) -> Vec<ModelStateTablePropertyChoice> {
    let mut keys = property_keys(doc);
    for base in table.bases() {
        if !keys.contains(&base.property) {
            keys.push(base.property.clone());
        }
    }
    let choice = |key: ModelStatePropertyKey| ModelStateTablePropertyChoice {
        base: table
            .base(&key)
            .map_or_else(|| doc.property_variant(&key), |base| base.value.clone())
            .map(Box::new),
        property: key,
    };
    keys.into_iter().map(choice).collect()
}

fn available_features(doc: &PartDocument) -> Vec<ModelStateTableFeatureChoice> {
    let features = doc.features().features().iter();
    features
        .map(|feature| ModelStateTableFeatureChoice {
            id: feature.id().0,
            name: feature.name().to_owned(),
            base_suppressed: feature.suppressed(),
        })
        .collect()
}

fn available_parameters(doc: &PartDocument) -> Vec<ModelStateTableParameterChoice> {
    let owners = doc.parameter_features();
    let sheet = doc.parameters();
    let choice = |id: &u64| {
        let own = sheet.get(*id)?;
        let owner = owners.get(id).filter(|_| own.kind == MODEL_PARAM);
        let value = own.current_value();
        let unit = value.map(|it| sheet.units().preferred_name(it.dimension).to_owned());
        Some(ModelStateTableParameterChoice {
            id: *id,
            name: own.name.clone(),
            feature_id: owner.copied().unwrap_or_default(),
            unit: unit.unwrap_or_default(),
            base_expression: own.source.clone(),
        })
    };
    sheet.ids().iter().filter_map(choice).collect()
}

/// The value of each parameter of the table in each member.
fn evaluations(doc: &PartDocument, members: &ModelStateMembers) -> Vec<ModelStateTableEvaluation> {
    let rows = members.list().iter().flat_map(|member| {
        let values = member_values(doc.parameters(), members.parameter_table(), member.id);
        let row = row_ref(member.id);
        values
            .into_iter()
            .map(move |cell| ModelStateTableEvaluation {
                parameter_id: cell.parameter,
                row: row.clone(),
                value: cell.value.clone().unwrap_or_default(),
                failure: cell.value.err().unwrap_or_default(),
            })
    });
    rows.collect()
}
