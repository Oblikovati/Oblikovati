// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `modelStates.*` wire handlers over [`PartDocument`].

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    model_state::{
        ModelStateMember, ModelStateMembers, ModelStateParameterBase, ModelStateParameterTable,
        ModelStateParameterValue, ModelStateRowEdit, ModelStateTableColumn,
    },
};
use oblikovati_api::{
    types::{
        MODEL_STATE_TABLE_PARAMETER_COLUMN, MODEL_STATE_TABLE_PROPERTY_COLUMN,
        MODEL_STATE_TABLE_SUPPRESSION_COLUMN,
    },
    wire::*,
};
use oblikovati_foundation::DomainError;

pub(crate) fn try_dispatch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_MODEL_STATES_LIST => encode_json(&member_list(doc.model_states())),
        METHOD_MODEL_STATES_CREATE => handle_create(doc, json),
        METHOD_MODEL_STATES_RENAME => handle_rename(doc, json),
        METHOD_MODEL_STATES_COPY => handle_copy(doc, json),
        METHOD_MODEL_STATES_ACTIVATE => handle_activate(doc, json),
        METHOD_MODEL_STATES_DELETE => handle_delete(doc, json),
        METHOD_MODEL_STATES_GET_TABLE => encode_json(&build_table_view(doc)),
        METHOD_MODEL_STATES_SET_TABLE => handle_set_table(doc, json),
        METHOD_MODEL_STATES_VERIFY_TABLE => handle_verify_table(doc, eval, json),
        _ => return None,
    })
}

fn handle_create(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: CreateModelStateArgs = decode_json(METHOD_MODEL_STATES_CREATE, json)?;
    if !req.design_view.is_empty() || !req.positional.is_empty() || !req.level_of_detail.is_empty()
    {
        return Err(wire_err(
            "modelStates.create",
            "expected no assembly representation references on a part document",
        ));
    }
    let name = if req.name.trim().is_empty() {
        doc.model_states().generated_name("Model State")
    } else {
        req.name
    };
    let id = doc.add_model_state(&name)?;
    member_reply(doc.model_states(), id)
}

fn handle_rename(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: ModelStateNameArgs = decode_json(METHOD_MODEL_STATES_RENAME, json)?;
    doc.model_states_mut()
        .rename(req.id, &req.name)
        .map_err(|e| wire_err("modelStates.rename", e))?;
    doc.mark_mutated();
    member_reply(doc.model_states(), req.id)
}

fn handle_copy(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: ModelStateNameArgs = decode_json(METHOD_MODEL_STATES_COPY, json)?;
    let id = doc.allocate_id_wire()?;
    let name = if req.name.trim().is_empty() {
        doc.model_states().generated_name("Model State")
    } else {
        req.name
    };
    doc.model_states_mut()
        .copy(req.id, id, &name)
        .map_err(|e| wire_err("modelStates.copy", e))?;
    doc.mark_mutated();
    member_reply(doc.model_states(), id)
}

fn handle_activate(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: RepRef = decode_json(METHOD_MODEL_STATES_ACTIVATE, json)?;
    doc.set_active_model_state(req.id)?;
    member_reply(doc.model_states(), req.id)
}

fn handle_delete(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: RepRef = decode_json(METHOD_MODEL_STATES_DELETE, json)?;
    doc.model_states_mut()
        .delete(req.id)
        .map_err(|e| wire_err("modelStates.delete", e))?;
    doc.project_active_model_state()?;
    encode_json(&member_list(doc.model_states()))
}

fn handle_set_table(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: SetModelStateTableArgs = decode_json(METHOD_MODEL_STATES_SET_TABLE, json)?;
    if req.expected_generation != 0 && req.expected_generation != doc.generation() {
        return Err(wire_err(
            "modelStates.setTable",
            format!(
                "generation {}, expected {}",
                req.expected_generation,
                doc.generation()
            ),
        ));
    }
    apply_table_edit(doc, &req)?;
    doc.project_active_model_state()?;
    encode_json(&build_table_view(doc))
}

fn handle_verify_table(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let req: SetModelStateTableArgs = decode_json(METHOD_MODEL_STATES_VERIFY_TABLE, json)?;
    if req.expected_generation != 0 && req.expected_generation != doc.generation() {
        return Err(wire_err(
            "modelStates.verifyTable",
            format!(
                "generation {}, expected {}",
                req.expected_generation,
                doc.generation()
            ),
        ));
    }
    let rows = req.rows.clone().unwrap_or_default();
    if rows.is_empty() {
        return encode_json(&ModelStateTableVerification {
            valid: false,
            diagnostics: Some(vec![ModelStateTableDiagnostic {
                row: None,
                parameter_id: 0,
                expression: String::new(),
                message: "model-state rows: expected at least Primary".into(),
            }]),
        });
    }
    let mut diagnostics = Vec::new();
    let mut candidate = doc.clone();
    if let Err(err) = apply_table_edit(&mut candidate, &req) {
        diagnostics.push(ModelStateTableDiagnostic {
            row: None,
            parameter_id: 0,
            expression: String::new(),
            message: err.to_string(),
        });
    } else {
        for member in candidate.model_states().list().to_vec() {
            let mut probe = candidate.clone();
            if let Err(err) = probe
                .set_active_model_state(member.id)
                .and_then(|()| eval.evaluate(&mut probe).map(|_| ()))
            {
                diagnostics.push(ModelStateTableDiagnostic {
                    row: Some(Box::new(row_ref(member.id))),
                    parameter_id: 0,
                    expression: String::new(),
                    message: err.to_string(),
                });
            }
        }
    }
    encode_json(&ModelStateTableVerification {
        valid: diagnostics.is_empty(),
        diagnostics: (!diagnostics.is_empty()).then_some(diagnostics),
    })
}

