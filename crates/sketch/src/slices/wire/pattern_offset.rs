// SPDX-License-Identifier: GPL-2.0-only
//! Sketch rectangular/circular pattern and 2D curve offset wire handlers.

use super::{
    SketchWireContext, decode_args, encode_reply, parse_angle_rad, parse_length_cm,
    resolve_sketch_id,
};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{
        Sketch2D, SketchEntityId, SketchError, SketchSelectionTransform, entity_id,
        offset_chain::OffsetChain,
    },
};
use oblikovati_api::{Error, wire::*};

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_ADD_PATTERN => add_pattern(ctx, request),
        METHOD_SKETCH_OFFSET => offset_entities(ctx, request),
        _ => return None,
    })
}

fn add_pattern(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddSketchPatternArgs = decode_args(METHOD_SKETCH_ADD_PATTERN, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let entities = parse_pattern_entities(args.entities.as_deref())?;
    let mut geom = clone_sketch_geom(ctx, sk_id)?;
    let created = dispatch_pattern_kind(ctx, &mut geom, &entities, &args)?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AddSketchPatternResult {
        created: Some(created),
    })
}

fn dispatch_pattern_kind(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    entities: &[SketchEntityId],
    args: &AddSketchPatternArgs,
) -> Result<Vec<u64>, Error> {
    match args.kind.trim().to_ascii_lowercase().as_str() {
        "rectangular" | "" => apply_rectangular_pattern(ctx, geom, entities, args),
        "circular" => apply_circular_pattern(ctx, geom, entities, args),
        other => Err(Error(format!(
            "pattern kind {other:?}: expected \"rectangular\" or \"circular\""
        ))),
    }
}

fn parse_pattern_entities(raw: Option<&[u64]>) -> Result<Vec<SketchEntityId>, Error> {
    let ids = raw.unwrap_or_default();
    if ids.is_empty() {
        return Err(Error(
            "entities []: expected at least one source entity id".into(),
        ));
    }
    Ok(ids.iter().copied().map(SketchEntityId).collect())
}

fn apply_rectangular_pattern(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    entities: &[SketchEntityId],
    args: &AddSketchPatternArgs,
) -> Result<Vec<u64>, Error> {
    let offsets = rectangular_offsets(ctx, args)?;
    let source = geom.clone();
    let mut created = Vec::new();
    for offset in offsets {
        let xform = SketchSelectionTransform::Move(offset);
        append_transformed_copy(ctx, geom, &source, entities, xform, &mut created)?;
    }
    Ok(created)
}

fn rectangular_offsets(
    ctx: &SketchWireContext<'_>,
    args: &AddSketchPatternArgs,
) -> Result<Vec<[f64; 2]>, Error> {
    let (c1, c2) = (args.count1.max(1) as usize, args.count2.max(1) as usize);
    let s1 = parse_length_cm(&args.spacing1, &ctx.units, 1.0)?;
    let s2 = parse_length_cm(&args.spacing2, &ctx.units, 1.0)?;
    let d1 = normalize_dir2(args.dir1.as_deref(), [1.0, 0.0])?;
    let d2 = normalize_dir2(args.dir2.as_deref(), [-d1[1], d1[0]])?;
    Ok(grid_cells(
        c1,
        c2,
        [d1[0] * s1, d1[1] * s1],
        [d2[0] * s2, d2[1] * s2],
    ))
}

fn grid_cells(c1: usize, c2: usize, step1: [f64; 2], step2: [f64; 2]) -> Vec<[f64; 2]> {
    (0..c1)
        .flat_map(|i| (0..c2).map(move |j| (i, j)))
        .filter(|&(i, j)| i != 0 || j != 0)
        .map(|(i, j)| {
            [
                step1[0] * i as f64 + step2[0] * j as f64,
                step1[1] * i as f64 + step2[1] * j as f64,
            ]
        })
        .collect()
}

fn apply_circular_pattern(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    entities: &[SketchEntityId],
    args: &AddSketchPatternArgs,
) -> Result<Vec<u64>, Error> {
    let count = args.count.max(1) as usize;
    let total = parse_angle_rad(&args.angle, &ctx.units, std::f64::consts::TAU)?;
    let center = extract_center(args.center.as_deref())?;
    let source = geom.clone();
    let mut created = Vec::new();
    for step in 1..count {
        let radians = total * (step as f64 / count as f64);
        let xform = SketchSelectionTransform::Rotate { center, radians };
        append_transformed_copy(ctx, geom, &source, entities, xform, &mut created)?;
    }
    Ok(created)
}

