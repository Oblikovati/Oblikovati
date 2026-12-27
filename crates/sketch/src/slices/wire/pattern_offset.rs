// SPDX-License-Identifier: GPL-2.0-only
//! Sketch rectangular/circular pattern and 2D curve offset wire handlers.

use super::{
    SketchWireContext, alloc_entity, decode_args, encode_reply, parse_angle_rad, parse_length_cm,
    resolve_sketch_id,
};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{Sketch2D, SketchArc2D, SketchEntityId, SketchSelectionTransform},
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

fn offset_single_entity(
    ctx: &mut SketchWireContext<'_>,
    src: &Sketch2D,
    dst: &mut Sketch2D,
    eid: SketchEntityId,
    d: f64,
) -> Result<SketchEntityId, Error> {
    if let Ok(line) = src.line(eid) {
        return offset_line(ctx, src, dst, line.endpoints, d);
    }
    if let Ok(circle) = src.circle(eid) {
        return offset_circle(ctx, src, dst, circle.center, circle.radius, d);
    }
    let arc = src.arc(eid).map_err(|_| unknown_offset_entity_err(eid))?;
    offset_arc(ctx, src, dst, *arc, d)
}

fn unknown_offset_entity_err(eid: SketchEntityId) -> Error {
    Error(format!(
        "entity {}: expected line, circle, or arc in sketch",
        eid.0
    ))
}

fn offset_line(
    ctx: &mut SketchWireContext<'_>,
    src: &Sketch2D,
    dst: &mut Sketch2D,
    endpoints: [SketchEntityId; 2],
    dist: f64,
) -> Result<SketchEntityId, Error> {
    let pt = |id| {
        src.point(id)
            .map(|p| p.position)
            .map_err(|e| Error(e.to_string()))
    };
    let (a, b) = (pt(endpoints[0])?, pt(endpoints[1])?);
    let n = line_offset_normal(a, b, endpoints, dist)?;
    let shifted = ([a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]]);
    insert_offset_line(ctx, dst, shifted.0, shifted.1)
}

fn line_offset_normal(
    a: [f64; 2],
    b: [f64; 2],
    endpoints: [SketchEntityId; 2],
    dist: f64,
) -> Result<[f64; 2], Error> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy);
    if len == 0.0 {
        return Err(Error(format!(
            "line {endpoints:?}: expected non-degenerate length"
        )));
    }
    Ok([-dy / len * dist, dx / len * dist])
}

fn insert_offset_line(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    a: [f64; 2],
    b: [f64; 2],
) -> Result<SketchEntityId, Error> {
    let (p0, p1, lid) = (
        alloc_entity(ctx.allocator)?,
        alloc_entity(ctx.allocator)?,
        alloc_entity(ctx.allocator)?,
    );
    dst.add_defining_point(p0, a)
        .map_err(|e| Error(e.to_string()))?;
    dst.add_defining_point(p1, b)
        .map_err(|e| Error(e.to_string()))?;
    dst.add_line(lid, [p0, p1])
        .map_err(|e| Error(e.to_string()))?;
    Ok(lid)
}

fn offset_circle(
    ctx: &mut SketchWireContext<'_>,
    src: &Sketch2D,
    dst: &mut Sketch2D,
    center_id: SketchEntityId,
    r: f64,
    d: f64,
) -> Result<SketchEntityId, Error> {
    let nr = validate_positive_offset_radius(r, d)?;
    let center = src
        .point(center_id)
        .map_err(|e| Error(e.to_string()))?
        .position;
    let (cid, id) = (alloc_entity(ctx.allocator)?, alloc_entity(ctx.allocator)?);
    dst.add_defining_point(cid, center)
        .map_err(|e| Error(e.to_string()))?;
    dst.add_circle(id, cid, nr)
        .map_err(|e| Error(e.to_string()))?;
    Ok(id)
}

fn validate_positive_offset_radius(r: f64, d: f64) -> Result<f64, Error> {
    let nr = r + d;
    if nr <= 0.0 {
        return Err(Error(format!(
            "offset radius {nr} (radius {r} + distance {d}): expected positive radius"
        )));
    }
    Ok(nr)
}

fn offset_arc(
    ctx: &mut SketchWireContext<'_>,
    src: &Sketch2D,
    dst: &mut Sketch2D,
    arc: SketchArc2D,
    dist: f64,
) -> Result<SketchEntityId, Error> {
    let [c, s, e] = arc_positions(src, arc)?;
    let (ns, ne) = (radial_offset(c, s, dist)?, radial_offset(c, e, dist)?);
    insert_offset_arc(ctx, dst, c, [ns, ne], arc.counter_clockwise)
}

fn arc_positions(src: &Sketch2D, arc: SketchArc2D) -> Result<[[f64; 2]; 3], Error> {
    let c = src
        .point(arc.center)
        .map_err(|e| Error(e.to_string()))?
        .position;
    let s = src
        .point(arc.start)
        .map_err(|e| Error(e.to_string()))?
        .position;
    let e = src
        .point(arc.end)
        .map_err(|e| Error(e.to_string()))?
        .position;
    Ok([c, s, e])
}

fn insert_offset_arc(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    c: [f64; 2],
    ends: [[f64; 2]; 2],
    ccw: bool,
) -> Result<SketchEntityId, Error> {
    let [cid, sid, eid] = [
        add_offset_point(ctx, dst, c)?,
        add_offset_point(ctx, dst, ends[0])?,
        add_offset_point(ctx, dst, ends[1])?,
    ];
    let aid = alloc_entity(ctx.allocator)?;
    dst.add_arc(aid, cid, [sid, eid], ccw)
        .map_err(|err| Error(err.to_string()))?;
    Ok(aid)
}

fn add_offset_point(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    pos: [f64; 2],
) -> Result<SketchEntityId, Error> {
    let id = alloc_entity(ctx.allocator)?;
    dst.add_defining_point(id, pos)
        .map_err(|err| Error(err.to_string()))?;
    Ok(id)
}

fn radial_offset(center: [f64; 2], pt: [f64; 2], dist: f64) -> Result<[f64; 2], Error> {
    let (dx, dy) = (pt[0] - center[0], pt[1] - center[1]);
    let r = dx.hypot(dy);
    let new_r = r + dist;
    if r == 0.0 || new_r <= 0.0 {
        return Err(Error(format!(
            "arc offset radius {new_r}: expected positive radius"
        )));
    }
    let scale = new_r / r;
    Ok([center[0] + dx * scale, center[1] + dy * scale])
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
