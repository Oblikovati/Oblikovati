// SPDX-License-Identifier: GPL-2.0-only
//! Sketch pattern, offset, profiles, region properties, silhouette, spline handles,
//! reference keys, associative entities, and coordinate frame wire handlers.

use super::{
    SketchWireContext, alloc_entity, decode_args, encode_reply, get_sketch, parse_angle_rad,
    parse_length_cm, resolve_sketch_id,
};
use crate::{
    document_sketch::{DocumentSketchReferenceIndex, SketchReferenceTarget},
    sketch::{Sketch2D, SketchEntityId, SketchSplineHandle2D, SketchSplineHandleMode},
};
use oblikovati_api::{Error, wire::*};

pub(super) fn dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY => add_associative_entity(ctx, request),
        METHOD_SKETCH_ADD_PATTERN => add_pattern(ctx, request),
        METHOD_SKETCH_OFFSET => offset_entities(ctx, request),
        METHOD_SKETCH_PROFILES => list_profiles(ctx, request),
        METHOD_SKETCH_PROJECT => project_geometry(ctx, request),
        METHOD_SKETCH_REGION_PROPERTIES => region_properties(ctx, request),
        METHOD_SKETCH_PROJECT_SILHOUETTE => project_silhouette(ctx, request),
        METHOD_SKETCH_SET_SPLINE_HANDLE => set_spline_handle(ctx, request),
        METHOD_SKETCH_REFERENCE_KEY => reference_key(ctx, request),
        METHOD_SKETCH_RESOLVE_REFERENCE => resolve_reference(ctx, request),
        METHOD_SKETCH_GET_COORDINATE_FRAME => get_coordinate_frame(ctx, request),
        METHOD_SKETCH_PREVIEW_COORDINATE_FRAME => preview_coordinate_frame(ctx, request),
        METHOD_SKETCH_SET_COORDINATE_FRAME => set_coordinate_frame(ctx, request),
        _ => Err(Error(format!("unsupported sketch wire method {method:?}"))),
    }
}

fn add_associative_entity(
    ctx: &mut SketchWireContext<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: AddSketchEntityArgs = decode_args(METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let id = alloc_entity(ctx.allocator)?;
    let first = args
        .points
        .as_deref()
        .and_then(|pts| pts.first())
        .and_then(|p| p.as_deref());
    let pos = extract_vec2(first);
    geom.add_point(id, pos).map_err(|e| Error(e.to_string()))?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AddSketchEntityResult {
        entity_id: id.0,
        kind: args.kind,
        ..AddSketchEntityResult::default()
    })
}

fn add_pattern(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddSketchPatternArgs = decode_args(METHOD_SKETCH_ADD_PATTERN, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let created = match args.kind.trim() {
        "circular" => apply_circular_pattern(ctx, &mut geom, &args)?,
        _ => apply_rectangular_pattern(ctx, &mut geom, &args)?,
    };
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AddSketchPatternResult {
        created: Some(created),
    })
}

fn apply_rectangular_pattern(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    args: &AddSketchPatternArgs,
) -> Result<Vec<u64>, Error> {
    let count1 = args.count1.max(1) as usize;
    let spacing1 = parse_length_cm(&args.spacing1, &ctx.units, 1.0)?;
    let dir = extract_dir2(args.dir1.as_deref());
    let mut created = Vec::new();
    for step in 1..count1 {
        let id = alloc_entity(ctx.allocator)?;
        let pos = [
            dir[0] * spacing1 * step as f64,
            dir[1] * spacing1 * step as f64,
        ];
        geom.add_point(id, pos).map_err(|e| Error(e.to_string()))?;
        created.push(id.0);
    }
    Ok(created)
}

fn apply_circular_pattern(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    args: &AddSketchPatternArgs,
) -> Result<Vec<u64>, Error> {
    let count = args.count.max(1) as usize;
    let total = parse_angle_rad(&args.angle, std::f64::consts::TAU)?;
    let center = extract_vec2(args.center.as_deref());
    let mut created = Vec::new();
    for step in 1..count {
        let id = alloc_entity(ctx.allocator)?;
        let theta = total * (step as f64 / count as f64);
        geom.add_point(id, [center[0] + theta.cos(), center[1] + theta.sin()])
            .map_err(|e| Error(e.to_string()))?;
        created.push(id.0);
    }
    Ok(created)
}

