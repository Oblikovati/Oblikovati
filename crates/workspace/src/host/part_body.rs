// SPDX-License-Identifier: GPL-2.0-only
//! Part feature, datum, B-Rep, work-surface, and body wire routing for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply, mass_properties};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{PartFeatureKind, PartFeatureSlice};

const METHOD_FEATURES_PERF: &str = "features.perf";
const METHOD_SURFACE_CONTINUITY: &str = "surface.continuity";
const METHOD_SURFACE_WORLD_TO_UV: &str = "surface.worldToUv";

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENTS_IMPORT,
    METHOD_FEATURES_LIST,
    METHOD_FEATURES_ADD,
    METHOD_FEATURES_GET,
    METHOD_FEATURES_EDIT,
    METHOD_FEATURES_DELETE,
    METHOD_FEATURES_RENAME,
    METHOD_FEATURES_REORDER,
    METHOD_FEATURES_SET_SUPPRESSED,
    METHOD_FEATURES_DEPENDENCIES,
    METHOD_FEATURES_PERF,
    METHOD_MODEL_STATES_LIST,
    METHOD_MODEL_STATES_CREATE,
    METHOD_MODEL_STATES_RENAME,
    METHOD_MODEL_STATES_COPY,
    METHOD_MODEL_STATES_ACTIVATE,
    METHOD_MODEL_STATES_DELETE,
    METHOD_MODEL_STATES_GET_TABLE,
    METHOD_MODEL_STATES_SET_TABLE,
    METHOD_MODEL_STATES_VERIFY_TABLE,
    METHOD_PART_DESIGN_VIEWS_LIST,
    METHOD_PART_DESIGN_VIEWS_COPY,
    METHOD_PART_DESIGN_VIEWS_RENAME,
    METHOD_PART_DESIGN_VIEWS_ACTIVATE,
    METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA,
    METHOD_PART_DESIGN_VIEWS_GET_CAMERA,
    METHOD_PART_DESIGN_VIEWS_SET_OPTIONS,
    METHOD_PART_DESIGN_VIEWS_SET_BODY_VISIBILITY,
    METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY,
    METHOD_DOCUMENT_GET_END_OF_PART,
    METHOD_DOCUMENT_SET_END_OF_PART,
    METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
    METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
    METHOD_FREEFORM_SET_LEVEL,
    METHOD_FREEFORM_MOVE_VERTICES,
    METHOD_FREEFORM_CREASE_EDGES,
    METHOD_FREEFORM_GET_CAGE,
    METHOD_FREEFORM_CONVERT_TO_NURBS,
    METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_REDEFINE,
    METHOD_WORK_PLANES_FLIP_NORMAL,
    METHOD_WORK_PLANES_LIST,
    METHOD_WORK_AXES_CREATE,
    METHOD_WORK_AXES_LIST,
    METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_POINTS_LIST,
    METHOD_WORK_FEATURES_DELETE,
    METHOD_WORK_FEATURES_SET_VISIBLE,
    METHOD_BODY_LIST,
    METHOD_BODY_DELETE,
    METHOD_BODY_RENAME,
    METHOD_BODY_SET_VISIBLE,
    METHOD_BODY_PHYSICAL_PROPS,
    METHOD_BODY_RANGE_BOX,
    METHOD_BODY_IS_POINT_INSIDE,
    METHOD_BODY_VALIDATE,
    METHOD_BODY_CALCULATE_FACETS,
    METHOD_BODY_EXISTING_FACETS,
    METHOD_BODY_FACET_TOLERANCES,
    METHOD_BODY_CALCULATE_STROKES,
    METHOD_BODY_EXISTING_STROKES,
    METHOD_BODY_STROKE_TOLERANCES,
    METHOD_BODY_SHELLS,
    METHOD_BODY_WIRES,
    METHOD_BODY_CONVEXITY_EDGES,
    METHOD_BODY_BIND_TRANSIENT_KEY,
    METHOD_BODY_FACE_GEOMETRY,
    METHOD_BODY_EDGE_GEOMETRY,
    METHOD_BODY_FACE_EVALUATE,
    METHOD_BODY_EDGE_EVALUATE,
    METHOD_BODY_LOCATE_USING_POINT,
    METHOD_BODY_FIND_USING_RAY,
    METHOD_BODY_MINIMUM_DISTANCE,
    METHOD_FACE_CALCULATE_FACETS,
    METHOD_FACE_CALCULATE_STROKES,
    METHOD_ANALYSIS_CONTINUITY,
    METHOD_ANALYSIS_MASS_PROPERTIES,
    METHOD_ANALYSIS_MEASURE,
    METHOD_ANALYSIS_MODEL_HEALTH,
    METHOD_FREEFORM_SET_LEVEL,
    METHOD_FREEFORM_MOVE_VERTICES,
    METHOD_FREEFORM_CREASE_EDGES,
    METHOD_FREEFORM_GET_CAGE,
    METHOD_FREEFORM_CONVERT_TO_NURBS,
    METHOD_SURFACE_CONTINUITY,
    METHOD_SURFACE_WORLD_TO_UV,
    METHOD_WIRE_OFFSET_PLANAR,
    METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
    METHOD_INSPECT_DEVIATION_MAP,
    METHOD_BREP_LIST,
    METHOD_BREP_CREATE_PRIMITIVE,
    METHOD_BREP_CREATE_FROM_DEFINITION,
    METHOD_BREP_TO_DEFINITION,
    METHOD_BREP_DESCRIBE,
    METHOD_BREP_COPY,
    METHOD_BREP_TRANSFORM,
    METHOD_BREP_BOOLEAN,
    METHOD_BREP_DELETE,
    METHOD_BREP_STITCH,
    METHOD_BREP_SPLIT_FACES,
    METHOD_BREP_DELETE_FACES,
    METHOD_BREP_SECTION_WITH_PLANE,
    METHOD_BREP_SILHOUETTE,
    METHOD_BREP_OFFSET_FACES,
    METHOD_BREP_RULED_SURFACE,
    METHOD_BREP_IMPRINT,
    METHOD_BREP_IDENTICAL_BODIES,
    METHOD_WORK_SURFACES_LIST,
    METHOD_WORK_SURFACES_GET,
    METHOD_WORK_SURFACES_RENAME,
    METHOD_WORK_SURFACES_SET_VISIBLE,
    METHOD_SYMMETRY_GET,
    METHOD_SYMMETRY_SET,
    METHOD_SYMMETRY_REALIZE,
    METHOD_COLLECTIONS_LIST,
    METHOD_COLLECTIONS_CREATE,
    METHOD_COLLECTIONS_RENAME,
    METHOD_COLLECTIONS_DELETE,
    METHOD_COLLECTIONS_ASSIGN_BODIES,
    METHOD_COLLECTIONS_SET_PROPERTIES,
    METHOD_MODEL_REFERENCE_KEYS,
    METHOD_MODEL_TREE,
    METHOD_MODEL_PHYSICAL_PROPERTIES,
    METHOD_THREADS_TABLE_QUERY,
    METHOD_THREADS_RESOLVE,
    METHOD_SKETCH_PROJECT_CUT_EDGES,
    METHOD_SKETCH3_D_CREATE,
    METHOD_SKETCH3_D_LIST,
    METHOD_SKETCH3_D_GET,
    METHOD_SKETCH3_D_DELETE,
    METHOD_SKETCH3_D_EDIT,
    METHOD_SKETCH3_D_EXIT_EDIT,
    METHOD_SKETCH3_D_SET_PROPERTY,
    METHOD_SKETCH3_D_SOLVE,
    METHOD_SKETCH3_D_CONSTRAINT_STATUS,
    METHOD_SKETCH3_D_REFERENCE_KEY,
    METHOD_SKETCH3_D_ENTITIES,
    METHOD_SKETCH3_D_ADD_ENTITY,
    METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
    METHOD_SKETCH3_D_EDIT_HELIX,
    METHOD_SKETCH3_D_INCLUDE,
    METHOD_SKETCH3_D_INCLUDE_SKETCH,
    METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
    METHOD_SKETCH3_D_CONSTRAINTS,
    METHOD_SKETCH3_D_ADD_CONSTRAINT,
    METHOD_SKETCH3_D_DELETE_CONSTRAINT,
    METHOD_SKETCH3_D_DIMENSIONS,
    METHOD_SKETCH3_D_ADD_DIMENSION,
    METHOD_SKETCH3_D_DRIVE_DIMENSION,
    METHOD_SKETCH3_D_TRANSFORM,
    METHOD_SKETCH3_D_PATHS,
    METHOD_SKETCH3_D_PROFILES,
    METHOD_SKETCH3_D_REGION_PROPERTIES,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_FEATURES_LIST => Some(features_list()),
        METHOD_BODY_PHYSICAL_PROPS => Some(mass_properties::body_properties(ws, request)),
        METHOD_MODEL_PHYSICAL_PROPERTIES => Some(mass_properties::model_physical_properties(ws)),
        METHOD_ANALYSIS_MASS_PROPERTIES => {
            Some(mass_properties::analysis_mass_properties(ws, request))
        }
        METHOD_BODY_FACE_GEOMETRY => Some(body_face_geometry(ws, request)),
        _ if METHODS.contains(&method) => Some(dispatch_part_slice(ws, method, request)),
        _ => None,
    }
}

