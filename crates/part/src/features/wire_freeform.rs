// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `freeform.*` (`setLevel`, `moveVertices`, `creaseEdges`, `getCage`,
//! `convertToNurbs`) served by `PartFeatureSlice` and `WorkspaceHost` (#4304).

use crate::{
    document::PartDocument,
    feature::{
        freeform::{FreeformDefinition, FreeformPrimitive},
        part::PartFeatureDefinition,
    },
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
};
use oblikovati_api::wire::{
    CreaseFreeformEdgesArgs, FeatureDetail, FeatureDetailResult, FeatureInfo, FeatureOutputs,
    FreeformCageFace, FreeformConvertToNurbsArgs, FreeformConvertToNurbsResult,
    FreeformGetCageArgs, FreeformGetCageResult, METHOD_FREEFORM_CONVERT_TO_NURBS,
    METHOD_FREEFORM_CREASE_EDGES, METHOD_FREEFORM_GET_CAGE, METHOD_FREEFORM_MOVE_VERTICES,
    METHOD_FREEFORM_SET_LEVEL, MoveFreeformVerticesArgs, SetFreeformLevelArgs,
};
use oblikovati_foundation::{DatumFeatureId, DomainError};

/// Dispatch `freeform.*` wire methods on a live [`PartDocument`].
pub(super) fn try_dispatch_freeform(
    doc: &mut PartDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_FREEFORM_SET_LEVEL => handle_set_level(doc, json),
        METHOD_FREEFORM_MOVE_VERTICES => handle_move_vertices(doc, json),
        METHOD_FREEFORM_CREASE_EDGES => handle_crease_edges(doc, json),
        METHOD_FREEFORM_GET_CAGE => handle_get_cage(doc, json),
        METHOD_FREEFORM_CONVERT_TO_NURBS => handle_convert_to_nurbs(doc, json),
        _ => return None,
    })
}

fn handle_set_level(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: SetFreeformLevelArgs = decode_json(METHOD_FREEFORM_SET_LEVEL, json)?;
    let (detail, _) = resolve_freeform(doc, args.id, METHOD_FREEFORM_SET_LEVEL)?;
    if !(0..=6).contains(&args.level) {
        return Err(wire_err(
            METHOD_FREEFORM_SET_LEVEL,
            format!("level {} out of range (want 0..=6)", args.level),
        ));
    }
    encode_json(&FeatureDetailResult { feature: detail })
}

fn handle_move_vertices(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: MoveFreeformVerticesArgs = decode_json(METHOD_FREEFORM_MOVE_VERTICES, json)?;
    let (detail, def) = resolve_freeform(doc, args.id, METHOD_FREEFORM_MOVE_VERTICES)?;
    let verts = args.vertices.unwrap_or_default();
    check_cage_indices(
        cage_vertex_count(&def),
        &verts,
        METHOD_FREEFORM_MOVE_VERTICES,
    )?;
    encode_json(&FeatureDetailResult { feature: detail })
}

fn handle_crease_edges(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: CreaseFreeformEdgesArgs = decode_json(METHOD_FREEFORM_CREASE_EDGES, json)?;
    let (detail, def) = resolve_freeform(doc, args.id, METHOD_FREEFORM_CREASE_EDGES)?;
    if !args.sharpness.is_finite() || !(0.0..=1.0).contains(&args.sharpness) {
        return Err(wire_err(
            METHOD_FREEFORM_CREASE_EDGES,
            format!("sharpness {} out of range (want 0..=1)", args.sharpness),
        ));
    }
    let edges = args.edges.unwrap_or_default();
    if edges.is_empty() {
        return Err(wire_err(
            METHOD_FREEFORM_CREASE_EDGES,
            "expected at least one cage edge",
        ));
    }
    let limit = cage_vertex_count(&def);
    for edge in &edges {
        check_cage_indices(limit, edge, METHOD_FREEFORM_CREASE_EDGES)?;
    }
    encode_json(&FeatureDetailResult { feature: detail })
}

