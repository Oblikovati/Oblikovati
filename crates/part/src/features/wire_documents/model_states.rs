// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `modelStates.*` wire handlers over [`PartDocument`].

#[path = "model_states_table.rs"]
mod table;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    model_state::{ModelStateMember, ModelStateMembers, ModelStateTableColumn},
};
use oblikovati_api::{
    types::{
        MODEL_STATE_TABLE_PARAMETER_COLUMN, MODEL_STATE_TABLE_PROPERTY_COLUMN,
        MODEL_STATE_TABLE_SUPPRESSION_COLUMN,
    },
    wire::*,
};
use oblikovati_foundation::DomainError;
use table::{apply_table_edit, build_table_view, handle_verify_table};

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
