// SPDX-License-Identifier: GPL-2.0-only
//! Table edit, verification, and view helpers for `modelStates.*` wire handlers.

use super::{decode_column, encode_column, row_ref};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    model_state::{
        ModelStateMembers, ModelStateParameterBase, ModelStateParameterTable,
        ModelStateParameterValue, ModelStateRowEdit,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

fn diag(
    row: Option<ModelStateTableRowRef>,
    message: impl Into<String>,
) -> ModelStateTableDiagnostic {
    ModelStateTableDiagnostic {
        row: row.map(Box::new),
        parameter_id: 0,
        expression: String::new(),
        message: message.into(),
    }
}

fn probe_members(
    candidate: &PartDocument,
    eval: &mut PartEvaluationService,
) -> Vec<ModelStateTableDiagnostic> {
    candidate
        .model_states()
        .list()
        .iter()
        .filter_map(|m| {
            let mut probe = candidate.clone();
            probe
                .set_active_model_state(m.id)
                .and_then(|()| eval.evaluate(&mut probe).map(|_| ()))
                .err()
                .map(|err| diag(Some(row_ref(m.id)), err.to_string()))
        })
        .collect()
}

fn verify_candidate(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    req: &SetModelStateTableArgs,
) -> ModelStateTableVerification {
    let diags = if req.rows.as_deref().unwrap_or_default().is_empty() {
        vec![diag(None, "model-state rows: expected at least Primary")]
    } else {
        let mut candidate = doc.clone();
        match apply_table_edit(&mut candidate, req) {
            Err(err) => vec![diag(None, err.to_string())],
            Ok(()) => probe_members(&candidate, eval),
        }
    };
    let diagnostics = (!diags.is_empty()).then_some(diags);
    ModelStateTableVerification {
        valid: diagnostics.is_none(),
        diagnostics,
    }
}

pub(super) fn handle_verify_table(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let req: SetModelStateTableArgs = decode_json(METHOD_MODEL_STATES_VERIFY_TABLE, json)?;
    if req.expected_generation != 0 && req.expected_generation != doc.generation() {
        let msg = format!(
            "generation {}, expected {}",
            req.expected_generation,
            doc.generation()
        );
        return Err(wire_err("modelStates.verifyTable", msg));
    }
    encode_json(&verify_candidate(doc, eval, &req))
}

fn row_edit_for(
    doc: &mut PartDocument,
    row: &ModelStateTableRow,
    draft_ids: &mut BTreeMap<String, u64>,
) -> Result<ModelStateRowEdit, DomainError> {
    let id = allocate_or_keep_row_id(doc, &row.ref_, draft_ids)?;
    let source = row
        .source
        .as_deref()
        .and_then(|s| (s.member_id != 0).then_some(s.member_id));
    Ok(ModelStateRowEdit {
        id,
        name: row.name.clone(),
        source,
    })
}

fn allocate_or_keep_row_id(
    doc: &mut PartDocument,
    row_ref: &ModelStateTableRowRef,
    draft_ids: &mut BTreeMap<String, u64>,
) -> Result<u64, DomainError> {
    if row_ref.member_id != 0 {
        return Ok(row_ref.member_id);
    }
    let new_id = doc.allocate_id_wire()?;
    draft_ids.insert(row_ref.draft_key.clone(), new_id);
    Ok(new_id)
}

fn collect_row_edits(
    doc: &mut PartDocument,
    rows: &[ModelStateTableRow],
) -> Result<(Vec<ModelStateRowEdit>, BTreeMap<String, u64>), DomainError> {
    let mut draft_ids = BTreeMap::new();
    let edits = rows
        .iter()
        .map(|row| row_edit_for(doc, row, &mut draft_ids))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((edits, draft_ids))
}

pub(super) fn apply_table_edit(
    doc: &mut PartDocument,
    req: &SetModelStateTableArgs,
) -> Result<(), DomainError> {
    let (edits, draft_ids) = collect_row_edits(doc, req.rows.as_deref().unwrap_or_default())?;
    if !edits.is_empty() {
        doc.model_states_mut()
            .replace_rows(&edits)
            .map_err(|e| wire_err("modelStates.setTable", e))?;
    }
    apply_table_cells(doc, req, &draft_ids)?;
    let raw = req.columns.as_deref().unwrap_or_default();
    let cols = raw.iter().filter_map(decode_column).collect();
    doc.model_states_mut()
        .set_table_columns(cols)
        .map_err(|e| wire_err("modelStates.setTable", e))
}

fn resolve_row_id(r: &ModelStateTableRowRef, drafts: &BTreeMap<String, u64>) -> u64 {
    if r.member_id != 0 {
        r.member_id
    } else {
        drafts.get(&r.draft_key).copied().unwrap_or(0)
    }
}

fn apply_suppression_cells(
    doc: &mut PartDocument,
    cols: &[ModelStateTableSuppression],
    drafts: &BTreeMap<String, u64>,
) -> Result<(), DomainError> {
    for col in cols {
        for cell in col.cells.as_deref().unwrap_or_default() {
            let member = resolve_row_id(&cell.row, drafts);
            if let (true, Some(sup)) = (member != 0, cell.suppressed.as_deref().copied()) {
                doc.model_states_mut()
                    .set_suppressed_for(member, col.feature_id, col.base, sup)
                    .map_err(|e| wire_err("modelStates.setTable", e))?;
            }
        }
    }
    Ok(())
}

fn ensure_param_base(
    doc: &PartDocument,
    col: &ModelStateTableParameter,
    bases: &mut Vec<ModelStateParameterBase>,
) {
    if bases.iter().any(|b| b.parameter == col.parameter_id) {
        return;
    }
    let expression = param_base_expression(doc, col);
    bases.push(ModelStateParameterBase {
        parameter: col.parameter_id,
        expression,
    });
}

fn param_base_expression(doc: &PartDocument, col: &ModelStateTableParameter) -> String {
    if !col.base.is_empty() {
        return col.base.clone();
    }
    doc.parameters()
        .get(col.parameter_id)
        .map(|p| p.source.clone())
        .unwrap_or_default()
}

fn apply_param_col(
    doc: &PartDocument,
    col: &ModelStateTableParameter,
    drafts: &BTreeMap<String, u64>,
    bases: &mut Vec<ModelStateParameterBase>,
    values: &mut Vec<ModelStateParameterValue>,
) {
    ensure_param_base(doc, col, bases);
    for cell in col.cells.as_deref().unwrap_or_default() {
        let member = resolve_row_id(&cell.row, drafts);
        if let (true, Some(expr)) = (member != 0, cell.expression.as_deref()) {
            values.retain(|v| !(v.member == member && v.parameter == col.parameter_id));
            values.push(ModelStateParameterValue {
                member,
                parameter: col.parameter_id,
                expression: expr.clone(),
            });
        }
    }
}

fn apply_table_cells(
    doc: &mut PartDocument,
    req: &SetModelStateTableArgs,
    draft_ids: &BTreeMap<String, u64>,
) -> Result<(), DomainError> {
    let sups = req.suppressions.as_deref().unwrap_or_default();
    apply_suppression_cells(doc, sups, draft_ids)?;
    let param_cols = req.parameters.as_deref().unwrap_or_default();
    if param_cols.is_empty() {
        return Ok(());
    }
    let mut bases = doc.model_states().parameter_table().bases().to_vec();
    let mut values = doc.model_states().parameter_table().values().to_vec();
    for col in param_cols {
        apply_param_col(doc, col, draft_ids, &mut bases, &mut values);
    }
    doc.model_states_mut()
        .set_parameter_table(ModelStateParameterTable::new(bases, values))
        .map_err(|e| wire_err("modelStates.setTable", e))
}

fn param_cells_for(
    table: &ModelStateParameterTable,
    parameter: u64,
) -> Vec<ModelStateTableParameterCell> {
    table
        .values()
        .iter()
        .filter(|v| v.parameter == parameter)
        .map(|v| ModelStateTableParameterCell {
            row: row_ref(v.member),
            expression: Some(Box::new(v.expression.clone())),
        })
        .collect()
}

fn table_parameters(members: &ModelStateMembers) -> Vec<ModelStateTableParameter> {
    let table = members.parameter_table();
    table
        .bases()
        .iter()
        .map(|b| ModelStateTableParameter {
            parameter_id: b.parameter,
            base: b.expression.clone(),
            cells: Some(param_cells_for(table, b.parameter)),
        })
        .collect()
}

fn suppression_cells_for(
    members: &ModelStateMembers,
    feature_id: u64,
) -> Vec<ModelStateTableSuppressionCell> {
    members
        .list()
        .iter()
        .filter_map(|m| {
            let sup = members.suppression_override(m.id, feature_id).ok()??;
            Some(ModelStateTableSuppressionCell {
                row: row_ref(m.id),
                suppressed: Some(Box::new(sup)),
            })
        })
        .collect()
}

fn table_suppressions(
    doc: &PartDocument,
    members: &ModelStateMembers,
) -> Vec<ModelStateTableSuppression> {
    doc.features()
        .features()
        .iter()
        .filter_map(|f| {
            let cells = suppression_cells_for(members, f.id().0);
            (!cells.is_empty()).then_some(ModelStateTableSuppression {
                feature_id: f.id().0,
                base: f.suppressed(),
                cells: Some(cells),
            })
        })
        .collect()
}

fn available_features(doc: &PartDocument) -> Vec<ModelStateTableFeatureChoice> {
    doc.features()
        .features()
        .iter()
        .map(|f| ModelStateTableFeatureChoice {
            id: f.id().0,
            name: f.name().to_owned(),
            base_suppressed: f.suppressed(),
        })
        .collect()
}

fn available_parameters(doc: &PartDocument) -> Vec<ModelStateTableParameterChoice> {
    doc.parameters()
        .ids()
        .iter()
        .filter_map(|&pid| doc.parameters().get(pid).map(|p| (pid, p)))
        .map(|(id, p)| ModelStateTableParameterChoice {
            id,
            name: p.name.clone(),
            feature_id: 0,
            unit: p
                .current_value()
                .map(|q| doc.parameters().units().preferred_name(q.dimension).into())
                .unwrap_or_default(),
            base_expression: p.source.clone(),
        })
        .collect()
}

fn table_rows(members: &ModelStateMembers) -> Vec<ModelStateTableRow> {
    members
        .list()
        .iter()
        .map(|m| ModelStateTableRow {
            ref_: row_ref(m.id),
            name: m.name.clone(),
            source: None,
        })
        .collect()
}

pub(super) fn build_table_view(doc: &PartDocument) -> ModelStateTableView {
    let members = doc.model_states();
    let columns = members.table_columns().iter().map(encode_column).collect();
    ModelStateTableView {
        generation: doc.generation(),
        active_member_id: members.active().map(|m| m.id).unwrap_or(1),
        rows: Some(table_rows(members)),
        columns: Some(columns),
        properties: Some(Vec::new()),
        suppressions: Some(table_suppressions(doc, members)),
        parameters: Some(table_parameters(members)),
        available_properties: Some(Vec::new()),
        available_features: Some(available_features(doc)),
        available_parameters: Some(available_parameters(doc)),
        evaluations: Some(Vec::new()),
    }
}
