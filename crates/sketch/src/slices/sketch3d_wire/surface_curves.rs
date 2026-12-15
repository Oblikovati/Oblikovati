// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `sketch3d.addSurfaceCurve` (`offset`, `onFace`, `projectToSurface`,
//! `intersection`, `silhouette`) in the Sketch bounded context.

use super::*;
use crate::spatial_sketch::{
    SpatialProjectDirection, SpatialProjectFacePlane, SpatialProjectOutputMode,
    SpatialSketchCurveOnFace, SpatialSketchIntersectionCurve, SpatialSketchLine,
    SpatialSketchPoint, SpatialSketchProjectedCurve, SpatialSketchRecipe,
    SpatialSketchSilhouetteCurve, intersect_planar_face_with_plane,
    project_point_onto_plane_along_vector,
};

// tol:numerical — minimum non-zero vector magnitude floor for surface-curve projections.
const MIN_VEC_LEN: f64 = 1.0e-12;

pub(super) fn add(
    sketches: &mut DocumentSketches,
    _params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    match request.kind.as_str() {
        "offset" => add_offset(sketches, ids, request),
        "onFace" => add_on_face(sketches, ids, request),
        "projectToSurface" => add_project_to_surface(sketches, ids, request),
        "intersection" => add_intersection(sketches, ids, request),
        "silhouette" => add_silhouette(sketches, ids, request),
        other => Err(Error(format!(
            "sketch3d.addSurfaceCurve: unsupported kind {other:?} (want intersection|silhouette|onFace|projectToSurface|offset)"
        ))),
    }
}

fn add_offset(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let normal = normalize_or_default(request.normal.as_deref(), [0.0, 0.0, 1.0])?;
    let dist = request.offset_distance;
    if !dist.is_finite() {
        return Err(Error(
            "sketch3d.addSurfaceCurve: offsetDistance must be finite".into(),
        ));
    }
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let (p0, p1, construction) =
        line_endpoints_pos(&recipe, SketchEntityId(request.source_entity_id))?;
    let shift = compute_offset_shift(p0, p1, normal, dist)?;
    let (a_id, b_id, l_id) = (
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
    );
    recipe.points.extend([
        SpatialSketchPoint {
            id: a_id,
            position: add3(p0, shift),
        },
        SpatialSketchPoint {
            id: b_id,
            position: add3(p1, shift),
        },
    ]);
    recipe.lines.push(SpatialSketchLine {
        id: l_id,
        endpoints: [a_id, b_id],
        construction,
    });
    commit_surface_curve(sketches, &recipe, l_id.0, request.kind)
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
    if len <= MIN_VEC_LEN {
        return Err(Error(
            "sketch3d.addSurfaceCurve: offset normal is parallel to source line".into(),
        ));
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
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let faces = request.face_refs.as_deref().unwrap_or(&[]);
    if faces.len() != 1 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: onFace needs 1 face ref, got {}",
            faces.len()
        )));
    }
    let uv = request.uv.as_deref().unwrap_or(&[]);
    if uv.len() < 4 || !uv.len().is_multiple_of(2) || !uv.iter().all(|v| v.is_finite()) {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: onFace uv needs even count >= 4, got {}",
            uv.len()
        )));
    }
    let (origin, u_ax, v_ax, _) = resolve_plane_frame(&faces[0]);
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let mut fit_points = Vec::with_capacity(uv.len() / 2);
    for &[u, v] in uv.as_chunks::<2>().0 {
        let pid = alloc_entity_id(ids)?;
        recipe.points.push(SpatialSketchPoint {
            id: pid,
            position: eval_plane_uv(origin, u_ax, v_ax, u, v),
        });
        fit_points.push(pid);
    }
    let cid = alloc_entity_id(ids)?;
    let ordinal = next_ordinal(recipe.curves_on_face.iter().map(|c| c.ordinal));
    recipe.curves_on_face.push(SpatialSketchCurveOnFace {
        id: cid,
        ordinal,
        face_index: 0,
        fit_points,
        closed: false,
        link_broken: false,
        construction: false,
    });
    commit_surface_curve(sketches, &recipe, cid.0, request.kind)
}

fn add_project_to_surface(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let faces = request.face_refs.as_deref().unwrap_or(&[]);
    if faces.len() != 1 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: projectToSurface needs 1 face ref, got {}",
            faces.len()
        )));
    }
    let (origin, x_axis, y_axis, normal) = resolve_plane_frame(&faces[0]);
    let (mode, proj_dir, dir_enum) = parse_projection_mode(&request, normal)?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let (a, b, _) = line_endpoints_pos(&recipe, SketchEntityId(request.source_entity_id))?;
    let pa = project_point_onto_plane_along_vector(a, origin, normal, proj_dir)
        .ok_or_else(|| Error("sketch3d.addSurfaceCurve: projection ray parallel to face".into()))?;
    let pb = project_point_onto_plane_along_vector(b, origin, normal, proj_dir)
        .ok_or_else(|| Error("sketch3d.addSurfaceCurve: projection ray parallel to face".into()))?;
    let cid = alloc_entity_id(ids)?;
    let ordinal = next_ordinal(recipe.projected_curves.iter().map(|c| c.ordinal));
    recipe.projected_curves.push(SpatialSketchProjectedCurve {
        id: cid,
        ordinal,
        face: SpatialProjectFacePlane {
            face_index: 0,
            origin,
            x_axis,
            y_axis,
            normal,
        },
        source_line: SketchEntityId(request.source_entity_id),
        output_mode: mode,
        direction: dir_enum,
        projected_points: vec![pa, pb],
    });
    commit_surface_curve(sketches, &recipe, cid.0, request.kind)
}

