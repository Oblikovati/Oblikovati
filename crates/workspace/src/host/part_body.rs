// SPDX-License-Identifier: GPL-2.0-only
//! Part feature, datum, B-Rep, work-surface, and body wire routing for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, contract::Material, types::PhysicalProperties, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{AnalyticBodyProperties, PartFeatureKind, PartFeatureSlice};

pub(super) const METHODS: &[&str] = &[
    METHOD_FEATURES_LIST,
    METHOD_FEATURES_ADD,
    METHOD_FEATURES_GET,
    METHOD_FEATURES_EDIT,
    METHOD_FEATURES_DELETE,
    METHOD_FEATURES_DEPENDENCIES,
    METHOD_FEATURES_RENAME,
    METHOD_FEATURES_REORDER,
    METHOD_FEATURES_SET_SUPPRESSED,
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
    METHOD_BODY_FACE_GEOMETRY,
    METHOD_BODY_EDGE_GEOMETRY,
    METHOD_BODY_FACE_EVALUATE,
    METHOD_BODY_EDGE_EVALUATE,
    METHOD_BODY_LOCATE_USING_POINT,
    METHOD_BODY_MINIMUM_DISTANCE,
    METHOD_BODY_RANGE_BOX,
    METHOD_BODY_IS_POINT_INSIDE,
    METHOD_BODY_VALIDATE,
    METHOD_BODY_SHELLS,
    METHOD_BODY_WIRES,
    METHOD_BODY_CONVEXITY_EDGES,
    METHOD_BODY_FIND_USING_RAY,
    METHOD_BODY_CALCULATE_FACETS,
    METHOD_BODY_CALCULATE_STROKES,
    METHOD_BODY_BIND_TRANSIENT_KEY,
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
    METHOD_MODEL_PHYSICAL_PROPERTIES,
    METHOD_THREADS_TABLE_QUERY,
    METHOD_THREADS_RESOLVE,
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
        METHOD_MODEL_PHYSICAL_PROPERTIES => Some(model_physical_properties(ws)),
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

fn model_physical_properties(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let density = resolve_density(ws, id, 0.0, "")?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let count = evaluated.solid_body_count();
    let (mass_g, vol_mm3, area_mm2, moment) = accumulate_solid_properties(count, |idx| {
        let props = evaluated
            .solid_body_properties(idx)
            .map_err(|e| Error(e.to_string()))?;
        convert_mass_properties(&props, density)
    })?;
    let centroid = if mass_g > 0.0 {
        moment.map(|c| c / (mass_g * 10.0))
    } else {
        [0.0; 3]
    };
    encode_wire_reply(&PhysicalProperties {
        mass: mass_g,
        volume: vol_mm3 / 1000.0,
        area: area_mm2 / 100.0,
        density,
        centroid,
    })
}

fn accumulate_solid_properties<F>(
    count: usize,
    mut body_mass: F,
) -> Result<(f64, f64, f64, [f64; 3]), Error>
where
    F: FnMut(usize) -> Result<MassPropertiesResult, Error>,
{
    let (mut mass_g, mut vol_mm3, mut area_mm2) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut moment = [0.0_f64; 3];
    for idx in 0..count {
        let m = body_mass(idx)?;
        mass_g += m.mass_g;
        vol_mm3 += m.volume_mm3;
        area_mm2 += m.surface_area_mm2;
        moment[0] += m.centroid_x_mm * m.mass_g;
        moment[1] += m.centroid_y_mm * m.mass_g;
        moment[2] += m.centroid_z_mm * m.mass_g;
    }
    Ok((mass_g, vol_mm3, area_mm2, moment))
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
    let result = assemble_mass_properties(props, density);
    verify_finite_mass_properties(&result)?;
    Ok(result)
}

fn assemble_mass_properties(props: &AnalyticBodyProperties, density: f64) -> MassPropertiesResult {
    let c = props.geometry.centroid.map(|v| v * 10.0);
    let t = props.inertia.map(|row| row.map(|v| v * density * 100.0));
    let mut r = base_mass_properties(props, density, c);
    r.inertia_xx_gmm2 = t[0][0];
    r.inertia_yy_gmm2 = t[1][1];
    r.inertia_zz_gmm2 = t[2][2];
    r.inertia_xy_gmm2 = t[0][1];
    r.inertia_yz_gmm2 = t[1][2];
    r.inertia_zx_gmm2 = t[2][0];
    r
}

fn base_mass_properties(
    props: &AnalyticBodyProperties,
    density: f64,
    [cx, cy, cz]: [f64; 3],
) -> MassPropertiesResult {
    MassPropertiesResult {
        volume_mm3: props.geometry.volume * 1000.0,
        surface_area_mm2: props.area * 100.0,
        mass_g: props.geometry.volume * density,
        density_g_cm3: density,
        centroid_x_mm: cx,
        centroid_y_mm: cy,
        centroid_z_mm: cz,
        principal_moments_gmm2: props.principal_moments.map(|v| v * density * 100.0),
        principal_axes: props.principal_axes,
        ..MassPropertiesResult::default()
    }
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
