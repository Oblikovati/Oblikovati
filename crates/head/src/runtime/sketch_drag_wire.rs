// SPDX-License-Identifier: GPL-2.0-only
//! Runtime wire dispatch for `#4171` certified affine + nonlinear 2D sketch drag.

use super::wire_server::{WireRequest, WireResponse};
use crate::scripts::ScriptDocumentOwner;
use oblikovati_api::wire::{METHOD_SKETCH_TRANSFORM, TransformSketchArgs, TransformSketchResult};
use oblikovati_model::sketch::{ConstrainedDragOutcome, Sketch2D, SketchEntityId, SketchPoint2D};

pub(super) fn try_dispatch_certified_sketch_drag<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    owner: &mut D,
) -> Option<WireResponse> {
    if req.method != METHOD_SKETCH_TRANSFORM {
        return None;
    }
    let args: TransformSketchArgs = serde_json::from_slice(payload).ok()?;
    let commit = match args.op.as_str() {
        "drag" => true,
        "dragPreview" => false,
        _ => return None,
    };
    let entities = args.entities.as_deref().unwrap_or_default();
    let vector = args.vector.as_deref().unwrap_or_default();
    if vector.len() != 2 || !vector[0].is_finite() || !vector[1].is_finite() {
        return Some(WireResponse::err(
            req.id,
            format!("sketch.transform vector {vector:?}: expected [dx, dy] with finite numbers"),
        ));
    }
    match owner.certified_sketch_drag(args.sketch_index, entities, [vector[0], vector[1]], commit) {
        Ok(Some(())) => Some(encode_empty_transform(req.id)),
        Ok(None) => None,
        Err(err) => Some(WireResponse::err(req.id, err)),
    }
}

fn encode_empty_transform(id: u64) -> WireResponse {
    match serde_json::to_value(TransformSketchResult::default()) {
        Ok(val) => WireResponse::ok(id, val),
        Err(err) => WireResponse::err(id, format!("wire encode sketch.transform: {err}")),
    }
}

pub(crate) fn compute_certified_sketch_drag(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    sketch_index: i64,
    entities: &[u64],
    delta_user: [f64; 2],
) -> Result<
    (
        oblikovati_model::document_sketch::DocumentSketchId,
        Sketch2D,
        bool,
    ),
    String,
> {
    if entities.is_empty() {
        return Err("sketch.transform entities []: expected at least one entity id".into());
    }
    let sketch_id = resolve_sketch_id(&snapshot.sketches, sketch_index)?;
    let units = snapshot.parameters.units();
    let delta_cm = [
        units
            .from_preferred(delta_user[0], oblikovati_model::quantity::Dimension::Length)
            .value,
        units
            .from_preferred(delta_user[1], oblikovati_model::quantity::Dimension::Length)
            .value,
    ];
    let geom = snapshot
        .sketches
        .get(sketch_id)
        .map_err(|e| e.to_string())?
        .geometry();
    let targets = collect_targets(geom, entities, delta_cm)?;
    let certified = match geom
        .certify_constrained_point_drag_default(&snapshot.parameters, &[], &targets)
        .map_err(|e| e.to_string())?
    {
        ConstrainedDragOutcome::Certified(cert) => cert.into_candidate(),
        ConstrainedDragOutcome::Declined(decline) => {
            return Err(format!(
                "sketch.transform certified drag declined: {decline:?}"
            ));
        }
    };
    let changed = !certified.same_recipe(geom);
    Ok((sketch_id, certified, changed))
}

fn resolve_sketch_id(
    sketches: &oblikovati_model::document_sketch::DocumentSketches,
    raw_index: i64,
) -> Result<oblikovati_model::document_sketch::DocumentSketchId, String> {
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
        let id = SketchEntityId(raw);
        if geom.point(id).is_ok() {
            ids.push(id);
        } else if let Ok(line) = geom.line(id) {
            ids.extend(line.endpoints);
        } else if let Some(circle) = geom.circles().iter().find(|c| c.id == id) {
            ids.push(circle.center);
        } else {
            return Err(format!(
                "sketch.transform entity {raw}: expected an owned sketch entity"
            ));
        }
    }
    ids.sort_by_key(|id| id.0);
    ids.dedup();
    ids.into_iter()
        .map(|id| {
            let pt = geom.point(id).map_err(|e| e.to_string())?;
            Ok(SketchPoint2D {
                id,
                position: [pt.position[0] + delta_cm[0], pt.position[1] + delta_cm[1]],
            })
        })
        .collect()
}
