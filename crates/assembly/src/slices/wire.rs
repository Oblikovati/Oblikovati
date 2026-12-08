// SPDX-License-Identifier: GPL-2.0-only
//! Canonical wire method routing for all `ASSEMBLY_COMMAND_METHODS` and occurrence queries.

use crate::{assembly::AssemblyOccurrenceRecipe, document::AssemblyDocument};
use oblikovati_api::wire::{
    GroundOccurrenceArgs, METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_OCCURRENCES,
    METHOD_ASSEMBLY_PLACE, METHOD_ASSEMBLY_PLACE_BY_DEFINITION,
    METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH, METHOD_ASSEMBLY_REMOVE, METHOD_ASSEMBLY_REPLACE,
    METHOD_ASSEMBLY_SUPPRESS, METHOD_ASSEMBLY_TRANSFORM, OccurrenceInfo, OccurrenceResult,
    OccurrencesResult, PlaceByDefinitionArgs, PlaceByDefinitionBatchArgs,
    PlaceByDefinitionBatchResult, PlaceOccurrenceArgs, RemoveOccurrenceArgs, ReplaceOccurrenceArgs,
    SuppressOccurrenceArgs, TransformOccurrenceArgs,
};
use oblikovati_foundation::DomainError;
use serde::{Serialize, de::DeserializeOwned};

/// Canonical assembly mutation wire methods owned by the Assembly Bounded Context.
pub const ASSEMBLY_COMMAND_METHODS: [&str; 8] = [
    METHOD_ASSEMBLY_SUPPRESS,
    METHOD_ASSEMBLY_REMOVE,
    METHOD_ASSEMBLY_REPLACE,
    METHOD_ASSEMBLY_GROUND,
    METHOD_ASSEMBLY_TRANSFORM,
    METHOD_ASSEMBLY_PLACE,
    METHOD_ASSEMBLY_PLACE_BY_DEFINITION,
    METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
];

/// Dispatch a read-only Assembly wire query against an immutable [`AssemblyDocument`].
pub(crate) fn dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
    _request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_ASSEMBLY_OCCURRENCES => handle_list(doc),
        other => Err(wire_err(
            "query",
            format!("read-only Assembly wire method, got {other:?}"),
        )),
    }
}

/// Dispatch one canonical Assembly wire request against an [`AssemblyDocument`].
pub(crate) fn dispatch_wire(
    doc: &mut AssemblyDocument,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_ASSEMBLY_OCCURRENCES => handle_list(doc),
        METHOD_ASSEMBLY_PLACE => handle_place(doc, request_json),
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION => handle_place_by_def(doc, request_json),
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH => handle_place_batch(doc, request_json),
        _ => dispatch_occurrence_edit(doc, method, request_json),
    }
}

fn dispatch_occurrence_edit(
    doc: &mut AssemblyDocument,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_ASSEMBLY_SUPPRESS => handle_suppress(doc, request_json),
        METHOD_ASSEMBLY_REMOVE => handle_remove(doc, request_json),
        METHOD_ASSEMBLY_REPLACE => handle_replace(doc, request_json),
        METHOD_ASSEMBLY_GROUND => handle_ground(doc, request_json),
        METHOD_ASSEMBLY_TRANSFORM => handle_transform(doc, request_json),
        other => Err(wire_err(
            "method",
            format!("supported Assembly wire method, got {other:?}"),
        )),
    }
}

fn handle_list(doc: &AssemblyDocument) -> Result<String, DomainError> {
    let rows = doc
        .occurrences()
        .iter()
        .map(to_occurrence_info)
        .collect::<Result<Vec<_>, _>>()?;
    encode_json(&OccurrencesResult {
        occurrences: Some(rows),
    })
}

fn handle_place(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: PlaceOccurrenceArgs = decode_json(METHOD_ASSEMBLY_PLACE, json)?;
    let component = format!("doc:{}", args.document);
    let id = doc.place_occurrence(args.name, component, args.transform.cells.to_vec())?;
    encode_occurrence_result(doc, id)
}