fn apply_table_edit(
    doc: &mut PartDocument,
    req: &SetModelStateTableArgs,
) -> Result<(), DomainError> {
    let rows = req.rows.as_deref().unwrap_or_default();
    let mut edits = Vec::with_capacity(rows.len());
    let mut draft_ids = std::collections::BTreeMap::new();
    for row in rows {
        let id = if row.ref_.member_id != 0 {
            row.ref_.member_id
        } else {
            let new_id = doc.allocate_id_wire()?;
            draft_ids.insert(row.ref_.draft_key.clone(), new_id);
            new_id
        };
        let source = row
            .source
            .as_deref()
            .and_then(|s| (s.member_id != 0).then_some(s.member_id));
        edits.push(ModelStateRowEdit {
            id,
            name: row.name.clone(),
            source,
        });
    }
    if !edits.is_empty() {
        doc.model_states_mut()
            .replace_rows(&edits)
            .map_err(|e| wire_err("modelStates.setTable", e))?;
    }
    apply_table_cells(doc, req, &draft_ids)?;
    let cols: Vec<ModelStateTableColumn> = req
        .columns
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter_map(decode_column)
        .collect();
    doc.model_states_mut()
        .set_table_columns(cols)
        .map_err(|e| wire_err("modelStates.setTable", e))?;
    Ok(())
}

fn apply_table_cells(
    doc: &mut PartDocument,
    req: &SetModelStateTableArgs,
    draft_ids: &std::collections::BTreeMap<String, u64>,
) -> Result<(), DomainError> {
    let resolve = |r: &ModelStateTableRowRef| -> u64 {
        if r.member_id != 0 {
            r.member_id
        } else {
            draft_ids.get(&r.draft_key).copied().unwrap_or(0)
        }
    };
    for col in req.suppressions.as_deref().unwrap_or_default() {
        for cell in col.cells.as_deref().unwrap_or_default() {
            let member = resolve(&cell.row);
            if let (true, Some(sup)) = (member != 0, cell.suppressed.as_deref().copied()) {
                doc.model_states_mut()
                    .set_suppressed_for(member, col.feature_id, col.base, sup)
                    .map_err(|e| wire_err("modelStates.setTable", e))?;
            }
        }
    }
    let param_cols = req.parameters.as_deref().unwrap_or_default();
    if !param_cols.is_empty() {
        let mut bases = doc.model_states().parameter_table().bases().to_vec();
        let mut values = doc.model_states().parameter_table().values().to_vec();
        for col in param_cols {
            if !bases.iter().any(|b| b.parameter == col.parameter_id) {
                let base_expr = if !col.base.is_empty() {
                    col.base.clone()
                } else {
                    doc.parameters()
                        .get(col.parameter_id)
                        .map(|p| p.source.clone())
                        .unwrap_or_default()
                };
                bases.push(ModelStateParameterBase {
                    parameter: col.parameter_id,
                    expression: base_expr,
                });
            }
            for cell in col.cells.as_deref().unwrap_or_default() {
                let member = resolve(&cell.row);
                let Some(expr) = cell.expression.as_deref() else {
                    continue;
                };
                if member == 0 {
                    continue;
                }
                values.retain(|v| !(v.member == member && v.parameter == col.parameter_id));
                values.push(ModelStateParameterValue {
                    member,
                    parameter: col.parameter_id,
                    expression: expr.clone(),
                });
            }
        }
        doc.model_states_mut()
            .set_parameter_table(ModelStateParameterTable::new(bases, values))
            .map_err(|e| wire_err("modelStates.setTable", e))?;
    }
    Ok(())
}

