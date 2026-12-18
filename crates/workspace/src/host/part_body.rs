// SPDX-License-Identifier: GPL-2.0-only
//! Part feature, datum, B-Rep, work-surface, and body wire routing for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, contract::Material, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{AnalyticBodyProperties, PartFeatureKind, PartFeatureSlice};

pub(super) const METHODS: &[&str] = &[
    METHOD_FEATURES_LIST,
    METHOD_FEATURES_ADD,
    METHOD_FEATURES_GET,
    METHOD_FEATURES_EDIT,
    METHOD_FEATURES_RENAME,
    METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_REDEFINE,
    METHOD_WORK_PLANES_FLIP_NORMAL,
    METHOD_WORK_PLANES_LIST,
    METHOD_WORK_AXES_CREATE,
    METHOD_WORK_AXES_LIST,
    METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_POINTS_LIST,
    METHOD_BODY_LIST,
    METHOD_BODY_DELETE,
    METHOD_BODY_RENAME,
    METHOD_BODY_SET_VISIBLE,
    METHOD_BODY_PHYSICAL_PROPS,
    METHOD_BODY_FACE_GEOMETRY,
    METHOD_BODY_EDGE_GEOMETRY,
    METHOD_BODY_CALCULATE_STROKES,
    METHOD_BODY_RANGE_BOX,
    METHOD_BODY_FIND_USING_RAY,
    METHOD_BODY_FACE_EVALUATE,
    METHOD_BODY_EDGE_EVALUATE,
    METHOD_BODY_LOCATE_USING_POINT,
    METHOD_BODY_MINIMUM_DISTANCE,
    METHOD_ANALYSIS_CONTINUITY,
    METHOD_ANALYSIS_MASS_PROPERTIES,
    METHOD_ANALYSIS_MEASURE,
    METHOD_ANALYSIS_MODEL_HEALTH,
    METHOD_FREEFORM_SET_LEVEL,
    METHOD_FREEFORM_MOVE_VERTICES,
    METHOD_FREEFORM_CREASE_EDGES,
    METHOD_FREEFORM_GET_CAGE,
    METHOD_FREEFORM_CONVERT_TO_NURBS,
    METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
    METHOD_INSPECT_DEVIATION_MAP,
    METHOD_BREP_LIST,
    METHOD_BREP_CREATE_PRIMITIVE,
    METHOD_BREP_CREATE_FROM_DEFINITION,
    METHOD_BREP_DESCRIBE,
    METHOD_BREP_DELETE,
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
    METHOD_SKETCH_PROJECT_CUT_EDGES,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_FEATURES_LIST => Some(features_list()),
        METHOD_BODY_PHYSICAL_PROPS => Some(body_properties(ws, request)),
        METHOD_ANALYSIS_MASS_PROPERTIES => Some(analysis_mass_properties(ws, request)),
        METHOD_BODY_FACE_GEOMETRY => Some(body_face_geometry(ws, request)),
        _ if METHODS.contains(&method) => Some(dispatch_part_slice(ws, method, request)),
        _ => None,
    }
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
    compute_body_mass_properties(ws, args.body_index, args.density_g_cm3, &args.accuracy)
}

fn analysis_mass_properties(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: MassPropertiesArgs = decode_wire_arguments(METHOD_ANALYSIS_MASS_PROPERTIES, request)?;
    compute_body_mass_properties(ws, 0, args.density_g_cm3, &args.accuracy)
}

fn compute_body_mass_properties(
    ws: &mut WorkspaceState,
    body_index: i64,
    density_g_cm3: f64,
    accuracy: &str,
) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let density = resolve_density(ws, id, density_g_cm3, accuracy)?;
    let index = usize::try_from(body_index).map_err(|_| {
        Error(format!(
            "body index {body_index}: expected non-negative solid body index"
        ))
    })?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let props = evaluated
        .solid_body_properties(index)
        .map_err(|e| Error(e.to_string()))?;
    let result = convert_mass_properties(&props, density)?;
    encode_wire_reply(&result)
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
    let result = assemble_mass_properties_result(props, density, [cx, cy, cz]);
    verify_finite_mass_properties(&result)?;
    Ok(result)
}

fn assemble_mass_properties_result(
    props: &AnalyticBodyProperties,
    density: f64,
    [cx, cy, cz]: [f64; 3],
) -> MassPropertiesResult {
    let t = props.inertia.map(|row| row.map(|v| v * density * 100.0));
    let (vol, area, pm, pa) = (
        props.geometry.volume,
        props.area,
        props.principal_moments.map(|v| v * density * 100.0),
        props.principal_axes,
    );
    build_mass_dto(vol, area, density, [cx, cy, cz], t, pm, pa)
}

fn build_mass_dto(
    vol: f64,
    area: f64,
    density: f64,
    [cx, cy, cz]: [f64; 3],
    t: [[f64; 3]; 3],
    principal_moments_gmm2: [f64; 3],
    principal_axes: [[f64; 3]; 3],
) -> MassPropertiesResult {
    let mut out = MassPropertiesResult {
        volume_mm3: vol * 1000.0,
        surface_area_mm2: area * 100.0,
        mass_g: vol * density,
        density_g_cm3: density,
        centroid_x_mm: cx,
        centroid_y_mm: cy,
        centroid_z_mm: cz,
        principal_moments_gmm2,
        principal_axes,
        ..MassPropertiesResult::default()
    };
    fill_inertia_components(&mut out, t);
    out
}

fn fill_inertia_components(out: &mut MassPropertiesResult, t: [[f64; 3]; 3]) {
    out.inertia_xx_gmm2 = t[0][0];
    out.inertia_yy_gmm2 = t[1][1];
    out.inertia_zz_gmm2 = t[2][2];
    out.inertia_xy_gmm2 = t[0][1];
    out.inertia_yz_gmm2 = t[1][2];
    out.inertia_zx_gmm2 = t[2][0];
}

fn verify_finite_mass_properties(r: &MassPropertiesResult) -> Result<(), Error> {
    if !all_mass_scalars_finite(r) || !all_inertia_scalars_finite(r) {
        return Err(Error(format!(
            "converted body properties {r:?}: expected finite API units"
        )));
    }
    Ok(())
}

fn all_mass_scalars_finite(r: &MassPropertiesResult) -> bool {
    [r.volume_mm3, r.surface_area_mm2, r.mass_g, r.density_g_cm3]
        .into_iter()
        .chain([r.centroid_x_mm, r.centroid_y_mm, r.centroid_z_mm])
        .all(f64::is_finite)
}

fn all_inertia_scalars_finite(r: &MassPropertiesResult) -> bool {
    [r.inertia_xx_gmm2, r.inertia_yy_gmm2, r.inertia_zz_gmm2]
        .into_iter()
        .chain([r.inertia_xy_gmm2, r.inertia_yz_gmm2, r.inertia_zx_gmm2])
        .chain(r.principal_moments_gmm2)
        .all(f64::is_finite)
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
    METHOD_FEATURES_RENAME,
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
