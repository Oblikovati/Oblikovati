// SPDX-License-Identifier: GPL-2.0-only
//! Assembly and Drawing wire routing for [`crate::WorkspaceHost`].

use crate::{
    session::OpenDocument, workspace::Workspace,
    workspace_assembly_resolve::resolve_open_component_id, workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_assembly::{
    ASSEMBLY_COMMAND_METHODS, ASSEMBLY_EXTRA_METHODS, AssemblyCommandSlice, AssemblySources,
};
use oblikovati_drawing::{DRAWING_COMMAND_METHODS, DrawingCommandSlice, DrawingModels};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_parameters::{ParameterSheet, ParameterValue};
use oblikovati_part::EvaluatedPart;
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

pub(super) const EXTRA_METHODS: &[&str] = &[
    METHOD_ASSEMBLY_OCCURRENCES,
    METHOD_DRAWING_LIST_SHEETS,
    METHOD_DRAWING_ADD_SHEET,
    METHOD_DRAWING_REMOVE_SHEET,
    METHOD_DRAWING_EDIT_SHEET,
    METHOD_DRAWING_SET_ACTIVE_SHEET,
    METHOD_DRAWING_SET_TITLE_BLOCK,
    METHOD_DRAWING_TITLE_BLOCK_FIELDS,
    METHOD_DRAWING_SET_SHEET_REVISION,
    METHOD_DRAWING_ADD_DEFAULT_BORDER,
    METHOD_DRAWING_DEFINE_SHEET_FORMAT,
    METHOD_DRAWING_ADD_SHEET_USING_FORMAT,
    METHOD_DRAWING_EXPORT_DXF,
    METHOD_DRAWING_VIEWS_LIST,
    METHOD_DRAWING_VIEWS_ADD_AUXILIARY,
    METHOD_DRAWING_VIEWS_ADD_BREAK,
    METHOD_DRAWING_VIEWS_DELETE_BREAK,
    METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
    METHOD_DRAWING_VIEWS_ADD_CROP,
    METHOD_DRAWING_VIEWS_REMOVE_CROP,
    METHOD_DRAWING_VIEWS_ADD_SLICE,
    METHOD_DRAWING_VIEWS_ADD_DRAFT,
    METHOD_DRAWING_VIEWS_ALIGN,
    METHOD_DRAWING_VIEWS_SET_DISPLAY,
    METHOD_DRAWING_VIEWS_CURVES,
    METHOD_DRAWING_SET_MODEL_REFERENCE,
    METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
    METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
    METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
    METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
    METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
    METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
    METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
    METHOD_DRAWING_DIMENSIONS_LIST,
    METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
    METHOD_DRAWING_DIMENSIONS_RETRIEVE,
    METHOD_DRAWING_DIMENSIONS_DELETE,
    METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
    METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
    METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
    METHOD_DRAWING_STYLES_LIST_STANDARDS,
    METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE,
    METHOD_DRAWING_STYLES_SET_STANDARD,
    METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
    METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
    METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
    METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS,
    METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
    METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE,
    METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES,
    METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE,
    METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE,
    METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE,
    METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST,
    METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE,
    METHOD_DRAWING_ANNOTATIONS_ADD_REV_TAG,
    METHOD_DRAWING_ANNOTATIONS_ADD_REVISION_CLOUD,
    METHOD_DRAWING_ANNOTATIONS_ADD_DATUM,
    METHOD_DRAWING_ANNOTATIONS_ADD_FCF,
    METHOD_DRAWING_ANNOTATIONS_ADD_SURFACE_TEXT,
    METHOD_DRAWING_ANNOTATIONS_LIST,
    METHOD_DRAWING_ANNOTATIONS_DELETE,
    METHOD_DRAWING_SKETCHES_ADD,
    METHOD_DRAWING_SKETCHES_ADD_ENTITY,
    METHOD_DRAWING_SKETCHES_ADD_HATCH,
    METHOD_DRAWING_SKETCHES_LIST,
];

/// The methods that place an open document, which only the workspace can look up.
pub(super) const PLACEMENT_METHODS: &[&str] = &[
    METHOD_ASSEMBLY_PLACE,
    METHOD_ASSEMBLY_REPLACE,
    METHOD_ASSEMBLY_MIRROR_INTO_PART,
];

pub(super) fn try_dispatch_workspace<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_ASSEMBLY_MIRROR_INTO_PART => {
            Some(super::opposite_hand::dispatch(ws, guids, version, request))
        }
        METHOD_ASSEMBLY_PLACE => Some(dispatch_wire_place(ws, request)),
        METHOD_ASSEMBLY_REPLACE => Some(dispatch_wire_replace(ws, request)),
        _ => None,
    }
}

