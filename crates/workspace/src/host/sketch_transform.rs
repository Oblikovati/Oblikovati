// SPDX-License-Identifier: GPL-2.0-only
//! Exact `sketch.transform` rigid, copy, stretch, and scale operations
//! (`move`, `rotate`, `copy`, `mirror`, `stretch`, `scale`).

use super::{
    encode_wire_reply,
    sketch::{active_part, active_part_id, sketch_err},
    sketch_drag::decode_vector_cm,
    sketch_entity_input::resolve_sketch_id,
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, Document, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{SketchEntityId, SketchToolKind, SketchToolSlice};
use std::collections::BTreeMap;

enum ExactTransformOp {
    Move([f64; 2]),
    Stretch([f64; 2]),
    Rotate { center: [f64; 2], radians: f64 },
    Scale { base: [f64; 2], factor: f64 },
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
    let vec = || decode_transform_vec(args.vector.as_deref());
    match args.op.as_str() {
        "move" => vec().map(ExactTransformOp::Move),
        "stretch" => vec().map(ExactTransformOp::Stretch),
        "rotate" => decode_rotate_op(doc, args),
        "scale" => decode_scale_op(doc, args),
        "copy" => vec().map(ExactTransformOp::Copy),
        "mirror" => Ok(ExactTransformOp::Mirror(SketchEntityId(args.mirror_line))),
        other => Err(Error(format!(
            "sketch.transform op {other:?}: expected move, rotate, copy, mirror, stretch, or scale"
        ))),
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

fn decode_scale_op(
    doc: &PartDocument,
    args: &TransformSketchArgs,
) -> Result<ExactTransformOp, Error> {
    let base = match args.center.as_deref() {
        Some(raw) if !raw.is_empty() => decode_vector_cm(METHOD_SKETCH_TRANSFORM, Some(raw))?,
        _ => [0.0, 0.0],
    };
    let factor = parse_scale_factor(doc, args)?;
    Ok(ExactTransformOp::Scale { base, factor })
}

fn parse_scale_factor(doc: &PartDocument, args: &TransformSketchArgs) -> Result<f64, Error> {
    if let Some(raw) = args.vector.as_deref()
        && !raw.is_empty()
    {
        return parse_scale_vector(raw);
    }
    if !args.angle.trim().is_empty() {
        return parse_scale_expression(doc, &args.angle);
    }
    Err(Error(
        "sketch.transform scale: expected a positive finite scale factor in vector or angle".into(),
    ))
}

fn parse_scale_vector(raw: &[f64]) -> Result<f64, Error> {
    let factor = match raw {
        [sx] => *sx,
        [sx, sy] if *sy == 0.0 || (*sx - *sy).abs() <= 1e-9 => *sx,
        _ => {
            return Err(Error(format!(
                "sketch.transform scale vector {raw:?}: expected uniform positive [factor] or [factor, factor]"
            )));
        }
    };
    validate_positive_factor(factor)
}

fn parse_scale_expression(doc: &PartDocument, source: &str) -> Result<f64, Error> {
    if let Ok(q) = doc.parameters().evaluate_expression(source)
        && q.dimension == Dimension::Unitless
    {
        return validate_positive_factor(q.value);
    }
    let parsed = source
        .trim()
        .parse::<f64>()
        .map_err(|err| Error(format!("sketch.transform scale factor {source:?}: {err}")))?;
    validate_positive_factor(parsed)
}

fn validate_positive_factor(factor: f64) -> Result<f64, Error> {
    if factor.is_finite() && factor > 0.0 {
        return Ok(factor);
    }
    Err(Error(format!(
        "sketch.transform scale factor {factor:?}: expected a finite positive scale factor"
    )))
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
        ExactTransformOp::Copy(_) | ExactTransformOp::Mirror(_) => {
            apply_copy_op(part, geom, entities, op).map(Some)
        }
        in_place => apply_in_place_op(part, geom, entities, in_place).map(|()| None),
    }
}

fn apply_in_place_op(
    part: &mut PartDocument,
    geom: &mut oblikovati_sketch::Sketch2D,
    entities: &[SketchEntityId],
    op: ExactTransformOp,
) -> Result<(), DomainError> {
    use ExactTransformOp as Op;
    match op {
        Op::Move(d) | Op::Stretch(d) => geom
            .translate_entities(entities, d)
            .map_err(sketch_err)
            .map(|_| ()),
        Op::Rotate { center, radians } => geom
            .rotate_entities(entities, center, radians)
            .map_err(sketch_err)
            .map(|_| ()),
        Op::Scale { base, factor } => apply_scale_op(part, geom, entities, base, factor),
        Op::Copy(_) | Op::Mirror(_) => Ok(()),
    }
}

fn apply_scale_op(
    part: &mut PartDocument,
    geom: &mut oblikovati_sketch::Sketch2D,
    entities: &[SketchEntityId],
    base: [f64; 2],
    factor: f64,
) -> Result<(), DomainError> {
    let items = entities.iter().map(|id| id.0.to_string()).collect();
    let base_pt = format!("{} cm, {} cm", base[0], base[1]);
    let values = BTreeMap::from([
        ("entities".to_owned(), PanelValue::Selection(items)),
        ("points".to_owned(), PanelValue::Selection(vec![base_pt])),
        ("primary".to_owned(), PanelValue::Text(factor.to_string())),
    ]);
    part.edit_sketches_and_parameters(|_, parameters, ids, _| {
        SketchToolSlice::new(SketchToolKind::Scale)
            .edit_sketch(&values, geom, parameters, ids, None)
    })?;
    Ok(())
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
