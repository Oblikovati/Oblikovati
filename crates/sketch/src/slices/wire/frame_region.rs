// SPDX-License-Identifier: GPL-2.0-only
//! Sketch profile discovery, analytic 2D region integration, and coordinate frame wire handlers.

use super::{
    SketchWireContext, StoredCoordinateFrame, base_plane_for_sketch, decode_args, encode_reply,
    get_sketch, region_loops, resolve_sketch_id,
};
use crate::{
    document_sketch::{DocumentSketchId, PlacedSketch, SketchFrameOrigin as DomainFrameOrigin},
    sketch::{Sketch2D, SketchEllipse2D, SketchEntityId},
};
use oblikovati_api::{Error, wire::*};
use std::collections::BTreeSet;

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_PROFILES => list_profiles(ctx, request),
        METHOD_SKETCH_REGION_PROPERTIES => region_properties(ctx, request),
        METHOD_SKETCH_GET_COORDINATE_FRAME => get_coordinate_frame(ctx, request),
        METHOD_SKETCH_PREVIEW_COORDINATE_FRAME => preview_coordinate_frame(ctx, request),
        METHOD_SKETCH_SET_COORDINATE_FRAME => set_coordinate_frame(ctx, request),
        _ => return None,
    })
}

fn list_profiles(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_PROFILES, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    let profiles = collect_profile_regions(placed.geometry())
        .iter()
        .enumerate()
        .map(|(idx, r)| ProfileInfo {
            index: idx as i64,
            area: r.area,
            closed: true,
            holes: 0,
        })
        .collect();
    encode_reply(&ListProfilesResult {
        profiles: Some(profiles),
    })
}