fn append_transformed_copy(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    src: &Sketch2D,
    entities: &[SketchEntityId],
    xform: SketchSelectionTransform,
    out: &mut Vec<u64>,
) -> Result<(), Error> {
    let report = dst
        .copy_transformed_selection(src, entities, xform, &mut || {
            ctx.allocator.allocate().map(SketchEntityId)
        })
        .map_err(|e| Error(format!("pattern copy: {e}")))?;
    out.extend(report.copies.into_iter().map(|id| id.0));
    Ok(())
}

fn offset_entities(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: OffsetSketchArgs = decode_args(METHOD_SKETCH_OFFSET, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let dist = require_nonzero_offset(&args.distance, &ctx.units)?;
    let targets = collect_offset_targets(&args)?;
    let mut geom = clone_sketch_geom(ctx, sk_id)?;
    let created = offset_entity_list(ctx, &mut geom, &targets, dist)?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&OffsetSketchResult {
        entity_id: created.first().copied().unwrap_or(0),
        kind: "offset".into(),
        created: Some(created),
    })
}

fn require_nonzero_offset(
    raw: &str,
    units: &oblikovati_foundation::UnitsOfMeasure,
) -> Result<f64, Error> {
    let dist = parse_length_cm(raw, units, 0.0)?;
    if !dist.is_finite() || dist == 0.0 {
        return Err(Error(format!(
            "distance {raw:?} ({dist}): expected non-zero finite length"
        )));
    }
    Ok(dist)
}

fn collect_offset_targets(args: &OffsetSketchArgs) -> Result<Vec<SketchEntityId>, Error> {
    if let Some(list) = args.entities.as_deref()
        && !list.is_empty()
        && list.iter().all(|&id| id > 0)
    {
        return Ok(list.iter().copied().map(SketchEntityId).collect());
    }
    if args.entity > 0 {
        return Ok(vec![SketchEntityId(args.entity)]);
    }
    Err(Error(format!(
        "entity {} / entities {:?}: expected at least one positive sketch entity id",
        args.entity, args.entities
    )))
}

fn offset_entity_list(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    targets: &[SketchEntityId],
    dist: f64,
) -> Result<Vec<u64>, Error> {
    let snapshot = geom.clone();
    let mut created = Vec::new();
    for &eid in targets {
        let new_id = offset_single_entity(ctx, &snapshot, geom, eid, dist)?;
        created.push(new_id.0);
    }
    Ok(created)
}

/// A positive distance is on the left side of a line, and outside a round curve.
fn offset_single_entity(
    ctx: &mut SketchWireContext<'_>,
    src: &Sketch2D,
    dst: &mut Sketch2D,
    eid: SketchEntityId,
    d: f64,
) -> Result<SketchEntityId, Error> {
    let refused = |cause: SketchError| Error(cause.to_string());
    let chain = OffsetChain::of(src, &[eid]).map_err(refused)?;
    let ids = &mut *ctx.allocator;
    let mut next = || entity_id(ids).map_err(|cause| SketchError::Definition(cause.to_string()));
    let made = chain.place(dst, (d * chain.outward(), false), &mut next);
    let made = made.map_err(refused)?;
    made.first().copied().ok_or_else(|| {
        Error(format!(
            "offset of entity {}: expected one new curve",
            eid.0
        ))
    })
}

fn normalize_dir2(raw: Option<&[f64]>, fallback: [f64; 2]) -> Result<[f64; 2], Error> {
    match raw {
        None | Some([]) => Ok(fallback),
        Some([x, y, ..]) if x.is_finite() && y.is_finite() => unit_vec2(*x, *y),
        Some(other) => Err(Error(format!(
            "direction {other:?}: expected finite [dx, dy] vector"
        ))),
    }
}

fn unit_vec2(x: f64, y: f64) -> Result<[f64; 2], Error> {
    let len = x.hypot(y);
    if len == 0.0 {
        return Err(Error(
            "direction [0.0, 0.0]: expected non-zero 2D vector".into(),
        ));
    }
    Ok([x / len, y / len])
}

fn extract_center(raw: Option<&[f64]>) -> Result<[f64; 2], Error> {
    match raw {
        None | Some([]) => Ok([0.0, 0.0]),
        Some([x, y, ..]) if x.is_finite() && y.is_finite() => Ok([*x, *y]),
        other => Err(Error(format!(
            "center {other:?}: expected finite [x, y] coordinates"
        ))),
    }
}

fn clone_sketch_geom(
    ctx: &SketchWireContext<'_>,
    sk_id: DocumentSketchId,
) -> Result<Sketch2D, Error> {
    Ok(ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone())
}