fn handle_place_by_def(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: PlaceByDefinitionArgs = decode_json(METHOD_ASSEMBLY_PLACE_BY_DEFINITION, json)?;
    let id = doc.place_by_definition(args.source, args.name, args.transform.cells.to_vec())?;
    encode_occurrence_result(doc, id)
}

fn handle_place_batch(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: PlaceByDefinitionBatchArgs =
        decode_json(METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH, json)?;
    let mut created = Vec::new();
    for item in args.placements.unwrap_or_default() {
        let id = doc.place_by_definition(args.source, item.name, item.transform.cells.to_vec())?;
        created.push(to_occurrence_info(doc.find_occurrence(id)?)?);
    }
    encode_json(&PlaceByDefinitionBatchResult {
        occurrences: Some(created),
    })
}

fn handle_suppress(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SuppressOccurrenceArgs = decode_json(METHOD_ASSEMBLY_SUPPRESS, json)?;
    doc.set_occurrence_suppressed(args.id, args.suppressed)?;
    encode_occurrence_result(doc, args.id)
}

fn handle_remove(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: RemoveOccurrenceArgs = decode_json(METHOD_ASSEMBLY_REMOVE, json)?;
    let _ = doc.remove_occurrence(args.id)?;
    handle_list(doc)
}

fn handle_replace(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: ReplaceOccurrenceArgs = decode_json(METHOD_ASSEMBLY_REPLACE, json)?;
    doc.replace_occurrence(args.id, format!("doc:{}", args.document))?;
    encode_occurrence_result(doc, args.id)
}

fn handle_ground(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: GroundOccurrenceArgs = decode_json(METHOD_ASSEMBLY_GROUND, json)?;
    doc.set_occurrence_grounded(args.id, args.grounded)?;
    encode_occurrence_result(doc, args.id)
}

fn handle_transform(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: TransformOccurrenceArgs = decode_json(METHOD_ASSEMBLY_TRANSFORM, json)?;
    doc.set_occurrence_transform(args.id, args.transform.cells.to_vec())?;
    encode_occurrence_result(doc, args.id)
}

fn encode_occurrence_result(doc: &AssemblyDocument, id: u64) -> Result<String, DomainError> {
    let occurrence = to_occurrence_info(doc.find_occurrence(id)?)?;
    encode_json(&OccurrenceResult { occurrence })
}

fn to_occurrence_info(row: &AssemblyOccurrenceRecipe) -> Result<OccurrenceInfo, DomainError> {
    let mut info = OccurrenceInfo {
        id: row.session_id,
        name: row.name.clone(),
        transform: row.placement().map_err(|e| wire_err("placement", e))?,
        opacity: row.opacity,
        part_number: row.virtual_part_number.clone(),
        ..OccurrenceInfo::default()
    };
    apply_occurrence_flags(&mut info, row);
    Ok(info)
}

fn apply_occurrence_flags(info: &mut OccurrenceInfo, row: &AssemblyOccurrenceRecipe) {
    info.suppressed = row.suppressed;
    info.grounded = row.grounded;
    info.adaptive = row.adaptive;
    info.flexible = row.flexible;
    info.substitute = row.substitute;
    info.visible = !row.hidden;
    info.transparent = row.transparent;
    info.enabled = !row.disabled;
    info.excluded = row.excluded;
    info.reference = row.reference;
    info.contact_set = row.contact_set;
    info.virtual_ = row.virtual_;
}

fn decode_json<T: DeserializeOwned>(subject: &str, raw: &str) -> Result<T, DomainError> {
    serde_json::from_str(raw).map_err(|e| wire_err(subject, e))
}

fn encode_json<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| wire_err("encode", e))
}

fn wire_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("assembly.wire.{subject}"),
        expected: detail.to_string(),
    }
}
