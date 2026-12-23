// SPDX-License-Identifier: GPL-2.0-only
//! Pre-resolution of 3D B-Rep edge/face polylines and facet silhouette meshes on `WorkspaceState`
//! for `sketch.project` and `sketch.projectSilhouette` (#4306).

use super::decode_wire_arguments;
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_sketch::{SketchPlane, SketchWireSession};
use std::collections::BTreeMap;

// tol:geometric — B-Rep stroke/facet chordal deflection tolerance (cm) for 2D sketch projection.
const BREP_PROJ_TOL_CM: f64 = 0.02;

pub(super) fn prepare_brep_projection_state(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
    session: &mut SketchWireSession,
    method: &str,
    request: &[u8],
) {
    if [METHOD_SKETCH_PROJECT, METHOD_SKETCH_PROJECT_SILHOUETTE].contains(&method) {
        session.set_host_planes(current_sketch_planes(ws, doc_id));
    }
    if method == METHOD_SKETCH_PROJECT {
        let map = collect_project_polylines(ws, doc_id, request);
        session.set_host_brep_polylines(map);
    } else if method == METHOD_SKETCH_PROJECT_SILHOUETTE {
        let facets = collect_silhouette_facets(ws, doc_id, request);
        session.set_host_silhouette_facets(facets);
    }
}

/// The planes from the current replay. A sketch without a plane is absent, and the projection
/// refuses it by name.
fn current_sketch_planes(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
) -> BTreeMap<u64, SketchPlane> {
    let Some(mut doc) = clone_part(ws, doc_id) else {
        return BTreeMap::new();
    };
    let Ok(evaluated) = ws.part_service_mut(doc_id).evaluate(&mut doc) else {
        return BTreeMap::new();
    };
    let ids = doc.sketches().sketches().iter().map(|sketch| sketch.id());
    ids.filter_map(|id| Some((id.0, evaluated.sketch_plane(&doc, id).ok()?)))
        .collect()
}

fn collect_project_polylines(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
    request: &[u8],
) -> BTreeMap<String, Vec<Vec<[f64; 3]>>> {
    let Ok(args) = decode_wire_arguments::<ProjectGeometryArgs>(METHOD_SKETCH_PROJECT, request)
    else {
        return BTreeMap::new();
    };
    let Some(mut doc) = clone_part(ws, doc_id) else {
        return BTreeMap::new();
    };
    let svc = ws.part_service_mut(doc_id);
    let bodies = list_body_topologies(&mut doc, svc);
    resolve_ref_map(&mut doc, svc, &bodies, &args.refs.unwrap_or_default())
}

fn resolve_ref_map(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    refs: &[String],
) -> BTreeMap<String, Vec<Vec<[f64; 3]>>> {
    let mut map = BTreeMap::new();
    for raw in refs {
        let trimmed = raw.trim();
        let polylines = resolve_one_brep_ref(doc, svc, bodies, trimmed);
        if !polylines.is_empty() {
            map.insert(trimmed.to_owned(), polylines);
        }
    }
    map
}

fn resolve_one_brep_ref(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    trimmed: &str,
) -> Vec<Vec<[f64; 3]>> {
    if let Some(idx) = parse_ref_idx(trimmed, "body/") {
        return query_body_strokes(doc, svc, idx as i64);
    }
    if let Some(idx) = parse_ref_idx(trimmed, "face/") {
        return resolve_global_face_strokes(doc, svc, bodies, idx);
    }
    if let Some(idx) = parse_ref_idx(trimmed, "edge/") {
        return resolve_global_edge_polyline(doc, svc, bodies, idx);
    }
    let clean = trimmed
        .strip_prefix("face:")
        .or_else(|| trimmed.strip_prefix("edge:"))
        .unwrap_or(trimmed);
    resolve_key_polylines(doc, svc, bodies, clean)
}

fn parse_ref_idx(trimmed: &str, prefix: &str) -> Option<usize> {
    trimmed
        .strip_prefix(prefix)
        .and_then(|s| s.parse::<usize>().ok())
}

fn resolve_key_polylines(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    key: &str,
) -> Vec<Vec<[f64; 3]>> {
    for (bi, body) in bodies.iter().enumerate() {
        if has_key(body.edges.as_deref(), key) {
            return sample_edge_polyline(doc, svc, bi as i64, key);
        }
        if has_key(body.faces.as_deref(), key) {
            return query_face_strokes(doc, svc, bi as i64, key);
        }
    }
    Vec::new()
}

fn has_key(items: Option<&[TopologyRef]>, key: &str) -> bool {
    items.unwrap_or_default().iter().any(|item| item.key == key)
}

