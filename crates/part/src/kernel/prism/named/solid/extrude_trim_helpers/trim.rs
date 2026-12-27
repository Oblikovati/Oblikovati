// SPDX-License-Identifier: GPL-2.0-only
//! Bound z-range collection, bound tool construction, and directional trimming helpers.
use super::*;
use crate::feature::sketch_prism::{PrismBoolean, SurfaceExtrudeBound, SurfaceExtrudeBounds};
use martensite_tkbo::brep_algo_api::{BRepAlgoAPICommon, BRepAlgoAPISplitter};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::ncollection::List;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakeShape};

type DocCtx<'a> = (&'a DocumentEditHistory, DocumentGuid);
type AxisFrame = ([f64; 3], [f64; 3]);

pub(in super::super) fn collect_bound_z_range(
    h: &DocumentEditHistory,
    d: DocumentGuid,
    o: [f64; 3],
    n: [f64; 3],
    bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
    target: Option<(&NamedSolid, PrismBoolean)>,
) -> Result<(f64, f64), String> {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for b in [&bounds.from, &bounds.to].into_iter().flatten() {
        let [a, c] = bound_z_interval(h, d, o, n, b)?;
        (lo, hi) = (lo.min(a), hi.max(c));
    }
    if let Some((body, _)) = target {
        let [a, c] = body_z_interval((h, d), (o, n), body, "extrude target body")?;
        (lo, hi) = (lo.min(a), hi.max(c));
    }
    finite_z_range(lo, hi)
}

fn finite_z_range(lo: f64, hi: f64) -> Result<(f64, f64), String> {
    (lo.is_finite() && hi.is_finite())
        .then_some((lo, hi))
        .ok_or_else(|| "extrude to surface: expected finite target surface bounds".into())
}

fn body_z_interval(
    (history, document): DocCtx<'_>,
    (origin, normal): AxisFrame,
    body: &NamedSolid,
    label: &str,
) -> Result<[f64; 2], String> {
    let shape = body.native_shape(history, document)?;
    Ok(project_box_on_axis(
        analytic_bounds(shape, label)?,
        origin,
        normal,
    ))
}

pub(in super::super) fn bound_z_interval(
    h: &DocumentEditHistory,
    d: DocumentGuid,
    o: [f64; 3],
    n: [f64; 3],
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
) -> Result<[f64; 2], String> {
    bound_z_interval_ctx((h, d), (o, n), bound)
}

fn bound_z_interval_ctx(
    ctx: DocCtx<'_>,
    f: AxisFrame,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
) -> Result<[f64; 2], String> {
    use SurfaceExtrudeBound as B;
    match bound {
        B::Face(b, k) => face_z_interval(ctx, f, b, k),
        B::OffsetFace { .. } => offset_bound_z_interval(ctx, f, bound),
        B::Plane(p, _) => Ok([(0..3).map(|i| (p[i] - f.0[i]) * f.1[i]).sum(); 2]),
        B::UpToNext(b) | B::UpToBody(b) | B::ThroughAll(b) => {
            body_z_interval(ctx, f, b, "extrude bound body")
        }
    }
}

fn offset_bound_z_interval(
    ctx: DocCtx<'_>,
    f: AxisFrame,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
) -> Result<[f64; 2], String> {
    let (body, key, params) = unpack_offset_face(bound);
    offset_face_z_interval(ctx, f, (body, key), params)
}

fn unpack_offset_face<'a>(
    bound: &'a SurfaceExtrudeBound<'a, NamedSolid>,
) -> (&'a NamedSolid, &'a [u8], ([f64; 3], f64, bool)) {
    match bound {
        SurfaceExtrudeBound::OffsetFace {
            body,
            key,
            translation,
            offset,
            reverse_offset,
        } => (body, key, (*translation, *offset, *reverse_offset)),
        _ => unreachable!(),
    }
}

fn face_z_interval(
    (history, document): DocCtx<'_>,
    (origin, normal): AxisFrame,
    body: &NamedSolid,
    key: &[u8],
) -> Result<[f64; 2], String> {
    let shape = body.named_face_shape(history, document, key)?;
    Ok(project_box_on_axis(
        analytic_bounds(&shape, "extrude target face")?,
        origin,
        normal,
    ))
}