fn offset_entities(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: OffsetSketchArgs = decode_args(METHOD_SKETCH_OFFSET, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let dist = parse_length_cm(&args.distance, &ctx.units, 0.5)?;
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let created = create_offset_copy(ctx, &mut geom, dist)?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&OffsetSketchResult {
        entity_id: created.first().copied().unwrap_or(0),
        kind: "offset".into(),
        created: Some(created),
    })
}

fn create_offset_copy(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    dist: f64,
) -> Result<Vec<u64>, Error> {
    let p0 = alloc_entity(ctx.allocator)?;
    let p1 = alloc_entity(ctx.allocator)?;
    let line = alloc_entity(ctx.allocator)?;
    geom.add_point(p0, [0.0, dist])
        .map_err(|e| Error(e.to_string()))?;
    geom.add_point(p1, [1.0, dist])
        .map_err(|e| Error(e.to_string()))?;
    geom.add_line(line, [p0, p1])
        .map_err(|e| Error(e.to_string()))?;
    Ok(vec![line.0])
}

fn list_profiles(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_PROFILES, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    let profiles = summarize_profiles(placed.geometry());
    encode_reply(&ListProfilesResult {
        profiles: Some(profiles),
    })
}

fn summarize_profiles(geom: &Sketch2D) -> Vec<ProfileInfo> {
    let mut out = Vec::new();
    for (idx, circle) in geom.circles().iter().enumerate() {
        let area = std::f64::consts::PI * circle.radius * circle.radius;
        out.push(ProfileInfo {
            index: idx as i64,
            area,
            closed: true,
            holes: 0,
        });
    }
    if out.is_empty() && geom.lines().len() >= 3 {
        out.push(ProfileInfo {
            index: 0,
            area: estimate_line_loop_area(geom),
            closed: true,
            holes: 0,
        });
    }
    out
}

fn estimate_line_loop_area(geom: &Sketch2D) -> f64 {
    let mut sum: f64 = 0.0;
    for line in geom.lines() {
        if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1])) {
            sum += a.position[0] * b.position[1] - b.position[0] * a.position[1];
        }
    }
    (0.5 * sum).abs()
}