fn resolve_global_face_strokes(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    target: usize,
) -> Vec<Vec<[f64; 3]>> {
    let mut offset = 0usize;
    for (bi, body) in bodies.iter().enumerate() {
        let faces = body.faces.as_deref().unwrap_or_default();
        if target < offset + faces.len() {
            return query_face_strokes(doc, svc, bi as i64, &faces[target - offset].key);
        }
        offset += faces.len();
    }
    Vec::new()
}

fn resolve_global_edge_polyline(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    target: usize,
) -> Vec<Vec<[f64; 3]>> {
    let mut offset = 0usize;
    for (bi, body) in bodies.iter().enumerate() {
        let edges = body.edges.as_deref().unwrap_or_default();
        if target < offset + edges.len() {
            return sample_edge_polyline(doc, svc, bi as i64, &edges[target - offset].key);
        }
        offset += edges.len();
    }
    Vec::new()
}

fn sample_edge_polyline(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    body_index: i64,
    edge_key: &str,
) -> Vec<Vec<[f64; 3]>> {
    let Some(range) = query_edge_range(doc, svc, body_index, edge_key) else {
        return Vec::new();
    };
    let inputs: Vec<f64> = (0..=16)
        .map(|i| range[0] + (range[1] - range[0]) * (i as f64 / 16.0))
        .collect();
    let args = edge_eval_args(body_index, edge_key, inputs);
    let Some(res): Option<BodyEdgeEvaluateResult> =
        call_part(doc, svc, METHOD_BODY_EDGE_EVALUATE, &args)
    else {
        return Vec::new();
    };
    let pts: Vec<[f64; 3]> = res.points.unwrap_or_default().as_chunks::<3>().0.to_vec();
    (!pts.is_empty()).then_some(vec![pts]).unwrap_or_default()
}

fn edge_eval_args(body_index: i64, edge_key: &str, inputs: Vec<f64>) -> BodyEdgeEvaluateArgs {
    BodyEdgeEvaluateArgs {
        body_index,
        body_key: String::new(),
        edge_key: edge_key.to_owned(),
        mode: String::new(),
        inputs: Some(inputs),
    }
}

fn query_edge_range(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    body_index: i64,
    edge_key: &str,
) -> Option<[f64; 2]> {
    let args = BodyEdgeGeometryArgs {
        body_index,
        body_key: String::new(),
        edge_key: edge_key.to_owned(),
        as_nurbs: false,
    };
    let val: serde_json::Value = call_part(doc, svc, METHOD_BODY_EDGE_GEOMETRY, &args)?;
    let arr = val.get("paramRange")?.as_array()?;
    Some([arr.first()?.as_f64()?, arr.get(1)?.as_f64()?])
}

fn query_face_strokes(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    body_index: i64,
    face_key: &str,
) -> Vec<Vec<[f64; 3]>> {
    let args = FaceFacetsArgs {
        body_index,
        face_key: face_key.to_owned(),
        tolerance: BREP_PROJ_TOL_CM,
    };
    call_part::<_, StrokeSetResult>(doc, svc, METHOD_FACE_CALCULATE_STROKES, &args)
        .map(unpack_strokes)
        .unwrap_or_default()
}

fn query_body_strokes(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    body_index: i64,
) -> Vec<Vec<[f64; 3]>> {
    let args = CalculateStrokesArgs {
        body_index,
        tolerance: BREP_PROJ_TOL_CM,
    };
    call_part::<_, StrokeSetResult>(doc, svc, METHOD_BODY_CALCULATE_STROKES, &args)
        .map(unpack_strokes)
        .unwrap_or_default()
}

fn unpack_strokes(strokes: StrokeSetResult) -> Vec<Vec<[f64; 3]>> {
    let verts: Vec<[f64; 3]> = strokes
        .vertex_coordinates
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .to_vec();
    let lengths = strokes.polyline_lengths.unwrap_or_default();
    if lengths.is_empty() {
        return (!verts.is_empty())
            .then_some(vec![verts])
            .unwrap_or_default();
    }
    slice_polylines(&verts, &lengths)
}

fn slice_polylines(verts: &[[f64; 3]], lengths: &[i64]) -> Vec<Vec<[f64; 3]>> {
    let mut out = Vec::new();
    let mut cursor = 0usize;
    for &len in lengths {
        let n = usize::try_from(len).unwrap_or(0);
        if n >= 2 && cursor + n <= verts.len() {
            out.push(verts[cursor..cursor + n].to_vec());
        }
        cursor = cursor.saturating_add(n);
    }
    out
}

fn collect_silhouette_facets(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
    request: &[u8],
) -> Vec<(FacetSetResult, bool)> {
    let Ok(args) =
        decode_wire_arguments::<ProjectSilhouetteArgs>(METHOD_SKETCH_PROJECT_SILHOUETTE, request)
    else {
        return Vec::new();
    };
    let Some(mut doc) = clone_part(ws, doc_id) else {
        return Vec::new();
    };
    let svc = ws.part_service_mut(doc_id);
    let bodies = list_body_topologies(&mut doc, svc);
    let has_surfaces = !doc.features().features().is_empty() && has_work_surfaces(&mut doc, svc);
    resolve_silhouette_targets(&mut doc, svc, &bodies, args.face_ref.trim(), has_surfaces)
}

