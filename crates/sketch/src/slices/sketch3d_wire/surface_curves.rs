// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `sketch3d.addSurfaceCurve` (`offset`, `onFace`, `projectToSurface`,
//! `intersection`, `silhouette`) in the Sketch bounded context.

use super::*;
use super::{
    host_context::{ResolvedPlane, resolve_plane_frame},
    silhouette::add_silhouette_curve,
};
use crate::{
    spatial_sketch::{
        SpatialProjectDirection, SpatialProjectFacePlane, SpatialProjectOutputMode,
        SpatialSketchCurveOnFace, SpatialSketchIntersectionCurve, SpatialSketchLine,
        SpatialSketchPoint, SpatialSketchProjectedCurve, SpatialSketchRecipe,
        intersect_planar_face_with_plane, project_point_onto_plane_along_vector,
    },
    tolerances::PARAMETRIC_TOL,
};

pub(super) fn add(
    sketches: &mut DocumentSketches,
    _params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    match request.kind.as_str() {
        "offset" => add_offset(sketches, ids, request),
        "onFace" => add_on_face(sketches, ids, host, request),
        "projectToSurface" => add_project_to_surface(sketches, ids, host, request),
        "intersection" => add_intersection(sketches, ids, host, request),
        "silhouette" => add_silhouette(sketches, ids, host, request),
        other => Err(Error(format!(
            "sketch3d.addSurfaceCurve: unsupported kind {other:?} (want intersection|silhouette|onFace|projectToSurface|offset)"
        ))),
    }
}

type ProjectionMode = (
    SpatialProjectOutputMode,
    [f64; 3],
    Option<SpatialProjectDirection>,
);

fn add_offset(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let normal = normalize_or_default(request.normal.as_deref(), [0.0, 0.0, 1.0])?;
    let dist = require_finite_offset(request.offset_distance)?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let src_id = SketchEntityId(request.source_entity_id);
    if let Some(cid) = super::silhouette::try_offset_circle(&mut recipe, ids, src_id, dist)? {
        return commit_surface_curve(sketches, &recipe, cid.0, request.kind);
    }
    let (p0, p1, construction) = line_endpoints_pos(&recipe, src_id)?;
    let shift = compute_offset_shift(p0, p1, normal, dist)?;
    let l_id = push_offset_line(&mut recipe, ids, p0, p1, shift, construction)?;
    commit_surface_curve(sketches, &recipe, l_id.0, request.kind)
}

fn require_finite_offset(dist: f64) -> Result<f64, Error> {
    if !dist.is_finite() {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: offsetDistance {dist} must be finite"
        )));
    }
    Ok(dist)
}

fn push_offset_line(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    p0: [f64; 3],
    p1: [f64; 3],
    shift: [f64; 3],
    construction: bool,
) -> Result<SketchEntityId, Error> {
    let a_id = push_new_point(recipe, ids, add3(p0, shift))?;
    let b_id = push_new_point(recipe, ids, add3(p1, shift))?;
    let l_id = alloc_entity_id(ids)?;
    recipe.lines.push(SpatialSketchLine {
        id: l_id,
        endpoints: [a_id, b_id],
        construction,
    });
    Ok(l_id)
}

fn compute_offset_shift(
    p0: [f64; 3],
    p1: [f64; 3],
    normal: [f64; 3],
    dist: f64,
) -> Result<[f64; 3], Error> {
    let dir = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let side = [
        normal[1] * dir[2] - normal[2] * dir[1],
        normal[2] * dir[0] - normal[0] * dir[2],
        normal[0] * dir[1] - normal[1] * dir[0],
    ];
    let len = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
    if len <= PARAMETRIC_TOL {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: offset normal {normal:?} is parallel to line direction {dir:?} (expected non-collinear normal)"
        )));
    }
    Ok([
        side[0] / len * dist,
        side[1] / len * dist,
        side[2] / len * dist,
    ])
}