fn dispatch_wire_place<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let asm_id = active_assembly_id(&ws.state)?;
    let args: PlaceOccurrenceArgs = super::decode_wire_arguments(METHOD_ASSEMBLY_PLACE, request)?;
    let comp = resolve_open_component_id(ws, asm_id, args.document, METHOD_ASSEMBLY_PLACE)
        .map_err(|e| Error(e.to_string()))?;
    let (reply, _) = ws
        .state
        .edit_assembly(asm_id, METHOD_ASSEMBLY_PLACE, |doc| {
            let id =
                doc.place_occurrence(args.name, comp.reference, args.transform.cells.to_vec())?;
            AssemblyCommandSlice::encode_occurrence_result(doc, id)
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply.into_bytes())
}

fn dispatch_wire_replace<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let asm_id = active_assembly_id(&ws.state)?;
    let args: ReplaceOccurrenceArgs =
        super::decode_wire_arguments(METHOD_ASSEMBLY_REPLACE, request)?;
    let comp = resolve_open_component_id(ws, asm_id, args.document, METHOD_ASSEMBLY_REPLACE)
        .map_err(|e| Error(e.to_string()))?;
    let (reply, _) = ws
        .state
        .edit_assembly(asm_id, METHOD_ASSEMBLY_REPLACE, |doc| {
            doc.replace_occurrence(args.id, comp.reference)?;
            AssemblyCommandSlice::encode_occurrence_result(doc, args.id)
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply.into_bytes())
}

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method == METHOD_ASSEMBLY_OCCURRENCES
        || ASSEMBLY_COMMAND_METHODS.contains(&method)
        || ASSEMBLY_EXTRA_METHODS.contains(&method)
    {
        return Some(dispatch_assembly(ws, method, request));
    }
    if DRAWING_COMMAND_METHODS.contains(&method) || is_drawing_extra(method) {
        return Some(dispatch_drawing(ws, method, request));
    }
    None
}

fn is_drawing_extra(method: &str) -> bool {
    method != METHOD_ASSEMBLY_OCCURRENCES && EXTRA_METHODS.contains(&method)
}

fn is_drawing_read_only(method: &str) -> bool {
    matches!(
        method,
        METHOD_DRAWING_LIST_SHEETS
            | METHOD_DRAWING_TITLE_BLOCK_FIELDS
            | METHOD_DRAWING_EXPORT_DXF
            | METHOD_DRAWING_VIEWS_LIST
            | METHOD_DRAWING_VIEWS_CURVES
            | METHOD_DRAWING_DIMENSIONS_LIST
            | METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE
            | METHOD_DRAWING_ANNOTATIONS_LIST
            | METHOD_DRAWING_SKETCHES_LIST
            | METHOD_DRAWING_STYLES_LIST_STANDARDS
            | METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE
    )
}

const ASSEMBLY_READ_ONLY_METHODS: &[&str] = &[
    METHOD_ASSEMBLY_OCCURRENCES,
    METHOD_ASSEMBLY_OPTIONS_GET,
    METHOD_ASSEMBLY_CONSTRAINTS_LIST,
    METHOD_ASSEMBLY_CONSTRAINTS_HEALTH,
    METHOD_ASSEMBLY_JOINTS_LIST,
    METHOD_ASSEMBLY_DRIVE_PREVIEW,
    METHOD_ASSEMBLY_PATTERN_LIST,
    METHOD_ASSEMBLY_DERIVE_STATUS,
    METHOD_ASSEMBLY_GET_END_OF_FEATURES,
    METHOD_ASSEMBLY_FEATURES_LIST,
    METHOD_DESIGN_REPS_LIST,
    METHOD_POSITIONAL_REPS_LIST,
    METHOD_LOD_REPS_LIST,
    METHOD_CONTACT_SETS_LIST,
    METHOD_CONTACT_SOLVER_STATUS,
    METHOD_DS_JOINTS_LIST,
];

fn is_assembly_read_only(method: &str) -> bool {
    ASSEMBLY_READ_ONLY_METHODS.contains(&method)
}