fn resolve_silhouette_targets(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    target: &str,
    surf: bool,
) -> Vec<(FacetSetResult, bool)> {
    if target == "all" {
        return all_body_facets(doc, svc, bodies.len(), surf);
    }
    if let Some(bi) = parse_prefixed_i64(target, "body/") {
        return query_body_facets(doc, svc, bi)
            .map(|f| vec![(f, surf)])
            .unwrap_or_default();
    }
    resolve_face_silhouette_target(doc, svc, bodies, target, surf)
}

fn all_body_facets(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    count: usize,
    surf: bool,
) -> Vec<(FacetSetResult, bool)> {
    (0..count)
        .filter_map(|bi| query_body_facets(doc, svc, bi as i64).map(|f| (f, surf)))
        .collect()
}

fn parse_prefixed_i64(target: &str, prefix: &str) -> Option<i64> {
    target.strip_prefix(prefix)?.parse::<i64>().ok()
}

fn resolve_face_silhouette_target(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    target: &str,
    surf: bool,
) -> Vec<(FacetSetResult, bool)> {
    if let Some(fi) = parse_prefixed_usize(target, "face/") {
        return global_face_facets(doc, svc, bodies, fi, surf);
    }
    let clean = target.strip_prefix("face:").unwrap_or(target);
    find_named_face_facets(doc, svc, bodies, clean, surf)
}

fn parse_prefixed_usize(target: &str, prefix: &str) -> Option<usize> {
    target.strip_prefix(prefix)?.parse::<usize>().ok()
}

fn find_named_face_facets(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    clean: &str,
    surf: bool,
) -> Vec<(FacetSetResult, bool)> {
    for (bi, body) in bodies.iter().enumerate() {
        if has_key(body.faces.as_deref(), clean)
            && let Some(f) = query_face_facets(doc, svc, bi as i64, clean)
        {
            return vec![(f, surf)];
        }
    }
    Vec::new()
}

fn global_face_facets(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    bodies: &[BodyTopology],
    target: usize,
    has_surfaces: bool,
) -> Vec<(FacetSetResult, bool)> {
    let mut offset = 0usize;
    for (bi, body) in bodies.iter().enumerate() {
        let faces = body.faces.as_deref().unwrap_or_default();
        if target < offset + faces.len() {
            return query_face_facets(doc, svc, bi as i64, &faces[target - offset].key)
                .map(|f| vec![(f, has_surfaces)])
                .unwrap_or_default();
        }
        offset += faces.len();
    }
    Vec::new()
}

fn query_body_facets(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    body_index: i64,
) -> Option<FacetSetResult> {
    let args = CalculateFacetsArgs {
        body_index,
        tolerance: BREP_PROJ_TOL_CM,
        include_texture_map: false,
    };
    call_part(doc, svc, METHOD_BODY_CALCULATE_FACETS, &args)
}

fn query_face_facets(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    body_index: i64,
    face_key: &str,
) -> Option<FacetSetResult> {
    let args = FaceFacetsArgs {
        body_index,
        face_key: face_key.to_owned(),
        tolerance: BREP_PROJ_TOL_CM,
    };
    call_part(doc, svc, METHOD_FACE_CALCULATE_FACETS, &args)
}

fn list_body_topologies(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
) -> Vec<BodyTopology> {
    call_part::<_, ReferenceKeysResult>(
        doc,
        svc,
        METHOD_MODEL_REFERENCE_KEYS,
        &serde_json::json!({}),
    )
    .and_then(|r| r.bodies)
    .unwrap_or_default()
}

fn has_work_surfaces(doc: &mut PartDocument, svc: &mut PartEvaluationService) -> bool {
    call_part::<_, ListWorkSurfacesResult>(
        doc,
        svc,
        METHOD_WORK_SURFACES_LIST,
        &serde_json::json!({}),
    )
    .and_then(|r| r.surfaces)
    .is_some_and(|s| !s.is_empty())
}

fn call_part<Req: serde::Serialize, Res: serde::de::DeserializeOwned>(
    doc: &mut PartDocument,
    svc: &mut PartEvaluationService,
    method: &str,
    req: &Req,
) -> Option<Res> {
    let json = serde_json::to_string(req).ok()?;
    let raw = PartFeatureSlice::dispatch_wire(doc, svc, method, &json).ok()?;
    serde_json::from_str(&raw).ok()
}

fn clone_part(ws: &WorkspaceState, doc_id: DocumentId) -> Option<PartDocument> {
    ws.document(doc_id)
        .and_then(OpenDocument::as_part)
        .map(|s| s.document().clone())
}