fn add_on_face(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let face_ref = single_face_ref(&request, "onFace")?;
    let uv = validate_uv_coords(request.uv.as_deref().unwrap_or(&[]))?;
    let frame = resolve_plane_frame(face_ref, host)?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let fit_points = push_uv_points(&mut recipe, ids, frame, uv)?;
    let id = push_curve_on_face(&mut recipe, ids, frame.face_index, fit_points)?;
    commit_surface_curve(sketches, &recipe, id.0, request.kind)
}

fn push_curve_on_face(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    face_index: usize,
    fit_points: Vec<SketchEntityId>,
) -> Result<SketchEntityId, Error> {
    let id = alloc_entity_id(ids)?;
    let ordinal = next_ordinal(recipe.curves_on_face.iter().map(|c| c.ordinal));
    recipe.curves_on_face.push(SpatialSketchCurveOnFace {
        id,
        ordinal,
        face_index,
        fit_points,
        closed: false,
        link_broken: false,
        construction: false,
        path: Vec::new(),
    });
    Ok(id)
}

fn validate_uv_coords(uv: &[f64]) -> Result<&[f64], Error> {
    if uv.len() < 4 || !uv.len().is_multiple_of(2) || !uv.iter().all(|v| v.is_finite()) {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: onFace uv length {} invalid (expected even finite count >= 4)",
            uv.len()
        )));
    }
    Ok(uv)
}

fn push_uv_points(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    frame: ResolvedPlane,
    uv: &[f64],
) -> Result<Vec<SketchEntityId>, Error> {
    let mut fit_points = Vec::with_capacity(uv.len() / 2);
    for &[u, v] in uv.as_chunks::<2>().0 {
        let pid = alloc_entity_id(ids)?;
        recipe.points.push(SpatialSketchPoint {
            id: pid,
            position: eval_plane_uv(frame.origin, frame.u_axis, frame.v_axis, u, v),
        });
        fit_points.push(pid);
    }
    Ok(fit_points)
}

fn add_project_to_surface(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let frame = resolve_plane_frame(single_face_ref(&request, "projectToSurface")?, host)?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let (mode, proj_dir, dir_enum) = parse_projection_mode(&request, frame.normal, host, &recipe)?;
    let src_id = SketchEntityId(request.source_entity_id);
    if let Some(cid) =
        super::silhouette::try_project_circle(&mut recipe, ids, src_id, frame, proj_dir)?
    {
        return commit_surface_curve(sketches, &recipe, cid.0, request.kind);
    }
    let (a, b, _) = line_endpoints_pos(&recipe, src_id)?;
    let projected = project_segment_endpoints(a, b, frame, proj_dir)?;
    let cid = push_projected_curve(&mut recipe, ids, frame, src_id, (mode, dir_enum), projected)?;
    commit_surface_curve(sketches, &recipe, cid.0, request.kind)
}

fn project_segment_endpoints(
    a: [f64; 3],
    b: [f64; 3],
    frame: ResolvedPlane,
    proj_dir: [f64; 3],
) -> Result<Vec<[f64; 3]>, Error> {
    let on_plane = |point| {
        project_point_onto_plane_along_vector(point, frame.origin, frame.normal, proj_dir)
            .ok_or_else(|| {
                Error(format!(
                    "sketch3d.addSurfaceCurve: projection ray {proj_dir:?} is parallel to face normal {:?} (expected non-orthogonal ray)",
                    frame.normal
                ))
            })
    };
    Ok(vec![on_plane(a)?, on_plane(b)?])
}

fn push_projected_curve(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    frame: ResolvedPlane,
    source_line: SketchEntityId,
    (output_mode, direction): (SpatialProjectOutputMode, Option<SpatialProjectDirection>),
    projected_points: Vec<[f64; 3]>,
) -> Result<SketchEntityId, Error> {
    let id = alloc_entity_id(ids)?;
    let ordinal = next_ordinal(recipe.projected_curves.iter().map(|c| c.ordinal));
    let face = Some(project_face_plane(frame));
    recipe.projected_curves.push(SpatialSketchProjectedCurve {
        id,
        ordinal,
        face,
        source_line,
        output_mode,
        direction,
        projected_points,
    });
    Ok(id)
}

fn project_face_plane(frame: ResolvedPlane) -> SpatialProjectFacePlane {
    SpatialProjectFacePlane {
        face_index: frame.face_index,
        origin: frame.origin,
        x_axis: frame.u_axis,
        y_axis: frame.v_axis,
        normal: frame.normal,
    }
}