const EXTRA_FEATURE_KINDS: &[(&str, &str)] = &[
    (
        featureargs::KIND_NON_PARAMETRIC_BASE_FEATURE,
        "Non-Parametric Base Feature",
    ),
    (featureargs::KIND_SPLIT_SOLID, "Split Solid"),
];

fn features_list() -> Result<Vec<u8>, Error> {
    let mut kinds: Vec<FeatureKindInfo> = PartFeatureKind::ALL
        .iter()
        .map(|k| FeatureKindInfo {
            kind: k.wire_kind().to_owned(),
            summary: k.label().to_owned(),
            ..FeatureKindInfo::default()
        })
        .collect();
    for &(kind, summary) in EXTRA_FEATURE_KINDS {
        kinds.push(FeatureKindInfo {
            kind: kind.to_owned(),
            summary: summary.to_owned(),
            ..FeatureKindInfo::default()
        });
    }
    encode_wire_reply(&ListFeatureKindsResult { kinds: Some(kinds) })
}

fn body_face_geometry(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: BodyFaceGeometryArgs = decode_wire_arguments(METHOD_BODY_FACE_GEOMETRY, request)?;
    let id = active_part_id(ws)?;
    let index = usize::try_from(args.body_index).map_err(|_| {
        Error(format!(
            "body index {}: expected non-negative solid body index",
            args.body_index
        ))
    })?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let reply = evaluated
        .solid_face_geometry(index, &args.face_key, args.as_nurbs)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&reply)
}