fn region_properties(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegionPropertiesArgs = decode_args(METHOD_SKETCH_REGION_PROPERTIES, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    let regions = collect_profile_regions(placed.geometry());
    let region = select_profile_region(&regions, args.profile_index)?;
    let accuracy = non_empty_accuracy(&args.accuracy);
    encode_reply(&build_region_reply(region, accuracy))
}

fn select_profile_region(
    regions: &[RegionIntegral],
    raw_index: i64,
) -> Result<&RegionIntegral, Error> {
    let idx = usize::try_from(raw_index).map_err(|_| {
        Error(format!(
            "profileIndex {raw_index}: expected non-negative profile index"
        ))
    })?;
    regions.get(idx).ok_or_else(|| {
        Error(format!(
            "profileIndex {idx}: expected index in 0..{} closed profiles",
            regions.len()
        ))
    })
}

fn non_empty_accuracy(raw: &str) -> String {
    if raw.trim().is_empty() {
        "medium".into()
    } else {
        raw.to_owned()
    }
}

pub(super) struct RegionIntegral {
    pub(super) area: f64,
    pub(super) perimeter: f64,
    pub(super) centroid: [f64; 2],
    pub(super) ixx: f64,
    pub(super) iyy: f64,
    pub(super) ixy: f64,
}

fn collect_profile_regions(geom: &Sketch2D) -> Vec<RegionIntegral> {
    let allowed: BTreeSet<SketchEntityId> = geom.profile_curve_ids().into_iter().collect();
    let mut out = Vec::new();
    collect_circle_regions(geom, &allowed, &mut out);
    collect_ellipse_regions(geom, &allowed, &mut out);
    out.extend(region_loops::extract_oriented_loop_regions(geom, &allowed));
    out
}

fn collect_circle_regions(
    geom: &Sketch2D,
    allowed: &BTreeSet<SketchEntityId>,
    out: &mut Vec<RegionIntegral>,
) {
    for circle in geom.circles().iter().filter(|c| allowed.contains(&c.id)) {
        if let Ok(center) = geom.point(circle.center) {
            out.push(circle_region(center.position, circle.radius));
        }
    }
}

fn collect_ellipse_regions(
    geom: &Sketch2D,
    allowed: &BTreeSet<SketchEntityId>,
    out: &mut Vec<RegionIntegral>,
) {
    for ellipse in geom.ellipses().iter().filter(|e| allowed.contains(&e.id())) {
        if let Ok(center) = geom.point(ellipse.center()) {
            out.push(ellipse_region(center.position, ellipse));
        }
    }
}

fn circle_region(center: [f64; 2], r: f64) -> RegionIntegral {
    let area = std::f64::consts::PI * r * r;
    let i_cent = 0.25 * std::f64::consts::PI * r.powi(4);
    RegionIntegral {
        area,
        perimeter: 2.0 * std::f64::consts::PI * r,
        centroid: center,
        ixx: i_cent,
        iyy: i_cent,
        ixy: 0.0,
    }
}

fn ellipse_region(center: [f64; 2], ellipse: &SketchEllipse2D) -> RegionIntegral {
    let [a, b] = ellipse.radii();
    let [c, s] = ellipse.major_axis();
    let area = std::f64::consts::PI * a * b;
    let i_uu = 0.25 * std::f64::consts::PI * a * b.powi(3);
    let i_vv = 0.25 * std::f64::consts::PI * a.powi(3) * b;
    RegionIntegral {
        area,
        perimeter: ellipse_perimeter(a, b),
        centroid: center,
        ixx: s * s * i_vv + c * c * i_uu,
        iyy: c * c * i_vv + s * s * i_uu,
        ixy: c * s * (i_vv - i_uu),
    }
}

fn ellipse_perimeter(a: f64, b: f64) -> f64 {
    let sum = a + b;
    if sum <= 0.0 {
        return 0.0;
    }
    let h = ((a - b) / sum).powi(2);
    let ramanujan = 1.0 + (3.0 * h) / (10.0 + (4.0 - 3.0 * h).max(0.0).sqrt());
    std::f64::consts::PI * sum * ramanujan
}

fn build_region_reply(r: &RegionIntegral, accuracy: String) -> RegionPropertiesResult {
    let avg = 0.5 * (r.ixx + r.iyy);
    let diff = 0.5 * (r.ixx - r.iyy);
    let rad = diff.hypot(r.ixy);
    let angle = 0.5 * (-2.0 * r.ixy).atan2(r.ixx - r.iyy);
    let (c, s) = (angle.cos(), angle.sin());
    RegionPropertiesResult {
        area: r.area,
        perimeter: r.perimeter,
        centroid: Some(r.centroid.to_vec()),
        moments_of_inertia: Some(vec![r.ixx, r.iyy, r.ixy]),
        principal_moments: Some(vec![avg + rad, (avg - rad).max(0.0)]),
        rotation_angle: angle,
        principal_axes: Some(vec![Some(vec![c, s]), Some(vec![-s, c])]),
        accuracy,
    }
}

fn get_coordinate_frame(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameArgs = decode_args(METHOD_SKETCH_GET_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let placed = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let frame = resolve_stored_frame(ctx, placed);
    encode_reply(&frame_view(ctx, sk_id, &frame))
}

fn preview_coordinate_frame(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameEdit =
        decode_args(METHOD_SKETCH_PREVIEW_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let placed = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let candidate = apply_frame_edit(&resolve_stored_frame(ctx, placed), &args)?;
    encode_reply(&frame_view(ctx, sk_id, &candidate))
}

fn set_coordinate_frame(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameEdit = decode_args(METHOD_SKETCH_SET_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let current_gen =
        check_frame_generation(ctx, sk_id, args.expected_generation.as_deref().copied())?;
    let placed = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let updated = apply_frame_edit(&resolve_stored_frame(ctx, placed), &args)?;
    persist_updated_frame(ctx, sk_id, current_gen + 1, &updated)?;
    encode_reply(&frame_view(ctx, sk_id, &updated))
}

fn check_frame_generation(
    ctx: &SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    expected: Option<u64>,
) -> Result<u64, Error> {
    let current = ctx
        .session
        .frame_generations
        .get(&sk_id.0)
        .copied()
        .unwrap_or(0);
    if let Some(exp) = expected
        && exp != current
    {
        return Err(Error(format!(
            "expectedGeneration {exp}: expected current generation {current}"
        )));
    }
    Ok(current)
}

fn persist_updated_frame(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    next_gen: u64,
    frame: &StoredCoordinateFrame,
) -> Result<(), Error> {
    ctx.sketches
        .set_frame_edit_origin(sk_id, DomainFrameOrigin::Position(frame.origin))
        .map_err(|e| Error(e.to_string()))?;
    ctx.session.coordinate_frames.insert(sk_id.0, frame.clone());
    ctx.session.frame_generations.insert(sk_id.0, next_gen);
    Ok(())
}

fn resolve_stored_frame(
    ctx: &SketchWireContext<'_>,
    placed: &PlacedSketch,
) -> StoredCoordinateFrame {
    if let Some(stored) = ctx.session.coordinate_frames.get(&placed.id().0) {
        return stored.clone();
    }
    let plane = base_plane_for_sketch(placed);
    let recipe = plane.recipe();
    StoredCoordinateFrame {
        origin: recipe.origin,
        x_axis: recipe.x_axis,
        y_axis: recipe.y_axis,
        normal: plane.normal(),
    }
}

fn apply_frame_edit(
    base: &StoredCoordinateFrame,
    edit: &SketchCoordinateFrameEdit,
) -> Result<StoredCoordinateFrame, Error> {
    let mut frame = base.clone();
    if let Some(origin) = edit.origin.as_deref()
        && let Some(pos) = origin.position.as_deref()
    {
        frame.origin = extract_vec3(pos, "origin.position")?;
    }
    if let Some(align) = edit.alignment.as_deref() {
        apply_axis_alignment(&mut frame, align)?;
    }
    Ok(frame)
}

fn apply_axis_alignment(
    frame: &mut StoredCoordinateFrame,
    align: &SketchAxisAlignment,
) -> Result<(), Error> {
    let raw = parse_named_axis(align.axis.trim())?;
    let sign = if align.reverse { -1.0 } else { 1.0 };
    let target = [raw[0] * sign, raw[1] * sign, raw[2] * sign];
    let projected = project_onto_plane(target, frame.normal)?;
    if align.axis_is_x {
        frame.x_axis = projected;
        frame.y_axis = cross3(frame.normal, frame.x_axis);
    } else {
        frame.y_axis = projected;
        frame.x_axis = cross3(frame.y_axis, frame.normal);
    }
    Ok(())
}

fn parse_named_axis(name: &str) -> Result<[f64; 3], Error> {
    match name.to_ascii_uppercase().as_str() {
        "X" | "+X" | "ORIGINX" | "X_AXIS" => Ok([1.0, 0.0, 0.0]),
        "-X" => Ok([-1.0, 0.0, 0.0]),
        "Y" | "+Y" | "ORIGINY" | "Y_AXIS" => Ok([0.0, 1.0, 0.0]),
        "-Y" => Ok([0.0, -1.0, 0.0]),
        "Z" | "+Z" | "ORIGINZ" | "Z_AXIS" => Ok([0.0, 0.0, 1.0]),
        "-Z" => Ok([0.0, 0.0, -1.0]),
        other => Err(Error(format!(
            "alignment.axis {other:?}: expected X, Y, Z, -X, -Y, or -Z"
        ))),
    }
}

fn project_onto_plane(vec: [f64; 3], normal: [f64; 3]) -> Result<[f64; 3], Error> {
    let dot = vec[0] * normal[0] + vec[1] * normal[1] + vec[2] * normal[2];
    let p = [
        vec[0] - dot * normal[0],
        vec[1] - dot * normal[1],
        vec[2] - dot * normal[2],
    ];
    let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    if len <= crate::tolerances::DIRECTION_TOL {
        return Err(Error(format!(
            "alignment axis {vec:?}: parallel to sketch normal {normal:?}"
        )));
    }
    Ok([p[0] / len, p[1] / len, p[2] / len])
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn extract_vec3(raw: &[f64], field: &str) -> Result<[f64; 3], Error> {
    match raw {
        [x, y, z] if x.is_finite() && y.is_finite() && z.is_finite() => Ok([*x, *y, *z]),
        other => Err(Error(format!(
            "{field} {other:?}: expected finite [x, y, z]"
        ))),
    }
}

fn frame_view(
    ctx: &SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    frame: &StoredCoordinateFrame,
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
        origin: Some(frame.origin.to_vec()),
        x_axis: Some(frame.x_axis.to_vec()),
        y_axis: Some(frame.y_axis.to_vec()),
        normal: Some(frame.normal.to_vec()),
    }
}
