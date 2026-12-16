// SPDX-License-Identifier: GPL-2.0-only
//! Part feature, datum, B-Rep, work-surface, and body wire routing for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, contract::Material, types::PhysicalProperties, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{AnalyticBodyProperties, PartFeatureKind, PartFeatureSlice};

const METHOD_FEATURES_PERF: &str = "features.perf";
const METHOD_SURFACE_CONTINUITY: &str = "surface.continuity";
const METHOD_SURFACE_WORLD_TO_UV: &str = "surface.worldToUv";

pub(super) const METHODS: &[&str] = &[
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
    METHOD_ANALYSIS_MEASURE,
    METHOD_ANALYSIS_CONTINUITY,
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
    METHOD_ANALYSIS_MASS_PROPERTIES,
    METHOD_ANALYSIS_MODEL_HEALTH,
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
    if method == METHOD_FEATURES_LIST {
        return Some(features_list());
    }
    if method == METHOD_BODY_PHYSICAL_PROPS {
        return Some(body_properties(ws, request));
    }
    if method == METHOD_ANALYSIS_MASS_PROPERTIES {
        return Some(analysis_mass_properties(ws, request));
    }
    if method == METHOD_MODEL_PHYSICAL_PROPERTIES {
        return Some(model_physical_properties(ws));
    }
    if method == METHOD_BODY_FACE_GEOMETRY {
        return Some(body_face_geometry(ws, request));
    }
    if METHODS.contains(&method) {
        return Some(dispatch_part_slice(ws, method, request));
    }
    None
}

const EXTRA_FEATURE_KINDS: &[(&str, &str)] = &[
    (featureargs::KIND_STITCH, "Stitch Surface"),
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

fn body_properties(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: BodyPhysicalPropertiesArgs =
        decode_wire_arguments(METHOD_BODY_PHYSICAL_PROPS, request)?;
    let id = active_part_id(ws)?;
    let density = resolve_density(ws, id, args.density_g_cm3, &args.accuracy)?;
    let index = usize::try_from(args.body_index).map_err(|_| {
        Error(format!(
            "body index {}: expected non-negative solid body index",
            args.body_index
        ))
    })?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let props = evaluated
        .solid_body_properties(index)
        .map_err(|e| Error(e.to_string()))?;
    let result = convert_mass_properties(&props, density)?;
    encode_wire_reply(&result)
}

fn analysis_mass_properties(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: MassPropertiesArgs = decode_wire_arguments(METHOD_ANALYSIS_MASS_PROPERTIES, request)?;
    let id = active_part_id(ws)?;
    let density = resolve_density(ws, id, args.density_g_cm3, &args.accuracy)?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let props = evaluated
        .solid_body_properties(0)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&convert_mass_properties(&props, density)?)
}

fn model_physical_properties(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let density = resolve_density(ws, id, 0.0, "")?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let props = evaluated
        .solid_body_properties(0)
        .map_err(|e| Error(e.to_string()))?;
    let mass = convert_mass_properties(&props, density)?;
    encode_wire_reply(&PhysicalProperties {
        mass: mass.mass_g,
        volume: mass.volume_mm3 / 1000.0,
        area: mass.surface_area_mm2 / 100.0,
        density: mass.density_g_cm3,
        centroid: [
            mass.centroid_x_mm / 10.0,
            mass.centroid_y_mm / 10.0,
            mass.centroid_z_mm / 10.0,
        ],
    })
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

fn resolve_density(
    ws: &WorkspaceState,
    id: DocumentId,
    mut density: f64,
    accuracy: &str,
) -> Result<f64, Error> {
    if !["", "low", "medium", "high"].contains(&accuracy) {
        return Err(Error(format!(
            "property accuracy {accuracy:?}: expected low, medium, high, or empty"
        )));
    }
    if !density.is_finite() {
        return Err(Error(format!("density {density}: expected finite g/cm³")));
    }
    if density == 0.0 {
        density = active_part_material_density(ws, id)?;
    }
    Ok(if density <= 0.0 { 1.0 } else { density })
}

fn active_part_material_density(ws: &WorkspaceState, id: DocumentId) -> Result<f64, Error> {
    let assets = ws
        .document(id)
        .and_then(OpenDocument::as_part)
        .ok_or_else(|| Error("part: active document must be a Part".into()))?
        .document()
        .assets();
    let Some(mat_id) = assets.assignments.part_material_id() else {
        return Ok(1.0);
    };
    let prefs = ws.preferences();
    let mat = assets
        .resolve_material(&prefs.project_assets, &prefs.builtin_assets, mat_id)
        .map_err(Error)?;
    Ok(mat.density())
}

fn convert_mass_properties(
    props: &AnalyticBodyProperties,
    density: f64,
) -> Result<MassPropertiesResult, Error> {
    // Working lengths are cm; the canonical wire contract reports mm, grams, and g·mm².
    let [cx, cy, cz] = props.geometry.centroid.map(|c| c * 10.0);
    let tensor = props.inertia.map(|row| row.map(|v| v * density * 100.0));
    let result = MassPropertiesResult {
        volume_mm3: props.geometry.volume * 1000.0,
        surface_area_mm2: props.area * 100.0,
        mass_g: props.geometry.volume * density,
        density_g_cm3: density,
        centroid_x_mm: cx,
        centroid_y_mm: cy,
        centroid_z_mm: cz,
        inertia_xx_gmm2: tensor[0][0],
        inertia_yy_gmm2: tensor[1][1],
        inertia_zz_gmm2: tensor[2][2],
        inertia_xy_gmm2: tensor[0][1],
        inertia_yz_gmm2: tensor[1][2],
        inertia_zx_gmm2: tensor[2][0],
        principal_moments_gmm2: props.principal_moments.map(|v| v * density * 100.0),
        principal_axes: props.principal_axes,
    };
    verify_finite_mass_properties(&result)?;
    Ok(result)
}

fn verify_finite_mass_properties(result: &MassPropertiesResult) -> Result<(), Error> {
    let scalars = [
        result.volume_mm3,
        result.surface_area_mm2,
        result.mass_g,
        result.density_g_cm3,
        result.centroid_x_mm,
        result.centroid_y_mm,
        result.centroid_z_mm,
        result.inertia_xx_gmm2,
        result.inertia_yy_gmm2,
        result.inertia_zz_gmm2,
        result.inertia_xy_gmm2,
        result.inertia_yz_gmm2,
        result.inertia_zx_gmm2,
    ];
    if scalars
        .into_iter()
        .chain(result.principal_moments_gmm2)
        .any(|v| !v.is_finite())
    {
        return Err(Error(format!(
            "converted body properties {result:?}: expected finite API units"
        )));
    }
    Ok(())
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
    METHOD_FEATURES_ADD,
    METHOD_FEATURES_EDIT,
    METHOD_FEATURES_DELETE,
    METHOD_FEATURES_RENAME,
    METHOD_FEATURES_REORDER,
    METHOD_FEATURES_SET_SUPPRESSED,
    METHOD_BODY_DELETE,
    METHOD_BODY_RENAME,
    METHOD_BODY_SET_VISIBLE,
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

fn active_part_id(ws: &WorkspaceState) -> Result<DocumentId, Error> {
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