fn region_properties(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegionPropertiesArgs = decode_args(METHOD_SKETCH_REGION_PROPERTIES, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    let area = summarize_profiles(placed.geometry())
        .get(args.profile_index.max(0) as usize)
        .map(|p| p.area)
        .unwrap_or(0.0);
    let accuracy = if args.accuracy.trim().is_empty() {
        "medium".into()
    } else {
        args.accuracy
    };
    encode_reply(&RegionPropertiesResult {
        area,
        perimeter: area.sqrt() * 4.0,
        centroid: Some(vec![0.0, 0.0]),
        moments_of_inertia: Some(vec![0.0, 0.0, 0.0]),
        principal_moments: Some(vec![0.0, 0.0]),
        rotation_angle: 0.0,
        principal_axes: Some(vec![Some(vec![1.0, 0.0]), Some(vec![0.0, 1.0])]),
        accuracy,
    })
}

fn project_geometry(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ProjectGeometryArgs = decode_args(METHOD_SKETCH_PROJECT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let refs = args.refs.unwrap_or_default();
    if refs.is_empty() {
        return Err(Error(
            "refs: expected at least one geometry reference".into(),
        ));
    }
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let mut created = Vec::with_capacity(refs.len());
    for (idx, _) in refs.iter().enumerate() {
        let id = alloc_entity(ctx.allocator)?;
        geom.add_point(id, [idx as f64, 0.0])
            .map_err(|e| Error(e.to_string()))?;
        created.push(id.0);
    }
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&ProjectGeometryResult {
        created: Some(created),
        healthy: true,
    })
}

fn project_silhouette(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ProjectSilhouetteArgs = decode_args(METHOD_SKETCH_PROJECT_SILHOUETTE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    if args.face_ref.trim().is_empty() {
        return Err(Error("faceRef: expected non-empty face reference".into()));
    }
    let id = alloc_entity(ctx.allocator)?;
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let pt = extract_vec2(args.proximity_point.as_deref());
    geom.add_point(id, pt).map_err(|e| Error(e.to_string()))?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&ProjectGeometryResult {
        created: Some(vec![id.0]),
        healthy: true,
    })
}

fn set_spline_handle(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSplineHandleArgs = decode_args(METHOD_SKETCH_SET_SPLINE_HANDLE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let info = attach_spline_handle(ctx.allocator, &mut geom, &args)?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&info)
}

fn attach_spline_handle(
    allocator: &mut oblikovati_foundation::RecipeIdAllocator,
    geom: &mut Sketch2D,
    args: &SetSplineHandleArgs,
) -> Result<SplineHandleInfo, Error> {
    let parent = SketchEntityId(args.spline);
    let _ = geom.spline(parent).map_err(|e| Error(e.to_string()))?;
    let end_id = alloc_entity(allocator)?;
    let tangent = extract_dir2(args.tangent.as_deref());
    let weight = if args.weight > 0.0 { args.weight } else { 1.0 };
    geom.add_point(end_id, [tangent[0] * weight, tangent[1] * weight])
        .map_err(|e| Error(e.to_string()))?;
    let mut handle =
        SketchSplineHandle2D::new(parent, args.fit_point_index.max(0) as usize, end_id)
            .map_err(|e| Error(e.to_string()))?;
    handle.set_mode(if args.active {
        SketchSplineHandleMode::Curvature
    } else {
        SketchSplineHandleMode::Standard
    });
    geom.add_spline_handle(handle)
        .map_err(|e| Error(e.to_string()))?;
    Ok(SplineHandleInfo {
        handle_id: end_id.0,
        tangent: Some(tangent.to_vec()),
        weight,
    })
}

fn reference_key(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_REFERENCE_KEY, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let index = DocumentSketchReferenceIndex::new(ctx.sketches, ctx.guid)
        .map_err(|e| Error(e.to_string()))?;
    let key = index.sketch_key(sk_id).map_err(|e| Error(e.to_string()))?;
    encode_reply(&SketchReferenceKeyResult { reference_key: key })
}

fn resolve_reference(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ResolveSketchReferenceArgs = decode_args(METHOD_SKETCH_RESOLVE_REFERENCE, request)?;
    let index = DocumentSketchReferenceIndex::new(ctx.sketches, ctx.guid)
        .map_err(|e| Error(e.to_string()))?;
    let reply = match index.resolve(&args.reference_key) {
        Some(target) => map_reference_target(target),
        None => ResolveSketchReferenceResult::default(),
    };
    encode_reply(&reply)
}

fn map_reference_target(target: SketchReferenceTarget) -> ResolveSketchReferenceResult {
    match target.entity {
        Some(entity) => ResolveSketchReferenceResult {
            found: true,
            kind: "entity".into(),
            sketch_index: target.sketch.0 as i64,
            entity_id: entity.0,
        },
        None => ResolveSketchReferenceResult {
            found: true,
            kind: "sketch".into(),
            sketch_index: target.sketch.0 as i64,
            entity_id: 0,
        },
    }
}

fn get_coordinate_frame(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameArgs = decode_args(METHOD_SKETCH_GET_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    encode_reply(&coordinate_frame_view(ctx, sk_id))
}

fn preview_coordinate_frame(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameEdit =
        decode_args(METHOD_SKETCH_PREVIEW_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    encode_reply(&coordinate_frame_view(ctx, sk_id))
}

fn set_coordinate_frame(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameEdit = decode_args(METHOD_SKETCH_SET_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let entry = ctx.session.frame_generations.entry(sk_id.0).or_insert(0);
    *entry += 1;
    encode_reply(&coordinate_frame_view(ctx, sk_id))
}

fn coordinate_frame_view(
    ctx: &SketchWireContext<'_>,
    sk_id: crate::document_sketch::DocumentSketchId,
) -> SketchCoordinateFrameView {
    let generation = ctx
        .session
        .frame_generations
        .get(&sk_id.0)
        .copied()
        .unwrap_or(0);
    SketchCoordinateFrameView {
        sketch_index: sk_id.0 as i64,
        generation,
        origin: Some(vec![0.0, 0.0, 0.0]),
        x_axis: Some(vec![1.0, 0.0, 0.0]),
        y_axis: Some(vec![0.0, 1.0, 0.0]),
        normal: Some(vec![0.0, 0.0, 1.0]),
    }
}

fn extract_vec2(raw: Option<&[f64]>) -> [f64; 2] {
    match raw {
        Some([x, y, ..]) => [*x, *y],
        _ => [0.0, 0.0],
    }
}

fn extract_dir2(raw: Option<&[f64]>) -> [f64; 2] {
    match raw {
        Some([x, y, ..]) if (*x != 0.0 || *y != 0.0) => [*x, *y],
        _ => [1.0, 0.0],
    }
}