fn single_face_ref<'a>(
    request: &'a AddSketch3DSurfaceCurveArgs,
    kind: &str,
) -> Result<&'a str, Error> {
    let faces = request.face_refs.as_deref().unwrap_or(&[]);
    if faces.len() != 1 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: {kind} needs 1 face ref, got {}",
            faces.len()
        )));
    }
    Ok(&faces[0])
}

fn parse_projection_mode(
    request: &AddSketch3DSurfaceCurveArgs,
    normal: [f64; 3],
    host: &SpatialHostGeometry,
    recipe: &SpatialSketchRecipe,
) -> Result<ProjectionMode, Error> {
    match request.projection_type.as_str() {
        "" | "closestPoint" => Ok((SpatialProjectOutputMode::ClosestPoint, normal, None)),
        "alongVector" => {
            let v = super::silhouette::resolve_project_along_vector(request, normal, host, recipe)?;
            Ok((
                SpatialProjectOutputMode::AlongVector,
                v,
                Some(nearest_axis_dir(v)),
            ))
        }
        "wrap" => validate_wrap_projection(&request.wrap_plane_ref, normal),
        other => Err(unknown_projection_type(other)),
    }
}

fn unknown_projection_type(other: &str) -> Error {
    Error(format!(
        "sketch3d.addSurfaceCurve: unknown projectionType {other:?} (expected closestPoint|alongVector|wrap)"
    ))
}

fn validate_wrap_projection(wrap_ref: &str, normal: [f64; 3]) -> Result<ProjectionMode, Error> {
    if wrap_ref.trim().is_empty() {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: wrap projection wrapPlaneRef {wrap_ref:?} is empty (expected non-empty plane ref)"
        )));
    }
    Ok((SpatialProjectOutputMode::WrapToSurface, normal, None))
}

pub(super) fn nearest_axis_dir(v: [f64; 3]) -> SpatialProjectDirection {
    let (ax, ay, az) = (v[0].abs(), v[1].abs(), v[2].abs());
    if ax >= ay && ax >= az {
        SpatialProjectDirection::OriginX
    } else if ay >= az {
        SpatialProjectDirection::OriginY
    } else {
        SpatialProjectDirection::OriginZ
    }
}

fn add_intersection(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let pairs = collect_surface_ref_pairs(&request)?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let mut last_id = None;
    for (r0, r1) in pairs {
        last_id = Some(add_one_intersection(&mut recipe, ids, host, r0, r1)?);
    }
    let cid = last_id.ok_or_else(|| {
        Error("sketch3d.addSurfaceCurve: intersection needs >= 2 surface/plane refs".into())
    })?;
    commit_surface_curve(sketches, &recipe, cid.0, request.kind)
}

fn add_one_intersection(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    r0: &str,
    r1: &str,
) -> Result<SketchEntityId, Error> {
    let f1 = resolve_plane_frame(r0, host)?;
    let f2 = resolve_plane_frame(r1, host)?;
    let boundary = plane_boundary_segments(f1.origin, f1.u_axis, f1.v_axis, 10.0);
    let segs =
        intersect_planar_face_with_plane(f1.origin, f1.normal, &boundary, f2.origin, f2.normal);
    let [pa, pb] = *segs.first().ok_or_else(|| {
        Error(format!(
            "sketch3d.addSurfaceCurve: planes {r0:?} and {r1:?} do not intersect (expected non-parallel planes)"
        ))
    })?;
    push_intersection_segment(recipe, ids, pa, pb)
}

fn collect_surface_ref_pairs(
    request: &AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<(&str, &str)>, Error> {
    let faces = request.face_refs.as_deref().unwrap_or(&[]);
    let works = request.work_refs.as_deref().unwrap_or(&[]);
    if !faces.is_empty() && !works.is_empty() {
        return Ok(cross_ref_pairs(faces, works));
    }
    let mut refs = faces.iter().chain(works.iter()).map(String::as_str);
    let (Some(r0), Some(r1)) = (refs.next(), refs.next()) else {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: intersection needs >= 2 surface/plane refs, got {}",
            faces.len() + works.len()
        )));
    };
    Ok(vec![(r0, r1)])
}