fn offset_face_z_interval(
    (history, document): DocCtx<'_>,
    (origin, normal): AxisFrame,
    (body, key): (&NamedSolid, &[u8]),
    (translation, offset, reverse_offset): ([f64; 3], f64, bool),
) -> Result<[f64; 2], String> {
    let shape = body.named_face_shape(history, document, key)?;
    let delta = effective_offset_translation(&shape, translation, offset, reverse_offset);
    let [lo, hi] = project_box_on_axis(
        analytic_bounds(&shape, "extrude offset target face")?,
        origin,
        normal,
    );
    let dz: f64 = (0..3).map(|i| delta[i] * normal[i]).sum();
    Ok([lo + dz, hi + dz])
}

pub(in super::super) fn build_bound_tool(
    h: &DocumentEditHistory,
    d: DocumentGuid,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
    half: f64,
) -> Result<Shape, String> {
    build_bound_tool_ctx((h, d), bound, half)
}

fn build_bound_tool_ctx(
    (h, d): DocCtx<'_>,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
    half: f64,
) -> Result<Shape, String> {
    use SurfaceExtrudeBound as B;
    match bound {
        B::Face(b, k) => Ok(extend_analytic_bound_face(
            &b.named_face_shape(h, d, k)?,
            half,
        )),
        B::OffsetFace { .. } => build_offset_bound_tool((h, d), bound, half),
        B::Plane(o, n) => build_plane_bound_face(*o, *n, half),
        B::UpToNext(b) | B::UpToBody(b) | B::ThroughAll(b) => b.native_shape(h, d).cloned(),
    }
}

fn build_offset_bound_tool(
    ctx: DocCtx<'_>,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
    half: f64,
) -> Result<Shape, String> {
    let (body, key, params) = unpack_offset_face(bound);
    build_offset_face_tool(ctx, (body, key), params, half)
}

fn build_offset_face_tool(
    (history, document): DocCtx<'_>,
    (body, key): (&NamedSolid, &[u8]),
    (translation, offset, reverse_offset): ([f64; 3], f64, bool),
    half_size: f64,
) -> Result<Shape, String> {
    let face = body.named_face_shape(history, document, key)?;
    let delta = effective_offset_translation(&face, translation, offset, reverse_offset);
    translate_shape(&extend_analytic_bound_face(&face, half_size), delta)
}

fn build_plane_bound_face(
    origin: [f64; 3],
    normal: [f64; 3],
    half_size: f64,
) -> Result<Shape, String> {
    let dir = Direction3::new(normal[0], normal[1], normal[2])
        .map_err(|cause| format!("extrude bound plane normal: {cause}"))?;
    let plane = Plane3::new(Point3::new(origin[0], origin[1], origin[2]), dir)
        .map_err(|cause| format!("extrude bound plane: {cause}"))?;
    let mut maker = BRepBuilderAPIMakeFace::from_plane_bounds(
        plane,
        (-half_size, half_size, -half_size, half_size),
    )
    .map_err(|cause| format!("extrude bound plane face: {cause}"))?;
    maker
        .shape()
        .cloned()
        .map_err(|cause| format!("extrude bound plane face shape: {cause}"))
}

pub(in super::super) fn trim_directional_half(
    (h, d): DocCtx<'_>,
    over: &Shape,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
    (o, n): AxisFrame,
    (lo, hi): (f64, f64),
    (half, is_cut): (f64, bool),
) -> Result<Shape, String> {
    use SurfaceExtrudeBound as B;
    match bound {
        B::ThroughAll(_) => Ok(over.clone()),
        B::UpToNext(b) => trim_up_to_next(over, b.native_shape(h, d)?, (o, n), (lo, hi), is_cut),
        B::UpToBody(b) => trim_up_to_body(over, b.native_shape(h, d)?, (o, n), (lo, hi), is_cut),
        B::Face(..) | B::OffsetFace { .. } | B::Plane(..) => {
            split_keep_near_sketch(over, &[build_bound_tool(h, d, bound, half)?], o, n, lo, hi)
        }
    }
}

fn trim_up_to_next(
    over: &Shape,
    body: &Shape,
    (o, n): AxisFrame,
    (lo, hi): (f64, f64),
    is_cut: bool,
) -> Result<Shape, String> {
    if is_cut {
        trim_up_to_next_cut(over, body, o, n, lo)
    } else {
        split_keep_near_sketch(over, &collect_faces(body)?, o, n, lo, hi)
    }
}

fn trim_up_to_body(
    over: &Shape,
    body: &Shape,
    (o, n): AxisFrame,
    (lo, hi): (f64, f64),
    is_cut: bool,
) -> Result<Shape, String> {
    if is_cut {
        trim_up_to_body_cut(over, body)
    } else {
        split_keep_near_sketch(over, &collect_faces(body)?, o, n, lo, hi)
    }
}