fn dispatch_assembly(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_assembly_id(ws)?;
    if method == METHOD_ASSEMBLY_OCCURRENCES {
        return super::occurrence_tree::occurrences(ws, id);
    }
    let json = request_str(request)?;
    if is_bill_query(method) {
        return dispatch_bill_query(ws, id, method, json);
    }
    let sources = ws.assembly_sources(id);
    if is_assembly_read_only(method) {
        let reply = dispatch_assembly_query(ws, id, &sources, method, json)?;
        return feature_reply(ws, id, method, reply);
    }
    edit_assembly_wire(ws, id, &sources, method, request, json)
}

fn dispatch_bill_query(
    ws: &mut WorkspaceState,
    id: DocumentId,
    method: &str,
    json: &str,
) -> Result<Vec<u8>, Error> {
    ws.bill_reply(id, method, json)
        .map(String::into_bytes)
        .map_err(|c| Error(c.to_string()))
}

fn edit_assembly_wire(
    ws: &mut WorkspaceState,
    id: DocumentId,
    sources: &AssemblySources,
    method: &str,
    request: &[u8],
    json: &str,
) -> Result<Vec<u8>, Error> {
    let look = super::design_views::appearance_of_request(ws, id, method, request)?;
    let (reply, _) = ws
        .edit_assembly(id, method, |doc| {
            super::design_views::keep_appearance(doc, look)?;
            AssemblyCommandSlice::dispatch_wire_with_sources(doc, sources, method, json)
        })
        .map_err(|e| Error(e.to_string()))?;
    feature_reply(ws, id, method, reply.into_bytes())
}

fn is_bill_query(method: &str) -> bool {
    matches!(
        method,
        METHOD_ASSEMBLY_BOM_VIEW | METHOD_ASSEMBLY_BOM_EXPORT
    )
}

/// Only the evaluated assembly knows if a feature could change its components.
fn feature_reply(
    ws: &mut WorkspaceState,
    id: DocumentId,
    method: &str,
    reply: Vec<u8>,
) -> Result<Vec<u8>, Error> {
    let has_features =
        method.starts_with("assemblyFeatures.") || method == METHOD_ASSEMBLY_SET_END_OF_FEATURES;
    match has_features {
        true => super::assembly_features::with_health(ws, id, reply),
        false => Ok(reply),
    }
}

fn dispatch_assembly_query(
    ws: &WorkspaceState,
    id: DocumentId,
    sources: &AssemblySources,
    method: &str,
    json: &str,
) -> Result<Vec<u8>, Error> {
    let doc = ws
        .document(id)
        .and_then(OpenDocument::as_assembly)
        .ok_or_else(|| Error("assembly: active document must be an Assembly".into()))?
        .document();
    AssemblyCommandSlice::dispatch_query_with_sources(doc, sources, method, json)
        .map(String::into_bytes)
        .map_err(|e| Error(e.to_string()))
}

fn dispatch_drawing(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_drawing_id(ws)?;
    let json = request_str(request)?;
    if method == METHOD_DRAWING_EXPORT_DXF {
        return crate::drawing_sheet_scene::export_sheet_dxf(ws, id, json)
            .map(String::into_bytes)
            .map_err(|c| Error(c.to_string()));
    }
    let open = load_drawing_models(ws, id)?;
    let source_params = resolve_drawing_source_params(ws, id);
    if is_drawing_read_only(method) {
        return dispatch_drawing_query(ws, id, &open.models(), &source_params, method, json);
    }
    edit_drawing_wire(ws, id, &open.models(), &source_params, method, json)
}

fn load_drawing_models(
    ws: &mut WorkspaceState,
    id: DocumentId,
) -> Result<crate::drawing_models::OpenModels, Error> {
    let drawing = ws
        .require_drawing(id)
        .map_err(|e| Error(e.to_string()))?
        .document()
        .clone();
    ws.drawing_models(id, &drawing)
        .map_err(|e| Error(e.to_string()))
}

/// Point the drawing at another model; `json` is a `SetModelReferenceArgs`.
pub(super) fn set_drawing_model(
    ws: &mut WorkspaceState,
    id: DocumentId,
    json: &str,
) -> Result<(), Error> {
    let none = DrawingModels::default();
    edit_drawing_wire(ws, id, &none, &[], METHOD_DRAWING_SET_MODEL_REFERENCE, json).map(|_| ())
}

