// SPDX-License-Identifier: GPL-2.0-only
//! Exact `sketch.transform` rigid and copy operations (`move`, `rotate`, `copy`, `mirror`).

use super::{
    encode_wire_reply,
    sketch::{active_part, active_part_id, sketch_err},
    sketch_drag::decode_vector_cm,
    sketch_entity_input::resolve_sketch_id,
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Dimension, Document, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::SketchEntityId;

enum ExactTransformOp {
    Move([f64; 2]),
    Rotate { center: [f64; 2], radians: f64 },
    Copy([f64; 2]),
    Mirror(SketchEntityId),
}

pub(super) fn apply_exact_transform(
    ws: &mut WorkspaceState,
    args: &TransformSketchArgs,
) -> Result<Vec<u8>, Error> {
    let doc = active_part(ws)?;
    let entities = parse_entity_ids(args.entities.as_deref())?;
    let op = build_exact_op(doc, args)?;
    let part_id = active_part_id(ws)?;
    let (reply, _) = ws
        .edit_part(part_id, "Transform Sketch Geometry", |part| {
            commit_exact_op(part, args.sketch_index, &entities, op)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&reply)
}

fn build_exact_op(
    doc: &PartDocument,
    args: &TransformSketchArgs,
) -> Result<ExactTransformOp, Error> {
    match args.op.as_str() {
        "move" => Ok(ExactTransformOp::Move(decode_transform_vec(
            args.vector.as_deref(),
        )?)),
        "rotate" => decode_rotate_op(doc, args),
        "copy" => Ok(ExactTransformOp::Copy(decode_transform_vec(
            args.vector.as_deref(),
        )?)),
        "mirror" => Ok(ExactTransformOp::Mirror(SketchEntityId(args.mirror_line))),
        other => Err(Error(format!(
            "sketch.transform op {other:?}: expected move, rotate, copy, or mirror{}",
            other_way(other)
        ))),
    }
}

/// The API contract has no `scale` and no `stretch` (#4396), thus the refusal tells the way.
fn other_way(op: &str) -> &'static str {
    match op {
        "scale" => "; select the entities and run the command Sketch.Scale",
        "stretch" => "; use \"move\" with the identities of the points",
        _ => "",
    }
}

fn decode_transform_vec(raw: Option<&[f64]>) -> Result<[f64; 2], Error> {
    decode_vector_cm(METHOD_SKETCH_TRANSFORM, raw)
}

fn decode_rotate_op(
    doc: &PartDocument,
    args: &TransformSketchArgs,
) -> Result<ExactTransformOp, Error> {
    let center = decode_vector_cm(METHOD_SKETCH_TRANSFORM, args.center.as_deref())?;
    let radians = parse_rotation_angle(doc, &args.angle)?;
    Ok(ExactTransformOp::Rotate { center, radians })
}

fn parse_rotation_angle(doc: &PartDocument, source: &str) -> Result<f64, Error> {
    if let Ok(q) = doc.parameters().evaluate_expression(source)
        && q.dimension == Dimension::Angle
        && q.value.is_finite()
    {
        return Ok(q.value);
    }
    let parsed = doc
        .parameters()
        .units()
        .parse(source, Dimension::Angle)
        .map_err(|err| Error(format!("sketch.transform angle {source:?}: {err}")))?;
    if parsed.dimension != Dimension::Angle || !parsed.value.is_finite() {
        return Err(Error(format!(
            "sketch.transform angle {source:?}: expected a finite angle"
        )));
    }
    Ok(parsed.value)
}

fn parse_entity_ids(raw: Option<&[u64]>) -> Result<Vec<SketchEntityId>, Error> {
    let ids = raw.unwrap_or_default();
    if ids.is_empty() {
        return Err(Error(
            "sketch.transform entities []: expected at least one owned entity id".into(),
        ));
    }
    Ok(ids.iter().copied().map(SketchEntityId).collect())
}

fn commit_exact_op(
    part: &mut PartDocument,
    sketch_index: i64,
    entities: &[SketchEntityId],
    op: ExactTransformOp,
) -> Result<TransformSketchResult, DomainError> {
    let sketch_id = resolve_sketch_id(part, sketch_index)?;
    let mut geom = part
        .sketches()
        .get(sketch_id)
        .map_err(sketch_err)?
        .geometry()
        .clone();
    let created = apply_op_to_sketch(part, &mut geom, entities, op)?;
    part.replace_sketch_geometry(sketch_id, geom)?;
    Ok(TransformSketchResult { created })
}

fn apply_op_to_sketch(
    part: &mut PartDocument,
    geom: &mut oblikovati_sketch::Sketch2D,
    entities: &[SketchEntityId],
    op: ExactTransformOp,
) -> Result<Option<Vec<u64>>, DomainError> {
    match op {
        ExactTransformOp::Move(delta) => geom
            .translate_entities(entities, delta)
            .map(|_| None)
            .map_err(sketch_err),
        ExactTransformOp::Rotate { center, radians } => geom
            .rotate_entities(entities, center, radians)
            .map(|_| None)
            .map_err(sketch_err),
        ExactTransformOp::Copy(_) | ExactTransformOp::Mirror(_) => {
            apply_copy_op(part, geom, entities, op).map(Some)
        }
    }
}

fn apply_copy_op(
    part: &mut PartDocument,
    geom: &mut oblikovati_sketch::Sketch2D,
    entities: &[SketchEntityId],
    op: ExactTransformOp,
) -> Result<Vec<u64>, DomainError> {
    let mut reserve = || {
        part.base_mut()
            .reservations_mut()
            .allocate()
            .map(SketchEntityId)
    };
    let report = match op {
        ExactTransformOp::Copy(delta) => geom.copy_entities(entities, delta, &mut reserve),
        ExactTransformOp::Mirror(axis) => geom.mirror_entities(entities, axis, &mut reserve),
        _ => return Ok(Vec::new()),
    }
    .map_err(sketch_err)?;
    Ok(report.copies.into_iter().map(|id| id.0).collect())
}