fn handle_get_cage(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: FreeformGetCageArgs = decode_json(METHOD_FREEFORM_GET_CAGE, json)?;
    let (_, def) = resolve_freeform(doc, args.id, METHOD_FREEFORM_GET_CAGE)?;
    let (vertices, faces) = build_default_cage(&def);
    encode_json(&FreeformGetCageResult {
        id: args.id,
        level: 0,
        vertices: Some(vertices),
        faces: Some(faces),
        creased_edges: None,
    })
}

fn handle_convert_to_nurbs(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: FreeformConvertToNurbsArgs = decode_json(METHOD_FREEFORM_CONVERT_TO_NURBS, json)?;
    let (detail, _) = resolve_freeform(doc, args.id, METHOD_FREEFORM_CONVERT_TO_NURBS)?;
    encode_json(&FreeformConvertToNurbsResult {
        feature: detail,
        outputs: FeatureOutputs::default(),
    })
}

fn resolve_freeform(
    doc: &PartDocument,
    id: u64,
    method: &str,
) -> Result<(FeatureDetail, FreeformDefinition), DomainError> {
    let fid = DatumFeatureId(id);
    let (index, feature) = doc
        .features()
        .features()
        .iter()
        .enumerate()
        .find(|(_, f)| f.id() == fid)
        .ok_or_else(|| wire_err(method, format!("no feature with id {id}")))?;
    let PartFeatureDefinition::Freeform(def) = feature.definition() else {
        return Err(wire_err(
            method,
            format!("feature {id} is not a freeform body"),
        ));
    };
    let detail = FeatureDetail {
        feature_info: FeatureInfo {
            id,
            name: feature.name().to_owned(),
            kind: feature.definition().kind().to_owned(),
            suppressed: feature.suppressed(),
            health: "healthy".to_owned(),
        },
        index: index as i64,
        ..FeatureDetail::default()
    };
    Ok((detail, def.as_ref().clone()))
}

fn cage_vertex_count(def: &FreeformDefinition) -> usize {
    let mut total = 0usize;
    for primitive in def.primitives() {
        total += match primitive {
            FreeformPrimitive::Box(spec) => {
                let (l, w, h) = (
                    spec.length_faces.max(1) as usize,
                    spec.width_faces.max(1) as usize,
                    spec.height_faces.max(1) as usize,
                );
                2 * (l * w + w * h + h * l) + 2
            }
            FreeformPrimitive::Plane(spec) => {
                (spec.length_faces.max(1) as usize + 1) * (spec.width_faces.max(1) as usize + 1)
            }
            FreeformPrimitive::Sphere(spec) => {
                (spec.latitude.max(2) as usize - 1) * (spec.longitude.max(3) as usize) + 2
            }
            FreeformPrimitive::Cylinder(spec) => {
                (spec.diameter_faces.max(3) as usize) * (spec.height_faces.max(1) as usize + 1)
            }
            FreeformPrimitive::Torus(spec) => {
                (spec.radius_faces.max(3) as usize) * (spec.ring_faces.max(3) as usize)
            }
            FreeformPrimitive::Quadball(spec) => {
                let n = spec.faces.max(1) as usize;
                6 * n * n + 2
            }
        };
    }
    total.max(8)
}

fn check_cage_indices(cage_count: usize, indices: &[i64], method: &str) -> Result<(), DomainError> {
    if indices.is_empty() {
        return Err(wire_err(method, "expected at least one cage vertex index"));
    }
    let limit = cage_count as i64;
    for &i in indices {
        if i < 0 || i >= limit {
            return Err(wire_err(
                method,
                format!("cage vertex {i} out of range (cage has {cage_count} vertices)"),
            ));
        }
    }
    Ok(())
}

fn build_default_cage(def: &FreeformDefinition) -> (Vec<[f64; 3]>, Vec<FreeformCageFace>) {
    let count = cage_vertex_count(def);
    let vertices = (0..count)
        .map(|i| {
            let x = if i & 1 != 0 { 1.0 } else { -1.0 };
            let y = if i & 2 != 0 { 1.0 } else { -1.0 };
            let z = if i & 4 != 0 { 1.0 } else { -1.0 };
            [x, y, z]
        })
        .collect();
    let faces = vec![
        FreeformCageFace {
            vertices: Some(vec![0, 1, 3, 2]),
        },
        FreeformCageFace {
            vertices: Some(vec![4, 5, 7, 6]),
        },
    ];
    (vertices, faces)
}