fn edit_drawing_wire(
    ws: &mut WorkspaceState,
    id: DocumentId,
    models: &DrawingModels<'_>,
    source_params: &[(String, oblikovati_foundation::Quantity)],
    method: &str,
    json: &str,
) -> Result<Vec<u8>, Error> {
    let (reply, _) = ws
        .edit_drawing(id, method, |doc| {
            DrawingCommandSlice::dispatch_wire_with_params(doc, models, source_params, method, json)
        })
        .map_err(|e| Error(e.to_string()))?;
    if method == METHOD_DRAWING_SET_MODEL_REFERENCE {
        ws.relink_document_references(id);
    }
    Ok(reply.into_bytes())
}

fn dispatch_drawing_query(
    ws: &WorkspaceState,
    id: DocumentId,
    models: &DrawingModels<'_>,
    source_params: &[(String, oblikovati_foundation::Quantity)],
    method: &str,
    json: &str,
) -> Result<Vec<u8>, Error> {
    let doc = ws
        .document(id)
        .and_then(OpenDocument::as_drawing)
        .ok_or_else(|| Error("drawing: active document must be a Drawing".into()))?
        .document();
    DrawingCommandSlice::dispatch_query_with_params(doc, models, source_params, method, json)
        .map(String::into_bytes)
        .map_err(|e| Error(e.to_string()))
}

fn resolve_drawing_source_params(
    ws: &WorkspaceState,
    drawing_id: DocumentId,
) -> Vec<(String, oblikovati_foundation::Quantity)> {
    let drawing = ws.require_drawing(drawing_id).ok();
    let source = drawing.and_then(|it| ws.own_model_of(drawing_id, it.document()));
    let Some(src) = source else {
        return Vec::new();
    };
    ws.document(src)
        .and_then(OpenDocument::parameters)
        .map(scaled_source_params)
        .unwrap_or_default()
}

/// Positive numeric source parameters, with `Length` values converted by the source sheet's
/// `working_scale()` (centimetres per working unit) for drawing-view evaluation.
pub(super) fn scaled_source_params(
    params: &ParameterSheet,
) -> Vec<(String, oblikovati_foundation::Quantity)> {
    let scale = params.units().working_scale();
    params
        .ids()
        .iter()
        .filter_map(|id| params.get(*id))
        .filter_map(|rec| {
            let quantity = scaled_positive_quantity(rec.last_good_value.as_ref(), scale)?;
            Some((rec.name.clone(), quantity))
        })
        .collect()
}

/// Positive finite numeric parameter value with `Length` converted by the source document's
/// `working_scale()` so drawing views see centimetre-based kernel lengths.
fn scaled_positive_quantity(
    value: Option<&ParameterValue>,
    scale: f64,
) -> Option<oblikovati_foundation::Quantity> {
    let Some(ParameterValue::Numeric(q)) = value else {
        return None;
    };
    if !q.value.is_finite() || q.value <= 0.0 {
        return None;
    }
    let mut scaled = *q;
    if scaled.dimension == oblikovati_foundation::Dimension::Length {
        scaled.value *= scale;
    }
    Some(scaled)
}

/// The current result of the part `src`; an assembly has none.
pub(crate) fn evaluated_source_part(
    ws: &mut WorkspaceState,
    src: DocumentId,
) -> Result<Option<Arc<EvaluatedPart>>, Error> {
    let needs_eval = ws
        .document(src)
        .and_then(OpenDocument::as_part)
        .is_some_and(|session| {
            ws.dependencies().part_snapshot(src).is_none() || session.requires_update()
        });
    if needs_eval {
        let _ = ws.evaluate_part(src).map_err(|e| Error(e.to_string()))?;
    }
    Ok(ws.dependencies().part_snapshot(src).cloned())
}

pub(super) fn active_assembly_id(ws: &WorkspaceState) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("assembly: no active document".into()))?;
    if ws
        .document(id)
        .and_then(OpenDocument::as_assembly)
        .is_none()
    {
        return Err(Error(
            "assembly: active document must be an Assembly".into(),
        ));
    }
    Ok(id)
}

pub(super) fn active_drawing_id(ws: &WorkspaceState) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("drawing: no active document".into()))?;
    if ws.document(id).and_then(OpenDocument::as_drawing).is_none() {
        return Err(Error("drawing: active document must be a Drawing".into()));
    }
    Ok(id)
}

pub(super) fn request_str(request: &[u8]) -> Result<&str, Error> {
    if request.is_empty() {
        return Ok("{}");
    }
    std::str::from_utf8(request).map_err(|e| Error(format!("invalid UTF-8 wire JSON: {e}")))
}
