// SPDX-License-Identifier: GPL-2.0-only
//! Face and subentity lineage mapping for apex-clamped inward-tapered extrusions.
use super::*;
use martensite_tkbrep::{
    brep::BRepTool,
    topexp,
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::top_abs::ShapeEnum;

type PointedShape = (Shape, [f64; 3]);

struct ApexEdgePools {
    start: Vec<PointedShape>,
    end: Vec<PointedShape>,
    lateral: Vec<PointedShape>,
}

pub(super) fn match_pyramid_faces(
    shape: &Shape,
    origin: [f64; 3],
    dir: [f64; 3],
    sides: &[(u64, &Shape)],
) -> Result<Vec<(PrismFaceRole, Shape)>, EvaluationFailure> {
    let faces = collect_shapes(shape, ShapeEnum::Face)?;
    let side_centroids = collect_side_centroids(sides)?;
    let mut result = Vec::with_capacity(faces.len());
    let mut used = vec![false; side_centroids.len()];
    for face in faces {
        let role = classify_pyramid_face(&face, origin, dir, &side_centroids, &mut used)?;
        result.push((role, face));
    }
    Ok(result)
}

fn collect_side_centroids(
    sides: &[(u64, &Shape)],
) -> Result<Vec<(u64, [f64; 3])>, EvaluationFailure> {
    sides
        .iter()
        .map(|(curve_id, side_shape)| {
            let entity = Entity::Face(PrismFaceRole::ProfileEdge(*curve_id));
            let (_, c, _) = report::face_measurement(side_shape, entity, "pyramid source side")?;
            Ok((*curve_id, c))
        })
        .collect()
}

fn classify_pyramid_face(
    face: &Shape,
    origin: [f64; 3],
    dir: [f64; 3],
    side_centroids: &[(u64, [f64; 3])],
    used: &mut [bool],
) -> Result<PrismFaceRole, EvaluationFailure> {
    let (_, c, _) = report::face_measurement(face, Entity::Body, "pyramid face centroid")?;
    if dot(sub(c, origin), dir).abs() < 1e-4 {
        return Ok(PrismFaceRole::Start);
    }
    let best = nearest_unused_side(c, origin, dir, side_centroids, used).ok_or_else(|| {
        let msg = "pyramid taper: unmatched lateral face".into();
        Phase::History.refused(Kind::IncompleteHistory, Entity::Body, msg)
    })?;
    used[best] = true;
    Ok(PrismFaceRole::ProfileEdge(side_centroids[best].0))
}

fn nearest_unused_side(
    centroid: [f64; 3],
    origin: [f64; 3],
    dir: [f64; 3],
    side_centroids: &[(u64, [f64; 3])],
    used: &[bool],
) -> Option<usize> {
    let c_proj = project_onto_plane(centroid, origin, dir);
    side_centroids
        .iter()
        .enumerate()
        .filter(|(i, _)| !used[*i])
        .min_by(|(_, (_, a)), (_, (_, b))| {
            let da = dist_sq(c_proj, project_onto_plane(*a, origin, dir));
            let db = dist_sq(c_proj, project_onto_plane(*b, origin, dir));
            da.total_cmp(&db)
        })
        .map(|(idx, _)| idx)
}

pub(super) fn map_apex_subentities(
    shape: &Shape,
    ctx: ApexContext,
    h_apex: f64,
    apex: [f64; 3],
    history: &mut PrismSubentityHistory,
) -> Result<Vec<Shape>, EvaluationFailure> {
    let mut edge_pools = partition_apex_edges(shape, ctx, h_apex, apex)?;
    let (mut start_vtxs, mut apex_vtx) = partition_apex_vertices(shape, ctx, h_apex, apex)?;
    let mut shapes = Vec::new();
    match_edge_history(history, &mut edge_pools, ctx, &mut shapes);
    match_vertex_history(history, &mut start_vtxs, &mut apex_vtx, ctx, &mut shapes);
    Ok(shapes)
}

fn partition_apex_edges(
    shape: &Shape,
    ctx: ApexContext,
    h_apex: f64,
    apex: [f64; 3],
) -> Result<ApexEdgePools, EvaluationFailure> {
    let mut pools = ApexEdgePools {
        start: Vec::new(),
        end: Vec::new(),
        lateral: Vec::new(),
    };
    let plane_tol = 1e-3 * h_apex.max(1e-4);
    for edge_shape in collect_shapes(shape, ShapeEnum::Edge)? {
        classify_apex_edge(edge_shape, ctx, (plane_tol, apex), &mut pools)?;
    }
    Ok(pools)
}

fn classify_apex_edge(
    edge_shape: Shape,
    ctx: ApexContext,
    (plane_tol, apex): (f64, [f64; 3]),
    pools: &mut ApexEdgePools,
) -> Result<(), EvaluationFailure> {
    let edge = topods::edge(&edge_shape).map_err(|c| native_err("apex subentity edge", c))?;
    if BRepTool::degenerated(&edge).unwrap_or(false) {
        pools.end.push((edge_shape, apex));
        return Ok(());
    }
    let pt = crate::kernel::prism::provenance::representative(&edge_shape, "apex edge")?;
    let target = if dot(sub(pt, ctx.origin), ctx.dir).abs() < plane_tol {
        &mut pools.start
    } else {
        &mut pools.lateral
    };
    target.push((edge_shape, pt));
    Ok(())
}

fn partition_apex_vertices(
    shape: &Shape,
    ctx: ApexContext,
    h_apex: f64,
    apex: [f64; 3],
) -> Result<(Vec<PointedShape>, Option<PointedShape>), EvaluationFailure> {
    let mut start_vtxs = Vec::new();
    let mut apex_vtx = None;
    for vtx_shape in collect_shapes(shape, ShapeEnum::Vertex)? {
        let pt = vertex_point(&vtx_shape)?;
        if dot(sub(pt, ctx.origin), ctx.dir) < h_apex * 0.5 {
            start_vtxs.push((vtx_shape, pt));
        } else {
            apex_vtx = Some((vtx_shape, apex));
        }
    }
    Ok((start_vtxs, apex_vtx))
}

fn match_edge_history(
    history: &mut PrismSubentityHistory,
    pools: &mut ApexEdgePools,
    ctx: ApexContext,
    shapes: &mut Vec<Shape>,
) {
    let mut kept = Vec::new();
    for mut rec in std::mem::take(&mut history.edges) {
        let matched = edge_pool_for_role(pools, rec.role)
            .and_then(|pool| take_nearest(pool, rec.point, ctx.origin, ctx.dir));
        if let Some((s, pt)) = matched {
            rec.point = pt;
            kept.push(rec);
            shapes.push(s);
        }
    }
    history.edges = kept;
}

fn edge_pool_for_role(
    pools: &mut ApexEdgePools,
    role: PrismSubentityRole,
) -> Option<&mut Vec<PointedShape>> {
    match role {
        PrismSubentityRole::StartEdge => Some(&mut pools.start),
        PrismSubentityRole::EndEdge => Some(&mut pools.end),
        PrismSubentityRole::LateralEdge => Some(&mut pools.lateral),
        _ => None,
    }
}

fn match_vertex_history(
    history: &mut PrismSubentityHistory,
    start_vtxs: &mut Vec<PointedShape>,
    apex_vtx: &mut Option<PointedShape>,
    ctx: ApexContext,
    shapes: &mut Vec<Shape>,
) {
    let mut kept = Vec::new();
    for mut rec in std::mem::take(&mut history.vertices) {
        if let Some((s, pt)) = take_vertex_for_role(rec.role, rec.point, start_vtxs, apex_vtx, ctx)
        {
            rec.point = pt;
            kept.push(rec);
            shapes.push(s);
        }
    }
    history.vertices = kept;
}

fn take_vertex_for_role(
    role: PrismSubentityRole,
    point: [f64; 3],
    start_vtxs: &mut Vec<PointedShape>,
    apex_vtx: &mut Option<PointedShape>,
    ctx: ApexContext,
) -> Option<PointedShape> {
    match role {
        PrismSubentityRole::StartVertex => take_nearest(start_vtxs, point, ctx.origin, ctx.dir),
        PrismSubentityRole::EndVertex => apex_vtx.take(),
        _ => None,
    }
}

fn project_onto_plane(point: [f64; 3], origin: [f64; 3], dir: [f64; 3]) -> [f64; 3] {
    sub(point, scale(dir, dot(sub(point, origin), dir)))
}

fn take_nearest(
    pool: &mut Vec<PointedShape>,
    target: [f64; 3],
    origin: [f64; 3],
    dir: [f64; 3],
) -> Option<PointedShape> {
    let target_proj = project_onto_plane(target, origin, dir);
    let idx = pool
        .iter()
        .enumerate()
        .min_by(|(_, (_, a)), (_, (_, b))| {
            let da = dist_sq(target_proj, project_onto_plane(*a, origin, dir));
            let db = dist_sq(target_proj, project_onto_plane(*b, origin, dir));
            da.total_cmp(&db)
        })?
        .0;
    Some(pool.swap_remove(idx))
}

fn collect_shapes(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, EvaluationFailure> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map)
        .map_err(|cause| native_err("apex topology map", cause))?;
    let mut out = Vec::with_capacity(map.extent());
    for i in 1..=map.extent() {
        out.push(
            map.find_key(i)
                .map_err(|cause| native_err("apex topology member", cause))?
                .clone(),
        );
    }
    Ok(out)
}

fn vertex_point(shape: &Shape) -> Result<[f64; 3], EvaluationFailure> {
    let v = topods::vertex(shape).map_err(|cause| native_err("apex vertex cast", cause))?;
    let p = BRepTool::pnt(&v).map_err(|cause| native_err("apex vertex point", cause))?;
    Ok([p.x(), p.y(), p.z()])
}