fn parse_projection_mode(
    request: &AddSketch3DSurfaceCurveArgs,
    normal: [f64; 3],
) -> Result<
    (
        SpatialProjectOutputMode,
        [f64; 3],
        Option<SpatialProjectDirection>,
    ),
    Error,
> {
    match request.projection_type.as_str() {
        "" | "closestPoint" => Ok((SpatialProjectOutputMode::ClosestPoint, normal, None)),
        "alongVector" => {
            let v = normalize_or_default(request.project_direction.as_deref(), normal)?;
            Ok((
                SpatialProjectOutputMode::AlongVector,
                v,
                Some(nearest_axis_dir(v)),
            ))
        }
        "wrap" => {
            if request.wrap_plane_ref.trim().is_empty() {
                return Err(Error(
                    "sketch3d.addSurfaceCurve: wrap projection needs wrapPlaneRef".into(),
                ));
            }
            Ok((SpatialProjectOutputMode::WrapToSurface, normal, None))
        }
        other => Err(Error(format!(
            "sketch3d.addSurfaceCurve: unknown projectionType {other:?}"
        ))),
    }
}

fn nearest_axis_dir(v: [f64; 3]) -> SpatialProjectDirection {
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
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let mut refs: Vec<&str> = Vec::new();
    refs.extend(
        request
            .face_refs
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(String::as_str),
    );
    refs.extend(
        request
            .work_refs
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(String::as_str),
    );
    if refs.len() < 2 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: intersection needs >= 2 surface/plane refs, got {}",
            refs.len()
        )));
    }
    let (o1, u1, v1, n1) = resolve_plane_frame(refs[0]);
    let (o2, _, _, n2) = resolve_plane_frame(refs[1]);
    let boundary = plane_boundary_segments(o1, u1, v1, 10.0);
    let segs = intersect_planar_face_with_plane(o1, n1, &boundary, o2, n2);
    let [pa, pb] = *segs
        .first()
        .ok_or_else(|| Error("sketch3d.addSurfaceCurve: planes do not intersect".into()))?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let (p0, p1, cid) = (
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
    );
    recipe.points.extend([
        SpatialSketchPoint {
            id: p0,
            position: pa,
        },
        SpatialSketchPoint {
            id: p1,
            position: pb,
        },
    ]);
    recipe
        .intersection_curves
        .push(SpatialSketchIntersectionCurve {
            id: cid,
            endpoints: [p0, p1],
            construction: false,
        });
    commit_surface_curve(sketches, &recipe, cid.0, request.kind)
}

fn add_silhouette(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let view_dir = normalize_or_default(request.view_dir.as_deref(), [0.0, 0.0, 1.0])?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let cid = alloc_entity_id(ids)?;
    let ordinal = next_ordinal(recipe.silhouette_curves.iter().map(|c| c.ordinal));
    let dir_label = format!(
        "[{:.3}, {:.3}, {:.3}]",
        view_dir[0], view_dir[1], view_dir[2]
    );
    recipe.silhouette_curves.push(SpatialSketchSilhouetteCurve {
        id: cid,
        ordinal,
        body_name: "Solid1".into(),
        direction_label: dir_label,
        direction: view_dir,
        exclude_straight_faces: false,
        exclude_internal_faces: false,
        excluded_faces: Vec::new(),
        segments: vec![[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]],
        construction: false,
    });
    commit_surface_curve(sketches, &recipe, cid.0, request.kind)
}

fn commit_surface_curve(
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
            "sketch3d.addSurfaceCurve: no line with id {}",
            id.0
        ))
    })?;
    let a = recipe
        .points
        .iter()
        .find(|p| p.id == line.endpoints[0])
        .map(|p| p.position)
        .ok_or_else(|| Error("sketch3d.addSurfaceCurve: missing line start point".into()))?;
    let b = recipe
        .points
        .iter()
        .find(|p| p.id == line.endpoints[1])
        .map(|p| p.position)
        .ok_or_else(|| Error("sketch3d.addSurfaceCurve: missing line end point".into()))?;
    Ok((a, b, line.construction))
}

fn resolve_plane_frame(reference: &str) -> ([f64; 3], [f64; 3], [f64; 3], [f64; 3]) {
    match reference.trim().to_ascii_lowercase().as_str() {
        "yz" | "origin/plane/yz" | "face:1" => (
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
        ),
        "xz" | "origin/plane/xz" | "face:2" => (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
        ),
        _ => (
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ),
    }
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
    if len <= MIN_VEC_LEN {
        return Err(Error(
            "sketch3d.addSurfaceCurve: direction must be nonzero".into(),
        ));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

fn next_ordinal(iter: impl Iterator<Item = u64>) -> u64 {
    iter.max().map_or(1, |m| m + 1)
}