fn cross_ref_pairs<'a>(first: &'a [String], second: &'a [String]) -> Vec<(&'a str, &'a str)> {
    let mut pairs = Vec::with_capacity(first.len() * second.len());
    for a in first {
        for b in second {
            pairs.push((a.as_str(), b.as_str()));
        }
    }
    pairs
}

fn push_intersection_segment(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    pa: [f64; 3],
    pb: [f64; 3],
) -> Result<SketchEntityId, Error> {
    let p0 = push_new_point(recipe, ids, pa)?;
    let p1 = push_new_point(recipe, ids, pb)?;
    let cid = alloc_entity_id(ids)?;
    recipe
        .intersection_curves
        .push(SpatialSketchIntersectionCurve {
            id: cid,
            endpoints: [p0, p1],
            path: Vec::new(),
            construction: false,
        });
    Ok(cid)
}

fn add_silhouette(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let (updated, id, kind) = add_silhouette_curve(sketches, ids, host, request)?;
    commit_surface_curve(sketches, &updated, id, kind)
}

pub(super) fn commit_surface_curve(
    sketches: &mut DocumentSketches,
    recipe: &SpatialSketchRecipe,
    entity_id: u64,
    kind: String,
) -> Result<Vec<u8>, Error> {
    let updated = SpatialSketch::from_recipe(recipe).map_err(Error)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&AddSketch3DSurfaceCurveResult {
        entity_id,
        kind,
        healthy: true,
    })
}

fn line_endpoints_pos(
    recipe: &SpatialSketchRecipe,
    id: SketchEntityId,
) -> Result<([f64; 3], [f64; 3], bool), Error> {
    let line = recipe.lines.iter().find(|l| l.id == id).ok_or_else(|| {
        Error(format!(
            "sketch3d.addSurfaceCurve: no line with id {} (expected an existing line entity)",
            id.0
        ))
    })?;
    let a = point_pos_for_line(recipe, line.endpoints[0], id.0, "start")?;
    let b = point_pos_for_line(recipe, line.endpoints[1], id.0, "end")?;
    Ok((a, b, line.construction))
}

fn point_pos_for_line(
    recipe: &SpatialSketchRecipe,
    pt_id: SketchEntityId,
    line_id: u64,
    end: &str,
) -> Result<[f64; 3], Error> {
    recipe
        .points
        .iter()
        .find(|p| p.id == pt_id)
        .map(|p| p.position)
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.addSurfaceCurve: line {line_id} missing {end} point {} (expected point in sketch)",
                pt_id.0
            ))
        })
}

fn eval_plane_uv(o: [f64; 3], u: [f64; 3], v: [f64; 3], su: f64, sv: f64) -> [f64; 3] {
    [
        o[0] + u[0] * su + v[0] * sv,
        o[1] + u[1] * su + v[1] * sv,
        o[2] + u[2] * su + v[2] * sv,
    ]
}

fn plane_boundary_segments(o: [f64; 3], u: [f64; 3], v: [f64; 3], h: f64) -> Vec<[[f64; 3]; 2]> {
    let q = [
        eval_plane_uv(o, u, v, -h, -h),
        eval_plane_uv(o, u, v, h, -h),
        eval_plane_uv(o, u, v, h, h),
        eval_plane_uv(o, u, v, -h, h),
    ];
    vec![[q[0], q[1]], [q[1], q[2]], [q[2], q[3]], [q[3], q[0]]]
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn normalize_or_default(raw: Option<&[f64]>, default: [f64; 3]) -> Result<[f64; 3], Error> {
    let v = match raw.filter(|s| !s.is_empty()) {
        Some(coords) => parse_finite_vec3(coords, "direction")?,
        None => default,
    };
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len <= PARAMETRIC_TOL {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: direction {v:?} has length {len} (expected nonzero [x,y,z])"
        )));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

pub(super) fn next_ordinal(iter: impl Iterator<Item = u64>) -> u64 {
    iter.max().map_or(1, |m| m + 1)
}