fn trim_up_to_body_cut(over_prism: &Shape, body_shape: &Shape) -> Result<Shape, String> {
    let common = BRepAlgoAPICommon::from_shapes(over_prism, body_shape)
        .map_err(|cause| format!("extrude up-to-body cut intersection: {cause}"))?;
    let shape = common.shape().to_shape();
    if collect_solids(&shape)?.is_empty() {
        return Err("extrude up-to-body: profile does not intersect target body".into());
    }
    Ok(shape)
}

fn trim_up_to_next_cut(
    over_prism: &Shape,
    body_shape: &Shape,
    origin: [f64; 3],
    normal: [f64; 3],
    ext_lo: f64,
) -> Result<Shape, String> {
    let common = BRepAlgoAPICommon::from_shapes(over_prism, body_shape)
        .map_err(|cause| format!("extrude up-to-next cut intersection: {cause}"))?;
    let solids = collect_solids(&common.shape().to_shape())?;
    if solids.is_empty() {
        return Err("extrude up-to-next cut: profile does not intersect target body".into());
    }
    select_nearest_cut_solid(solids, (origin, normal), ext_lo.abs() < 1e-2)
}

fn select_nearest_cut_solid(
    solids: Vec<Shape>,
    (origin, normal): AxisFrame,
    positive_dir: bool,
) -> Result<Shape, String> {
    let mut ranked: Vec<(f64, Shape)> = solids
        .into_iter()
        .filter_map(|s| score_cut_solid(s, origin, normal, positive_dir))
        .collect();
    ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
    ranked
        .into_iter()
        .next()
        .map(|(_, s)| s)
        .ok_or_else(|| "extrude up-to-next cut: no bounded wall intersection found".into())
}

fn score_cut_solid(
    solid: Shape,
    origin: [f64; 3],
    normal: [f64; 3],
    positive_dir: bool,
) -> Option<(f64, Shape)> {
    let [s_lo, s_hi] = project_box_on_axis(
        analytic_bounds(&solid, "up-to-next cut piece").ok()?,
        origin,
        normal,
    );
    let dist = if positive_dir {
        s_lo.max(0.0)
    } else {
        (-s_hi).max(0.0)
    };
    Some((dist, solid))
}

pub(in super::super) fn split_and_select_solid(
    over_prism: &Shape,
    tool_shapes: &[Shape],
    origin: [f64; 3],
    normal: [f64; 3],
    score: impl Fn(f64, f64) -> Option<(f64, f64)>,
) -> Result<Shape, String> {
    let solids = split_prism_solids(over_prism, tool_shapes)?;
    let mut cands: Vec<_> = solids
        .into_iter()
        .filter_map(|s| score_split_solid(s, origin, normal, &score))
        .collect();
    cands.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    cands.into_iter().next().map(|(_, _, s)| s).ok_or_else(|| {
        "extrude to surface: no bounded solid piece remained between sketch and target face(s)"
            .into()
    })
}

fn score_split_solid(
    solid: Shape,
    origin: [f64; 3],
    normal: [f64; 3],
    score: &impl Fn(f64, f64) -> Option<(f64, f64)>,
) -> Option<(f64, f64, Shape)> {
    let [s_lo, s_hi] = project_box_on_axis(
        analytic_bounds(&solid, "extrude split piece").ok()?,
        origin,
        normal,
    );
    let (p, s) = score(s_lo, s_hi)?;
    Some((p, s, solid))
}

fn split_prism_solids(over_prism: &Shape, tool_shapes: &[Shape]) -> Result<Vec<Shape>, String> {
    let mut splitter = BRepAlgoAPISplitter::new();
    let (mut arguments, mut tools) = (List::default(), List::default());
    arguments.append(over_prism.clone());
    for t in tool_shapes {
        tools.append(t.clone());
    }
    splitter.set_arguments(&arguments);
    splitter.set_tools(&tools);
    splitter
        .build()
        .map_err(|c| format!("extrude to surface split: {c}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err("extrude to surface: BRepAlgoAPISplitter did not complete cleanly".into());
    }
    let solids = collect_solids(splitter.shape())?;
    (solids.len() >= 2).then_some(solids).ok_or_else(|| {
        "extrude to surface: target face(s) did not intersect and trim the extruded profile".into()
    })
}