fn build_table_view(doc: &PartDocument) -> ModelStateTableView {
    let members = doc.model_states();
    let active = members.active().map(|m| m.id).unwrap_or(1);
    let rows = members
        .list()
        .iter()
        .map(|m| ModelStateTableRow {
            ref_: row_ref(m.id),
            name: m.name.clone(),
            source: None,
        })
        .collect();
    let columns = members.table_columns().iter().map(encode_column).collect();
    let parameters = members
        .parameter_table()
        .bases()
        .iter()
        .map(|b| {
            let cells = members
                .parameter_table()
                .values()
                .iter()
                .filter(|v| v.parameter == b.parameter)
                .map(|v| ModelStateTableParameterCell {
                    row: row_ref(v.member),
                    expression: Some(Box::new(v.expression.clone())),
                })
                .collect();
            ModelStateTableParameter {
                parameter_id: b.parameter,
                base: b.expression.clone(),
                cells: Some(cells),
            }
        })
        .collect();
    let suppressions = doc
        .features()
        .features()
        .iter()
        .filter_map(|f| {
            let cells: Vec<ModelStateTableSuppressionCell> = members
                .list()
                .iter()
                .filter_map(|m| {
                    members
                        .suppression_override(m.id, f.id().0)
                        .ok()
                        .flatten()
                        .map(|sup| ModelStateTableSuppressionCell {
                            row: row_ref(m.id),
                            suppressed: Some(Box::new(sup)),
                        })
                })
                .collect();
            (!cells.is_empty()).then_some(ModelStateTableSuppression {
                feature_id: f.id().0,
                base: f.suppressed(),
                cells: Some(cells),
            })
        })
        .collect();
    ModelStateTableView {
        generation: doc.generation(),
        active_member_id: active,
        rows: Some(rows),
        columns: Some(columns),
        properties: Some(Vec::new()),
        suppressions: Some(suppressions),
        parameters: Some(parameters),
        available_properties: Some(Vec::new()),
        available_features: Some(
            doc.features()
                .features()
                .iter()
                .map(|f| ModelStateTableFeatureChoice {
                    id: f.id().0,
                    name: f.name().to_owned(),
                    base_suppressed: f.suppressed(),
                })
                .collect(),
        ),
        available_parameters: Some(
            doc.parameters()
                .ids()
                .iter()
                .filter_map(|&pid| doc.parameters().get(pid).map(|p| (pid, p)))
                .map(|(pid, p)| ModelStateTableParameterChoice {
                    id: pid,
                    name: p.name.clone(),
                    feature_id: 0,
                    unit: p
                        .current_value()
                        .map(|q| doc.parameters().units().preferred_name(q.dimension).into())
                        .unwrap_or_default(),
                    base_expression: p.source.clone(),
                })
                .collect(),
        ),
        evaluations: Some(Vec::new()),
    }
}

fn member_list(members: &ModelStateMembers) -> ModelStatesResult {
    ModelStatesResult {
        model_states: Some(
            members
                .list()
                .iter()
                .map(|m| member_info(members, m))
                .collect(),
        ),
    }
}

fn member_reply(members: &ModelStateMembers, id: u64) -> Result<String, DomainError> {
    let member = members
        .list()
        .iter()
        .find(|m| m.id == id)
        .ok_or_else(|| wire_err("modelStates", format!("member {id} not found")))?;
    encode_json(&ModelStateResult {
        model_state: member_info(members, member),
    })
}

fn member_info(members: &ModelStateMembers, member: &ModelStateMember) -> ModelStateInfo {
    ModelStateInfo {
        id: member.id,
        name: member.name.clone(),
        primary: member.id == 1,
        active: members.active().is_some_and(|a| a.id == member.id),
        ..Default::default()
    }
}

fn row_ref(member_id: u64) -> ModelStateTableRowRef {
    ModelStateTableRowRef {
        member_id,
        draft_key: String::new(),
    }
}

fn encode_column(col: &ModelStateTableColumn) -> ModelStateTableColumnRef {
    match col {
        ModelStateTableColumn::Property(key) => ModelStateTableColumnRef {
            kind: MODEL_STATE_TABLE_PROPERTY_COLUMN,
            property: Some(Box::new(key.clone())),
            ..Default::default()
        },
        ModelStateTableColumn::Suppression(id) => ModelStateTableColumnRef {
            kind: MODEL_STATE_TABLE_SUPPRESSION_COLUMN,
            feature_id: *id,
            ..Default::default()
        },
        ModelStateTableColumn::Parameter(id) => ModelStateTableColumnRef {
            kind: MODEL_STATE_TABLE_PARAMETER_COLUMN,
            parameter_id: *id,
            ..Default::default()
        },
    }
}

fn decode_column(col: &ModelStateTableColumnRef) -> Option<ModelStateTableColumn> {
    if col.kind == MODEL_STATE_TABLE_PROPERTY_COLUMN {
        col.property
            .as_deref()
            .cloned()
            .map(ModelStateTableColumn::Property)
    } else if col.kind == MODEL_STATE_TABLE_SUPPRESSION_COLUMN {
        Some(ModelStateTableColumn::Suppression(col.feature_id))
    } else if col.kind == MODEL_STATE_TABLE_PARAMETER_COLUMN {
        Some(ModelStateTableColumn::Parameter(col.parameter_id))
    } else {
        None
    }
}
