// SPDX-License-Identifier: GPL-2.0-only
//! Canonical wire method routing for all `ASSEMBLY_COMMAND_METHODS` and occurrence queries.

use crate::{
    assembly::AssemblyOccurrenceRecipe,
    document::AssemblyDocument,
    slices::{
        wire_derive, wire_features, wire_occurrences, wire_patterns, wire_relations,
        wire_relations_extra,
    },
};
use oblikovati_api::wire::{
    GroundOccurrenceArgs, METHOD_ASSEMBLY_ADD_VIRTUAL, METHOD_ASSEMBLY_BOM_EXPORT,
    METHOD_ASSEMBLY_BOM_VIEW, METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT, METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE, METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT, METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE, METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
    METHOD_ASSEMBLY_CONSTRAINTS_HEALTH, METHOD_ASSEMBLY_CONSTRAINTS_LIST,
    METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS, METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
    METHOD_ASSEMBLY_CONSTRAINTS_SOLVE, METHOD_ASSEMBLY_COPY, METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
    METHOD_ASSEMBLY_DERIVE_CREATE, METHOD_ASSEMBLY_DERIVE_STATUS, METHOD_ASSEMBLY_DERIVE_UPDATE,
    METHOD_ASSEMBLY_DRIVE_PREVIEW, METHOD_ASSEMBLY_FEATURES_ADD,
    METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
    METHOD_ASSEMBLY_FEATURES_ADD_FILLET, METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
    METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE, METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
    METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
    METHOD_ASSEMBLY_FEATURES_EDIT, METHOD_ASSEMBLY_FEATURES_LIST,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS, METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
    METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED, METHOD_ASSEMBLY_GET_END_OF_FEATURES,
    METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_JOINTS_ADD_BALL,
    METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL, METHOD_ASSEMBLY_JOINTS_ADD_PLANAR,
    METHOD_ASSEMBLY_JOINTS_ADD_RIGID, METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
    METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, METHOD_ASSEMBLY_JOINTS_DELETE, METHOD_ASSEMBLY_JOINTS_LIST,
    METHOD_ASSEMBLY_JOINTS_SET_FLIP, METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
    METHOD_ASSEMBLY_JOINTS_SET_ORIGIN, METHOD_ASSEMBLY_JOINTS_SET_STATE, METHOD_ASSEMBLY_MIRROR,
    METHOD_ASSEMBLY_MIRROR_INTO_PART, METHOD_ASSEMBLY_OCCURRENCES, METHOD_ASSEMBLY_OPTIONS_GET,
    METHOD_ASSEMBLY_OPTIONS_SET, METHOD_ASSEMBLY_PATTERN_CREATE, METHOD_ASSEMBLY_PATTERN_DELETE,
    METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION, METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
    METHOD_ASSEMBLY_PATTERN_LIST, METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED, METHOD_ASSEMBLY_PLACE,
    METHOD_ASSEMBLY_PLACE_BY_DEFINITION, METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
    METHOD_ASSEMBLY_REMOVE, METHOD_ASSEMBLY_REPLACE, METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
    METHOD_ASSEMBLY_SET_END_OF_FEATURES, METHOD_ASSEMBLY_SET_FLEXIBLE,
    METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD, METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
    METHOD_ASSEMBLY_SET_VISIBLE, METHOD_ASSEMBLY_SHRINKWRAP_CREATE, METHOD_ASSEMBLY_SUBSTITUTE,
    METHOD_ASSEMBLY_SUPPRESS, METHOD_ASSEMBLY_TRANSFORM, OccurrenceInfo, OccurrenceResult,
    OccurrencesResult, PlaceByDefinitionArgs, PlaceByDefinitionBatchArgs,
    PlaceByDefinitionBatchResult, PlaceOccurrenceArgs, RemoveOccurrenceArgs, ReplaceOccurrenceArgs,
    SuppressOccurrenceArgs, TransformOccurrenceArgs,
};
use oblikovati_foundation::DomainError;
use serde::{Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;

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

/// Extended Wave 2 Assembly wire methods (virtual, state, options, copy/mirror, BOM,
/// constraints, joints, drive, patterns, derive/shrinkwrap/substitute, and assembly features; #4302).
pub const ASSEMBLY_EXTRA_METHODS: [&str; 71] = [
    METHOD_ASSEMBLY_ADD_VIRTUAL,
    METHOD_ASSEMBLY_SET_VISIBLE,
    METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
    METHOD_ASSEMBLY_SET_FLEXIBLE,
    METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
    METHOD_ASSEMBLY_SUBSTITUTE,
    METHOD_ASSEMBLY_OPTIONS_GET,
    METHOD_ASSEMBLY_OPTIONS_SET,
    METHOD_ASSEMBLY_COPY,
    METHOD_ASSEMBLY_MIRROR,
    METHOD_ASSEMBLY_MIRROR_INTO_PART,
    METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
    METHOD_ASSEMBLY_DERIVE_CREATE,
    METHOD_ASSEMBLY_DERIVE_STATUS,
    METHOD_ASSEMBLY_DERIVE_UPDATE,
    METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
    METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
    METHOD_ASSEMBLY_BOM_VIEW,
    METHOD_ASSEMBLY_BOM_EXPORT,
    METHOD_ASSEMBLY_CONSTRAINTS_LIST,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
    METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
    METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
    METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
    METHOD_ASSEMBLY_CONSTRAINTS_HEALTH,
    METHOD_ASSEMBLY_CONSTRAINTS_SOLVE,
    METHOD_ASSEMBLY_JOINTS_LIST,
    METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
    METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
    METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
    METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
    METHOD_ASSEMBLY_JOINTS_ADD_PLANAR,
    METHOD_ASSEMBLY_JOINTS_ADD_BALL,
    METHOD_ASSEMBLY_JOINTS_DELETE,
    METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
    METHOD_ASSEMBLY_JOINTS_SET_FLIP,
    METHOD_ASSEMBLY_JOINTS_SET_STATE,
    METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
    METHOD_ASSEMBLY_DRIVE_PREVIEW,
    METHOD_ASSEMBLY_PATTERN_CREATE,
    METHOD_ASSEMBLY_PATTERN_LIST,
    METHOD_ASSEMBLY_PATTERN_DELETE,
    METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED,
    METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
    METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
    METHOD_ASSEMBLY_FEATURES_LIST,
    METHOD_ASSEMBLY_FEATURES_ADD,
    METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
    METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
    METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
    METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
    METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
    METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
    METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
    METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
    METHOD_ASSEMBLY_FEATURES_EDIT,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
    METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
    METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED,
    METHOD_ASSEMBLY_GET_END_OF_FEATURES,
    METHOD_ASSEMBLY_SET_END_OF_FEATURES,
];

/// Dispatch a read-only Assembly wire query against an immutable [`AssemblyDocument`].
pub(crate) fn dispatch_query(
    doc: &AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    if method == METHOD_ASSEMBLY_OCCURRENCES {
        return handle_list(doc);
    }
    try_dispatch_query_groups(doc, active_doc_id, sources, method, request_json)
        .unwrap_or_else(|| Err(unknown_query_method(method)))
}

fn unknown_query_method(method: &str) -> DomainError {
    wire_err(
        "query",
        format!("read-only Assembly wire method, got {method:?}"),
    )
}

fn try_dispatch_query_groups(
    doc: &AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    wire_occurrences::try_dispatch_query(doc, method, json)
        .or_else(|| wire_relations::try_dispatch_query(doc, method))
        .or_else(|| wire_relations_extra::try_dispatch_query(doc, method, json))
        .or_else(|| wire_patterns::try_dispatch_query(doc, method))
        .or_else(|| {
            wire_derive::try_dispatch_query_with_sources(doc, active_doc_id, sources, method, json)
        })
        .or_else(|| wire_features::try_dispatch_query(doc, method))
}

/// Dispatch one canonical Assembly wire request against an [`AssemblyDocument`].
pub(crate) fn dispatch_wire(
    doc: &mut AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    if let Some(reply) = try_dispatch_sub_command(doc, active_doc_id, sources, method, request_json)
    {
        return reply;
    }
    match method {
        METHOD_ASSEMBLY_OCCURRENCES => handle_list(doc),
        METHOD_ASSEMBLY_PLACE => handle_place(doc, request_json),
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION => handle_place_by_def(doc, request_json),
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH => handle_place_batch(doc, request_json),
        _ => dispatch_occurrence_edit(doc, method, request_json),
    }
}

fn try_dispatch_sub_command(
    doc: &mut AssemblyDocument,
    active_doc_id: Option<u64>,
    sources: Option<&BTreeMap<u64, String>>,
    method: &str,
    request_json: &str,
) -> Option<Result<String, DomainError>> {
    wire_occurrences::try_dispatch_command(doc, method, request_json)
        .or_else(|| wire_relations::try_dispatch_command(doc, method, request_json))
        .or_else(|| wire_relations_extra::try_dispatch_command(doc, method, request_json))
        .or_else(|| wire_patterns::try_dispatch_command(doc, method, request_json))
        .or_else(|| {
            wire_derive::try_dispatch_command_with_sources(
                doc,
                active_doc_id,
                sources,
                method,
                request_json,
            )
        })
        .or_else(|| wire_features::try_dispatch_command(doc, method, request_json))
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
    require_positive_doc_id(args.document)?;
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
    require_positive_doc_id(args.document)?;
    doc.replace_occurrence(args.id, format!("doc:{}", args.document))?;
    encode_occurrence_result(doc, args.id)
}

fn require_positive_doc_id(document: u64) -> Result<(), DomainError> {
    if document == 0 {
        return Err(wire_err(
            "document",
            format!("positive document id (> 0), got {document}"),
        ));
    }
    Ok(())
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

pub(super) fn encode_occurrence_result(
    doc: &AssemblyDocument,
    id: u64,
) -> Result<String, DomainError> {
    let occurrence = to_occurrence_info(doc.find_occurrence(id)?)?;
    encode_json(&OccurrenceResult { occurrence })
}

pub(super) fn to_occurrence_info(
    row: &AssemblyOccurrenceRecipe,
) -> Result<OccurrenceInfo, DomainError> {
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

pub(super) fn decode_json<T: DeserializeOwned>(subject: &str, raw: &str) -> Result<T, DomainError> {
    serde_json::from_str(raw).map_err(|e| wire_err(subject, e))
}

pub(super) fn encode_json<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| wire_err("encode", e))
}

pub(super) fn wire_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("assembly.wire.{subject}"),
        expected: detail.to_string(),
    }
}
