// SPDX-License-Identifier: GPL-2.0-only
//! Runtime wire dispatch for `#4171` certified affine + nonlinear 2D sketch drag.

use super::wire_server::{WireRequest, WireResponse};
use crate::scripts::ScriptDocumentOwner;
use oblikovati_api::wire::{METHOD_SKETCH_TRANSFORM, TransformSketchArgs, TransformSketchResult};
use oblikovati_model::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    history::DocumentSnapshot,
    quantity::Dimension,
    sketch::{ConstrainedDragOutcome, Sketch2D, SketchDragDecline, SketchEntityId, SketchPoint2D},
};

pub(super) fn try_dispatch_certified_sketch_drag<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    owner: &mut D,
) -> Option<WireResponse> {
    if req.method != METHOD_SKETCH_TRANSFORM {
        return None;
    }
    let args: TransformSketchArgs = serde_json::from_slice(payload).ok()?;
    let commit = parse_drag_op(args.op.as_str())?;
    let delta = match decode_finite_vector(args.vector.as_deref().unwrap_or_default()) {
        Ok(vec) => vec,
        Err(msg) => return Some(WireResponse::err(req.id, msg)),
    };
    let entities = args.entities.as_deref().unwrap_or_default();
    match owner.certified_sketch_drag(args.sketch_index, entities, delta, commit) {
        Ok(Some(())) => Some(encode_empty_transform(req.id)),
        Ok(None) => None,
        Err(err) => Some(WireResponse::err(req.id, err)),
    }
}

fn parse_drag_op(op: &str) -> Option<bool> {
    match op {
        "drag" => Some(true),
        "dragPreview" => Some(false),
        _ => None,
    }
}

fn decode_finite_vector(vector: &[f64]) -> Result<[f64; 2], String> {
    if vector.len() != 2 || !vector[0].is_finite() || !vector[1].is_finite() {
        return Err(format!(
            "sketch.transform vector {vector:?}: expected [dx, dy] with finite numbers"
        ));
    }
    Ok([vector[0], vector[1]])
}

fn encode_empty_transform(id: u64) -> WireResponse {
    match serde_json::to_value(TransformSketchResult::default()) {
        Ok(val) => WireResponse::ok(id, val),
        Err(err) => WireResponse::err(id, format!("wire encode sketch.transform: {err}")),
    }
}

pub(crate) fn compute_certified_sketch_drag(
    snapshot: &DocumentSnapshot,
    sketch_index: i64,
    entities: &[u64],
    delta_user: [f64; 2],
) -> Result<(DocumentSketchId, Sketch2D, bool), String> {
    if entities.is_empty() {
        return Err("sketch.transform entities []: expected at least one entity id".into());
    }
    let sketch_id = resolve_sketch_id(&snapshot.sketches, sketch_index)?;
    let delta_cm = convert_delta_to_cm(snapshot, delta_user);
    let geom = snapshot
        .sketches
        .get(sketch_id)
        .map_err(|e| e.to_string())?
        .geometry();
    let targets = collect_targets(geom, entities, delta_cm)?;
    let certified = certify_drag(snapshot, geom, &targets)?;
    let changed = !certified.same_recipe(geom);
    Ok((sketch_id, certified, changed))
}

fn convert_delta_to_cm(snapshot: &DocumentSnapshot, delta_user: [f64; 2]) -> [f64; 2] {
    let units = snapshot.parameters.units();
    [
        units.from_preferred(delta_user[0], Dimension::Length).value,
        units.from_preferred(delta_user[1], Dimension::Length).value,
    ]
}

fn certify_drag(
    snapshot: &DocumentSnapshot,
    geom: &Sketch2D,
    targets: &[SketchPoint2D],
) -> Result<Sketch2D, String> {
    match geom
        .certify_constrained_point_drag_default(&snapshot.parameters, &[], targets)
        .map_err(|e| e.to_string())?
    {
        ConstrainedDragOutcome::Certified(cert) => Ok(cert.into_candidate()),
        ConstrainedDragOutcome::Declined(decline) => Err(format_decline(&decline)),
    }
}

fn format_decline(decline: &SketchDragDecline) -> String {
    format!("sketch.transform certified drag declined: {decline:?}")
}

fn resolve_sketch_id(
    sketches: &DocumentSketches,
    raw_index: i64,
) -> Result<DocumentSketchId, String> {
    let list = sketches.sketches();
    if raw_index >= 0
        && let Some(placed) = list.get(raw_index as usize)
    {
        return Ok(placed.id());
    }
    list.last()
        .map(|s| s.id())
        .ok_or_else(|| format!("sketch index {raw_index}: expected an existing sketch"))
}

fn collect_targets(
    geom: &Sketch2D,
    entities: &[u64],
    delta_cm: [f64; 2],
) -> Result<Vec<SketchPoint2D>, String> {
    let mut ids = Vec::new();
    for &raw in entities {
        push_entity_points(geom, raw, &mut ids)?;
    }
    ids.sort_by_key(|id| id.0);
    ids.dedup();
    ids.into_iter()
        .map(|id| shifted_point(geom, id, delta_cm))
        .collect()
}

fn push_entity_points(
    geom: &Sketch2D,
    raw: u64,
    out: &mut Vec<SketchEntityId>,
) -> Result<(), String> {
    let id = SketchEntityId(raw);
    if geom.point(id).is_ok() {
        out.push(id);
        return Ok(());
    }
    if let Ok(line) = geom.line(id) {
        out.extend(line.endpoints);
        return Ok(());
    }
    if let Some(circle) = geom.circles().iter().find(|c| c.id == id) {
        out.push(circle.center);
        return Ok(());
    }
    Err(format!(
        "sketch.transform entity {raw}: expected an owned sketch entity"
    ))
}

fn shifted_point(
    geom: &Sketch2D,
    id: SketchEntityId,
    delta_cm: [f64; 2],
) -> Result<SketchPoint2D, String> {
    let pt = geom.point(id).map_err(|e| e.to_string())?;
    Ok(SketchPoint2D {
        id,
        position: [pt.position[0] + delta_cm[0], pt.position[1] + delta_cm[1]],
    })
}
