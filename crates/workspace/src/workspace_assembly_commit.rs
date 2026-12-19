// SPDX-License-Identifier: GPL-2.0-only
//! Transactional `Workspace` commit handlers for all `Assembly.*` vertical command slices (#4302).

use crate::{types::WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_api::{
    types::Matrix,
    wire::{
        GroundOccurrenceArgs, METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_OCCURRENCES,
        METHOD_ASSEMBLY_OPTIONS_GET, METHOD_ASSEMBLY_OPTIONS_SET, METHOD_ASSEMBLY_PLACE,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION, METHOD_ASSEMBLY_REMOVE, METHOD_ASSEMBLY_REPLACE,
        METHOD_ASSEMBLY_SUPPRESS, METHOD_ASSEMBLY_TRANSFORM, OccurrenceResult,
        PlaceByDefinitionArgs, PlaceOccurrenceArgs, RemoveOccurrenceArgs, ReplaceOccurrenceArgs,
        SetAssemblyOptionsArgs, SuppressOccurrenceArgs, TransformOccurrenceArgs,
    },
};
use oblikovati_assembly::AssemblyCommandSlice;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use std::collections::BTreeMap;

pub(super) fn commit_assembly_tool(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    match command_id {
        "Assembly.Place" => commit_place(state, doc_id, values),
        "Assembly.PlaceByDefinition" => commit_place_by_def(state, doc_id, values),
        "Assembly.Suppress" => commit_suppress(state, doc_id, values),
        "Assembly.Remove" => commit_remove(state, doc_id, values),
        "Assembly.Replace" => commit_replace(state, doc_id, values),
        "Assembly.Ground" => commit_ground(state, doc_id, values),
        "Assembly.Transform" => commit_transform(state, doc_id, values),
        "Assembly.LoadFull" => commit_load_full(state, doc_id, values),
        "Assembly.CreateSketch" => commit_create_sketch(state, doc_id),
        other => Err(WorkspaceError::Invalid(format!(
            "commit_assembly_tool: unsupported assembly command {other:?}, expected Assembly.*"
        ))),
    }
}

fn commit_place(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let target_doc = parse_id_field(
        values,
        &["component", "target", "component_path"],
        "Assembly.Place",
    )?;
    let req = PlaceOccurrenceArgs {
        document: target_doc,
        name: format!("Component:{target_doc}"),
        transform: identity_matrix(),
    };
    let grounded = bool_field(values, "grounded", false);
    place_and_maybe_ground(
        state,
        doc_id,
        "Place Component",
        METHOD_ASSEMBLY_PLACE,
        &req,
        grounded,
    )?;
    Ok("Placed component".into())
}

fn commit_place_by_def(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let source = parse_id_field(
        values,
        &["target", "source", "component"],
        "Assembly.PlaceByDefinition",
    )?;
    let req = PlaceByDefinitionArgs {
        source,
        name: format!("Definition:{source}"),
        transform: identity_matrix(),
    };
    let grounded = bool_field(values, "grounded", false);
    place_and_maybe_ground(
        state,
        doc_id,
        "Place by Definition",
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION,
        &req,
        grounded,
    )?;
    Ok("Placed component by definition".into())
}

fn place_and_maybe_ground<T: serde::Serialize>(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    label: &str,
    method: &str,
    req: &T,
    grounded: bool,
) -> Result<(), WorkspaceError> {
    let payload = serde_json::to_string(req).map_err(|e| WorkspaceError::Codec(e.to_string()))?;
    let _ = state.edit_assembly(doc_id, label, |doc| {
        let reply = AssemblyCommandSlice::dispatch_wire(doc, method, &payload)?;
        if grounded {
            ground_placed_in_tx(doc, &reply)?;
        }
        Ok(reply)
    })?;
    Ok(())
}

fn ground_placed_in_tx(
    doc: &mut oblikovati_assembly::AssemblyDocument,
    reply: &str,
) -> Result<(), oblikovati_foundation::DomainError> {
    let res: OccurrenceResult = serde_json::from_str(reply)
        .map_err(|e| crate::workspace_tool_commit::domain_err("place.ground", e.to_string()))?;
    let args = GroundOccurrenceArgs {
        id: res.occurrence.id,
        grounded: true,
    };
    let payload = serde_json::to_string(&args)
        .map_err(|e| crate::workspace_tool_commit::domain_err("place.ground", e.to_string()))?;
    let _ = AssemblyCommandSlice::dispatch_wire(doc, METHOD_ASSEMBLY_GROUND, &payload)?;
    Ok(())
}

fn commit_suppress(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let id = parse_id_field(values, &["occurrence"], "Assembly.Suppress")?;
    let suppressed = bool_field(values, "suppressed", true);
    let args = SuppressOccurrenceArgs { id, suppressed };
    let _ = dispatch_assembly_edit(
        state,
        doc_id,
        "Suppress Occurrence",
        METHOD_ASSEMBLY_SUPPRESS,
        &args,
    )?;
    Ok(format!("Updated suppression for occurrence {id}"))
}

fn commit_remove(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let id = parse_id_field(values, &["occurrence"], "Assembly.Remove")?;
    let args = RemoveOccurrenceArgs { id };
    let _ = dispatch_assembly_edit(
        state,
        doc_id,
        "Remove Occurrence",
        METHOD_ASSEMBLY_REMOVE,
        &args,
    )?;
    Ok(format!("Removed occurrence {id}"))
}

fn commit_replace(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let id = parse_id_field(values, &["occurrence"], "Assembly.Replace")?;
    let document = parse_id_field(
        values,
        &["replacement_path", "replacement", "component", "target"],
        "Assembly.Replace",
    )?;
    let args = ReplaceOccurrenceArgs { id, document };
    let _ = dispatch_assembly_edit(
        state,
        doc_id,
        "Replace Component",
        METHOD_ASSEMBLY_REPLACE,
        &args,
    )?;
    Ok(format!("Replaced occurrence {id}"))
}

fn commit_ground(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let id = parse_id_field(values, &["occurrence"], "Assembly.Ground")?;
    let grounded = bool_field(values, "grounded", true);
    let args = GroundOccurrenceArgs { id, grounded };
    let _ = dispatch_assembly_edit(
        state,
        doc_id,
        "Ground Occurrence",
        METHOD_ASSEMBLY_GROUND,
        &args,
    )?;
    Ok(format!("Updated grounded flag for occurrence {id}"))
}

fn commit_transform(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let id = parse_id_field(values, &["occurrence"], "Assembly.Transform")?;
    let offset = scalar_cm_field(values, "offset")?;
    let mut transform = identity_matrix();
    transform.cells[3] = offset;
    let args = TransformOccurrenceArgs { id, transform };
    let _ = dispatch_assembly_edit(
        state,
        doc_id,
        "Move Component",
        METHOD_ASSEMBLY_TRANSFORM,
        &args,
    )?;
    Ok(format!("Transformed occurrence {id}"))
}

fn commit_load_full(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let load_full = bool_field(values, "load_full", true);
    let current = state.edit_assembly(doc_id, "Load Full Mode", |doc| {
        let raw = AssemblyCommandSlice::dispatch_query(doc, METHOD_ASSEMBLY_OPTIONS_GET, "{}")?;
        let mut opts: oblikovati_api::wire::AssemblyOptionsResult = serde_json::from_str(&raw)
            .map_err(|e| crate::workspace_tool_commit::domain_err("options", e.to_string()))?;
        opts.options.default_level_of_detail = if load_full {
            "Master".into()
        } else {
            "Express".into()
        };
        let payload = serde_json::to_string(&SetAssemblyOptionsArgs {
            options: opts.options,
        })
        .map_err(|e| crate::workspace_tool_commit::domain_err("options", e.to_string()))?;
        AssemblyCommandSlice::dispatch_wire(doc, METHOD_ASSEMBLY_OPTIONS_SET, &payload)
    })?;
    let _ = current;
    Ok("Updated assembly loading mode".into())
}

fn commit_create_sketch(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
) -> Result<String, WorkspaceError> {
    let _ = state.edit_assembly(doc_id, "Start Assembly Sketch", |doc| {
        AssemblyCommandSlice::dispatch_query(doc, METHOD_ASSEMBLY_OCCURRENCES, "{}")
    })?;
    Ok("Started assembly sketch".into())
}

fn dispatch_assembly_edit<T: serde::Serialize>(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    label: &str,
    method: &str,
    req: &T,
) -> Result<String, WorkspaceError> {
    let payload = serde_json::to_string(req).map_err(|e| WorkspaceError::Codec(e.to_string()))?;
    let (reply, _) = state.edit_assembly(doc_id, label, |doc| {
        AssemblyCommandSlice::dispatch_wire(doc, method, &payload)
    })?;
    Ok(reply)
}

fn identity_matrix() -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

fn parse_id_field(
    values: &BTreeMap<String, PanelValue>,
    keys: &[&str],
    context: &str,
) -> Result<u64, WorkspaceError> {
    let raw = keys
        .iter()
        .find_map(|k| raw_id_string(values.get(*k)))
        .unwrap_or_default();
    let trimmed = raw
        .trim()
        .trim_start_matches("doc:")
        .trim_start_matches("occ:");
    trimmed.parse::<u64>().map_err(|_| {
        WorkspaceError::Invalid(format!("{context}: expected numeric id (> 0), got {raw:?}"))
    })
}

fn raw_id_string(val: Option<&PanelValue>) -> Option<String> {
    match val? {
        PanelValue::Text(s) | PanelValue::Expression(s) | PanelValue::Choice(s) => Some(s.clone()),
        PanelValue::Selection(items) => items.first().cloned(),
        PanelValue::Toggle(_) | PanelValue::Quantity(_) => None,
    }
}

fn bool_field(values: &BTreeMap<String, PanelValue>, key: &str, default: bool) -> bool {
    match values.get(key) {
        Some(PanelValue::Toggle(v)) => *v,
        _ => default,
    }
}

fn scalar_cm_field(
    values: &BTreeMap<String, PanelValue>,
    key: &str,
) -> Result<f64, WorkspaceError> {
    let Some(PanelValue::Expression(raw) | PanelValue::Text(raw)) = values.get(key) else {
        return Ok(0.0);
    };
    let s = raw.trim();
    if let Some(mm) = s.strip_suffix("mm") {
        return parse_finite(mm.trim(), raw).map(|v| v * 0.1);
    }
    let num = s.strip_suffix("cm").unwrap_or(s).trim();
    parse_finite(num, raw)
}

fn parse_finite(num: &str, raw: &str) -> Result<f64, WorkspaceError> {
    let val = num.parse::<f64>().map_err(|_| {
        WorkspaceError::Invalid(format!(
            "Assembly.Transform: expected numeric offset expression, got {raw:?}"
        ))
    })?;
    val.is_finite().then_some(val).ok_or_else(|| {
        WorkspaceError::Invalid(format!(
            "Assembly.Transform: expected finite offset expression, got {raw:?}"
        ))
    })
}