fn dispatch_part_slice(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let json = request_str(request)?;
    let mut candidate = clone_active_part(ws, id)?;
    let svc = ws.part_service_mut(id);
    let reply = PartFeatureSlice::dispatch_wire(&mut candidate, svc, method, json)
        .map_err(|e| Error(e.to_string()))?;
    if is_mutating_part_method(method) {
        commit_part_candidate(ws, id, method, candidate)?;
    }
    Ok(reply.into_bytes())
}

fn clone_active_part(
    ws: &WorkspaceState,
    id: DocumentId,
) -> Result<oblikovati_part::PartDocument, Error> {
    ws.document(id)
        .and_then(OpenDocument::as_part)
        .map(|s| s.document().clone())
        .ok_or_else(|| Error("part: active document must be a Part".into()))
}

fn commit_part_candidate(
    ws: &mut WorkspaceState,
    id: DocumentId,
    method: &str,
    candidate: oblikovati_part::PartDocument,
) -> Result<(), Error> {
    ws.edit_part(id, method, |doc| {
        *doc = candidate;
        Ok(())
    })
    .map_err(|e| Error(e.to_string()))?;
    Ok(())
}

const MUTATING_PART_METHODS: &[&str] = &[
    METHOD_DOCUMENTS_IMPORT,
    METHOD_DOCUMENT_SET_END_OF_PART,
    METHOD_MODEL_STATES_CREATE,
    METHOD_MODEL_STATES_RENAME,
    METHOD_MODEL_STATES_COPY,
    METHOD_MODEL_STATES_ACTIVATE,
    METHOD_MODEL_STATES_DELETE,
    METHOD_MODEL_STATES_SET_TABLE,
    METHOD_PART_DESIGN_VIEWS_COPY,
    METHOD_PART_DESIGN_VIEWS_RENAME,
    METHOD_PART_DESIGN_VIEWS_ACTIVATE,
    METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA,
    METHOD_PART_DESIGN_VIEWS_SET_OPTIONS,
    METHOD_PART_DESIGN_VIEWS_SET_BODY_VISIBILITY,
    METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY,
    METHOD_FEATURES_ADD,
    METHOD_FEATURES_EDIT,
    METHOD_FEATURES_DELETE,
    METHOD_FEATURES_RENAME,
    METHOD_FEATURES_REORDER,
    METHOD_FEATURES_SET_SUPPRESSED,
    METHOD_BODY_DELETE,
    METHOD_BODY_RENAME,
    METHOD_BODY_SET_VISIBLE,
    METHOD_FREEFORM_SET_LEVEL,
    METHOD_FREEFORM_MOVE_VERTICES,
    METHOD_FREEFORM_CREASE_EDGES,
    METHOD_FREEFORM_CONVERT_TO_NURBS,
    METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_REDEFINE,
    METHOD_WORK_PLANES_FLIP_NORMAL,
    METHOD_WORK_AXES_CREATE,
    METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_FEATURES_DELETE,
    METHOD_WORK_FEATURES_SET_VISIBLE,
    METHOD_WORK_SURFACES_RENAME,
    METHOD_WORK_SURFACES_SET_VISIBLE,
    METHOD_SYMMETRY_SET,
    METHOD_SYMMETRY_REALIZE,
    METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
    METHOD_COLLECTIONS_CREATE,
    METHOD_COLLECTIONS_RENAME,
    METHOD_COLLECTIONS_DELETE,
    METHOD_COLLECTIONS_ASSIGN_BODIES,
    METHOD_COLLECTIONS_SET_PROPERTIES,
    METHOD_SKETCH_PROJECT_CUT_EDGES,
    METHOD_SKETCH3_D_CREATE,
    METHOD_SKETCH3_D_DELETE,
    METHOD_SKETCH3_D_EDIT,
    METHOD_SKETCH3_D_EXIT_EDIT,
    METHOD_SKETCH3_D_SET_PROPERTY,
    METHOD_SKETCH3_D_ADD_ENTITY,
    METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
    METHOD_SKETCH3_D_EDIT_HELIX,
    METHOD_SKETCH3_D_INCLUDE,
    METHOD_SKETCH3_D_INCLUDE_SKETCH,
    METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
    METHOD_SKETCH3_D_ADD_CONSTRAINT,
    METHOD_SKETCH3_D_DELETE_CONSTRAINT,
    METHOD_SKETCH3_D_ADD_DIMENSION,
    METHOD_SKETCH3_D_DRIVE_DIMENSION,
    METHOD_SKETCH3_D_TRANSFORM,
];

fn is_mutating_part_method(method: &str) -> bool {
    MUTATING_PART_METHODS.contains(&method)
}

pub(super) fn active_part_id(ws: &WorkspaceState) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("part: no active document".into()))?;
    if ws.document(id).and_then(OpenDocument::as_part).is_none() {
        return Err(Error("part: active document must be a Part".into()));
    }
    Ok(id)
}

fn request_str(request: &[u8]) -> Result<&str, Error> {
    if request.is_empty() {
        return Ok("{}");
    }
    std::str::from_utf8(request).map_err(|e| Error(format!("invalid UTF-8 wire JSON: {e}")))
}
