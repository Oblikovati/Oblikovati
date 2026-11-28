// SPDX-License-Identifier: GPL-2.0-only
//! Edit seed hydration, plane-frame resolution, and request conversion for Part Pattern Mirror (#3918).
use oblikovati_automation::MirrorInputs;
use oblikovati_gui::{GuiMirrorEditSeed, GuiMirrorMode, GuiMirrorPlaneRef, GuiMirrorRequest};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{
        FeatureId,
        part::{PartFeatureDefinition, PartFeatureEvaluation},
        work_geometry::WorkGeometryEvaluation,
        work_plane::WorkPlaneResolver,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    sketch::SketchPlane,
};
use std::collections::BTreeMap;

pub(super) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    evaluation: Option<&PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> BTreeMap<FeatureId, GuiMirrorEditSeed> {
    let mut seeds = BTreeMap::new();
    for feature in snapshot.work_geometry.features() {
        let PartFeatureDefinition::Mirror(def) = feature.definition() else {
            continue;
        };
        let recipe = def.recipe();
        let plane_label = plane_label(snapshot, recipe.plane_ref, recipe.normal);
        let target_body_label = recipe
            .target_body
            .as_deref()
            .map(|key| body_label(snapshot, evaluation, history, guid, key));
        seeds.insert(
            feature.id(),
            GuiMirrorEditSeed {
                mode: recipe.mode,
                sources: recipe.sources.clone(),
                target_body: recipe.target_body.clone(),
                target_body_label,
                origin: recipe.origin,
                normal: recipe.normal,
                plane_ref: recipe.plane_ref,
                plane_label,
                remove_original: recipe.remove_original,
                solid_operation: recipe.solid_operation,
                compute_method: recipe.compute_method,
                included_surfaces: recipe.included_surfaces.clone(),
            },
        );
    }
    seeds
}

pub(super) fn request_to_inputs(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    request: &GuiMirrorRequest,
) -> Option<MirrorInputs> {
    let (origin, normal) = resolve_plane_origin_normal(datums, request)?;
    match request.mode {
        GuiMirrorMode::Features if request.sources.is_empty() => return None,
        GuiMirrorMode::Solid if request.target_body.is_none() => return None,
        _ => {}
    }
    let _ = snapshot;
    Some(MirrorInputs {
        mode: request.mode,
        sources: request.sources.clone(),
        target_body: request.target_body.clone(),
        origin,
        normal,
        plane_ref: request.plane_ref,
        remove_original: request.remove_original,
        solid_operation: request.solid_operation,
        compute_method: request.compute_method,
        included_surfaces: request.included_surfaces.clone(),
    })
}

pub(super) fn mirror_plane_frame(
    datums: &WorkGeometryEvaluation,
    request: &GuiMirrorRequest,
) -> Option<SketchPlane> {
    match request.plane_ref {
        Some(GuiMirrorPlaneRef::Origin(origin)) => Some(origin.sketch_plane()),
        Some(GuiMirrorPlaneRef::WorkPlane(id)) => datums.plane(id).ok(),
        Some(GuiMirrorPlaneRef::Custom { origin, normal }) => {
            plane_from_origin_normal(origin, normal)
        }
        None => {
            let normal = request.normal?;
            let origin = request.origin.unwrap_or([0.0; 3]);
            plane_from_origin_normal(origin, normal)
        }
    }
}

fn resolve_plane_origin_normal(
    datums: &WorkGeometryEvaluation,
    request: &GuiMirrorRequest,
) -> Option<([f64; 3], [f64; 3])> {
    match request.plane_ref {
        Some(GuiMirrorPlaneRef::Origin(origin)) => Some(([0.0; 3], origin.normal())),
        Some(GuiMirrorPlaneRef::WorkPlane(id)) => {
            let frame = datums.plane(id).ok()?;
            Some((frame.recipe().origin, frame.normal()))
        }
        Some(GuiMirrorPlaneRef::Custom { origin, normal }) => Some((origin, normal)),
        None => Some((request.origin.unwrap_or([0.0; 3]), request.normal?)),
    }
}

fn plane_from_origin_normal(origin: [f64; 3], normal: [f64; 3]) -> Option<SketchPlane> {
    let len = (normal[0].powi(2) + normal[1].powi(2) + normal[2].powi(2)).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        return None;
    }
    let n = normal.map(|c| c / len);
    let ref_vec = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let x = normalize3(cross3(ref_vec, n))?;
    let y = normalize3(cross3(n, x))?;
    SketchPlane::new(origin, x, y, Default::default()).ok()
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0].powi(2) + v[1].powi(2) + v[2].powi(2)).sqrt();
    (len.is_finite() && len > 1e-12).then(|| v.map(|c| c / len))
}

fn plane_label(
    snapshot: &DocumentSnapshot,
    plane_ref: Option<GuiMirrorPlaneRef>,
    normal: [f64; 3],
) -> String {
    match plane_ref {
        Some(GuiMirrorPlaneRef::Origin(origin)) => origin.label().to_string(),
        Some(GuiMirrorPlaneRef::WorkPlane(id)) => snapshot
            .work_geometry
            .get(id)
            .map(|f| f.name().to_string())
            .unwrap_or_else(|_| format!("Work Plane{}", id.0)),
        Some(GuiMirrorPlaneRef::Custom { .. }) | None => {
            if normal[0].abs() > 0.99 {
                "YZ Plane".to_string()
            } else if normal[1].abs() > 0.99 {
                "XZ Plane".to_string()
            } else if normal[2].abs() > 0.99 {
                "XY Plane".to_string()
            } else {
                "Planar Face".to_string()
            }
        }
    }
}

fn body_label(
    snapshot: &DocumentSnapshot,
    evaluation: Option<&PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    key: &[u8],
) -> String {
    let hex = encode_hex(key);
    if let Some(name) = snapshot.body_names.get(&hex) {
        return name.clone();
    }
    if let Some(eval) = evaluation {
        let mut solid_idx = 0usize;
        for (_, body) in eval.ordered_body_outputs() {
            if body.is_surface() {
                continue;
            }
            solid_idx += 1;
            if body
                .body_reference_key(history, guid)
                .is_ok_and(|k| k == key)
            {
                return format!("Solid{solid_idx}");
            }
        }
    }
    "1 Solid".to_string()
}

pub(super) fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err(format!("mirror body key {hex:?}: expected even hex length"));
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&hex[i..i + 2], 16)
                .map_err(|cause| format!("mirror body key {hex:?}: {cause}"))
        })
        .collect()
}

pub(super) fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
