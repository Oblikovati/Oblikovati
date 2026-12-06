// SPDX-License-Identifier: GPL-2.0-only
//! Clamp inward-tapered extrusions that collapse to a cone or pyramid apex before the depth (#4236).
use super::taper::TaperedPrism;
use super::*;
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorSurface,
    topexp,
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::ShapeEnum};
use martensite_tkmath::{
    geom_abs::SurfaceType,
    gp::{Axis2, Direction3, Point3, Vector3},
};
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIThruSections;
use martensite_tkprim::{brep_prim::BRepPrimOneAxis, brep_prim_api::BRepPrimAPIMakeCone};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPIMakeVertex};

/// Tolerance (in cm) for deciding that an inward taper closes the profile at or before the depth.
const APEX_TOL: f64 = 1e-6;

pub(super) fn try_build_apex_clamped(
    plane: SketchPlane,
    vector: Vector3,
    radians: f64,
    faces: &[(PrismFaceRole, Shape)],
    subentity_history: Option<&mut PrismSubentityHistory>,
) -> Result<Option<TaperedPrism>, EvaluationFailure> {
    if radians >= 0.0 {
        return Ok(None);
    }
    let depth = vector.magnitude();
    let tan_angle = (-radians).tan();
    if !depth.is_finite() || depth <= APEX_TOL || !tan_angle.is_finite() || tan_angle <= 0.0 {
        return Ok(None);
    }
    let start_face = faces
        .iter()
        .find(|(role, _)| *role == PrismFaceRole::Start)
        .map(|(_, shape)| shape);
    let Some(start_face) = start_face else {
        return Ok(None);
    };
    if face_wire_count(start_face)? != 1 {
        return Ok(None);
    }
    let dir = [vector.x() / depth, vector.y() / depth, vector.z() / depth];
    let origin = plane.recipe().origin;
    let sides: Vec<(u64, &Shape)> = faces
        .iter()
        .filter_map(|(role, shape)| match role {
            PrismFaceRole::ProfileEdge(id) => Some((*id, shape)),
            _ => None,
        })
        .collect();
    if let [(curve_id, side_shape)] = sides.as_slice() {
        return try_build_cone_apex(
            plane,
            origin,
            dir,
            depth,
            tan_angle,
            *curve_id,
            side_shape,
            subentity_history,
        );
    }
    if sides.len() >= 3 {
        return try_build_pyramid_apex(
            origin,
            dir,
            depth,
            tan_angle,
            start_face,
            &sides,
            subentity_history,
        );
    }
    Ok(None)
}

#[allow(clippy::too_many_arguments)]
fn try_build_cone_apex(
    plane: SketchPlane,
    origin: [f64; 3],
    dir: [f64; 3],
    depth: f64,
    tan_angle: f64,
    curve_id: u64,
    side_shape: &Shape,
    subentity_history: Option<&mut PrismSubentityHistory>,
) -> Result<Option<TaperedPrism>, EvaluationFailure> {
    let face =
        topods::face(side_shape).map_err(|cause| native_err("cone taper side face", cause))?;
    let adaptor = BRepAdaptorSurface::with_face(&face, false)
        .map_err(|cause| native_err("cone taper surface adaptor", cause))?;
    if !matches!(adaptor.get_type(), Ok(SurfaceType::Cylinder)) {
        return Ok(None);
    }
    let cyl = adaptor
        .cylinder()
        .map_err(|cause| native_err("cone taper cylinder", cause))?;
    let radius = cyl.radius();
    let h_apex = radius / tan_angle;
    if !radius.is_finite() || radius <= APEX_TOL || h_apex > depth + APEX_TOL {
        return Ok(None);
    }
    let loc = cyl.axis().location();
    let cyl_loc = [loc.x(), loc.y(), loc.z()];
    let along = dot(sub(cyl_loc, origin), dir);
    let center = sub(cyl_loc, scale(dir, along));
    let x_dir = orthogonal_x(plane.recipe().x_axis, dir);
    let axes = Axis2::with_x_direction(
        Point3::new(center[0], center[1], center[2]),
        Direction3::new(dir[0], dir[1], dir[2])
            .map_err(|cause| native_err("cone taper axis", cause))?,
        Direction3::new(x_dir[0], x_dir[1], x_dir[2])
            .map_err(|cause| native_err("cone taper x-axis", cause))?,
    )
    .map_err(|cause| native_err("cone taper frame", cause))?;
    let mut maker = BRepPrimAPIMakeCone::with_axes(axes, radius, 0.0, h_apex)
        .map_err(|cause| native_err("cone taper primitive", cause))?;
    let shape = maker
        .shape()
        .cloned()
        .map_err(|cause| native_err("cone taper shape", cause))?;
    crate::kernel::checked_shape::require_geometry(&shape, "tapered cone apex")?;
    let cone = maker.cone();
    let bottom: Shape = cone
        .bottom_face()
        .map_err(|cause| native_err("cone taper bottom face", cause))?
        .as_ref()
        .clone();
    let lateral: Shape = cone
        .lateral_face()
        .map_err(|cause| native_err("cone taper lateral face", cause))?
        .as_ref()
        .clone();
    let apex = add(center, scale(dir, h_apex));
    let subentities = match subentity_history {
        Some(history) => map_apex_subentities(&shape, origin, dir, h_apex, apex, history)?,
        None => Vec::new(),
    };
    Ok(Some(TaperedPrism {
        shape,
        faces: vec![
            (PrismFaceRole::Start, bottom),
            (PrismFaceRole::ProfileEdge(curve_id), lateral),
        ],
        subentities,
    }))
}

fn try_build_pyramid_apex(
    origin: [f64; 3],
    dir: [f64; 3],
    depth: f64,
    tan_angle: f64,
    start_face: &Shape,
    sides: &[(u64, &Shape)],
    subentity_history: Option<&mut PrismSubentityHistory>,
) -> Result<Option<TaperedPrism>, EvaluationFailure> {
    let (_, centroid, _) = report::face_measurement(
        start_face,
        Entity::Face(PrismFaceRole::Start),
        "pyramid taper start face",
    )?;
    let mut distances = Vec::with_capacity(sides.len());
    for (_, side_shape) in sides {
        let face = topods::face(side_shape)
            .map_err(|cause| native_err("pyramid taper side face", cause))?;
        let adaptor = BRepAdaptorSurface::with_face(&face, false)
            .map_err(|cause| native_err("pyramid taper surface adaptor", cause))?;
        if !matches!(adaptor.get_type(), Ok(SurfaceType::Plane)) {
            return Ok(None);
        }
        let plane = adaptor
            .plane()
            .map_err(|cause| native_err("pyramid taper side plane", cause))?;
        let p = plane.location();
        let n = plane.axis().direction();
        let p_arr = [p.x(), p.y(), p.z()];
        let n_arr = [n.x(), n.y(), n.z()];
        let d = dot(sub(p_arr, centroid), n_arr).abs();
        if !d.is_finite() || d <= APEX_TOL {
            return Ok(None);
        }
        distances.push(d);
    }
    let min_d = distances.iter().copied().fold(f64::INFINITY, f64::min);
    let max_d = distances.iter().copied().fold(0.0_f64, f64::max);
    if (max_d - min_d) > 1e-3 * max_d.max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL) {
        return Ok(None);
    }
    let r_in = 0.5 * (min_d + max_d);
    let h_apex = r_in / tan_angle;
    if h_apex > depth + APEX_TOL {
        return Ok(None);
    }
    let apex = add(centroid, scale(dir, h_apex));
    let mut wires = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(start_face, ShapeEnum::Wire, &mut wires)
        .map_err(|cause| native_err("pyramid taper start wire", cause))?;
    let wire_shape = wires
        .find_key(1)
        .map_err(|cause| native_err("pyramid taper wire lookup", cause))?;
    let start_wire =
        topods::wire(wire_shape).map_err(|cause| native_err("pyramid taper wire cast", cause))?;
    let vtx_maker = BRepBuilderAPIMakeVertex::new(Point3::new(apex[0], apex[1], apex[2]))
        .map_err(|cause| native_err("pyramid taper apex vertex", cause))?;
    let apex_vertex = vtx_maker
        .vertex()
        .map_err(|cause| native_err("pyramid taper apex vertex read", cause))?;
    let mut loft =
        BRepOffsetAPIThruSections::new(true, true, crate::tolerances::GEOMETRIC_COINCIDENCE_TOL);
    loft.add_wire(&start_wire);
    loft.add_vertex(&apex_vertex)
        .map_err(|cause| native_err("pyramid taper add apex", cause))?;
    loft.build(&Default::default())
        .map_err(|cause| native_err("pyramid taper build", cause))?;
    if !loft.is_done() {
        return Ok(None);
    }
    let shape = loft
        .shape()
        .cloned()
        .map_err(|cause| native_err("pyramid taper shape", cause))?;
    crate::kernel::checked_shape::require_geometry(&shape, "tapered pyramid apex")?;
    let mapped_faces = match_pyramid_faces(&shape, origin, dir, sides)?;
    let subentities = match subentity_history {
        Some(history) => map_apex_subentities(&shape, origin, dir, h_apex, apex, history)?,
        None => Vec::new(),
    };
    Ok(Some(TaperedPrism {
        shape,
        faces: mapped_faces,
        subentities,
    }))
}

fn match_pyramid_faces(
    shape: &Shape,
    origin: [f64; 3],
    dir: [f64; 3],
    sides: &[(u64, &Shape)],
) -> Result<Vec<(PrismFaceRole, Shape)>, EvaluationFailure> {
    let mut face_map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Face, &mut face_map)
        .map_err(|cause| native_err("pyramid taper faces", cause))?;
    let mut side_centroids = Vec::with_capacity(sides.len());
    for (curve_id, side_shape) in sides {
        let (_, c, _) = report::face_measurement(
            side_shape,
            Entity::Face(PrismFaceRole::ProfileEdge(*curve_id)),
            "pyramid source side",
        )?;
        side_centroids.push((*curve_id, c));
    }
    let mut result = Vec::with_capacity(face_map.extent());
    let mut used = vec![false; side_centroids.len()];
    for idx in 1..=face_map.extent() {
        let f = face_map
            .find_key(idx)
            .map_err(|cause| native_err("pyramid face lookup", cause))?
            .clone();
        let (_, c, _) = report::face_measurement(&f, Entity::Body, "pyramid face centroid")?;
        if dot(sub(c, origin), dir).abs() < 1e-4 {
            result.push((PrismFaceRole::Start, f));
            continue;
        }
        let c_proj = sub(c, scale(dir, dot(sub(c, origin), dir)));
        let best = side_centroids
            .iter()
            .enumerate()
            .filter(|(i, _)| !used[*i])
            .min_by(|(_, (_, a)), (_, (_, b))| {
                let da = dist_sq(c_proj, sub(*a, scale(dir, dot(sub(*a, origin), dir))));
                let db = dist_sq(c_proj, sub(*b, scale(dir, dot(sub(*b, origin), dir))));
                da.total_cmp(&db)
            });
        let Some((best_idx, (curve_id, _))) = best else {
            return Err(Phase::History.refused(
                Kind::IncompleteHistory,
                Entity::Body,
                "pyramid taper: unmatched lateral face".into(),
            ));
        };
        used[best_idx] = true;
        result.push((PrismFaceRole::ProfileEdge(*curve_id), f));
    }
    Ok(result)
}

fn map_apex_subentities(
    shape: &Shape,
    origin: [f64; 3],
    dir: [f64; 3],
    h_apex: f64,
    apex: [f64; 3],
    history: &mut PrismSubentityHistory,
) -> Result<Vec<Shape>, EvaluationFailure> {
    let edges = collect_shapes(shape, ShapeEnum::Edge)?;
    let vertices = collect_shapes(shape, ShapeEnum::Vertex)?;
    let mut start_edges = Vec::new();
    let mut end_edges = Vec::new();
    let mut lateral_edges = Vec::new();
    let plane_tol = 1e-3 * h_apex.max(1e-4);
    for edge_shape in edges {
        let edge =
            topods::edge(&edge_shape).map_err(|cause| native_err("apex subentity edge", cause))?;
        if BRepTool::degenerated(&edge).unwrap_or(false) {
            end_edges.push((edge_shape, apex));
        } else {
            let pt = super::provenance::representative(&edge_shape, "apex edge")?;
            if dot(sub(pt, origin), dir).abs() < plane_tol {
                start_edges.push((edge_shape, pt));
            } else {
                lateral_edges.push((edge_shape, pt));
            }
        }
    }
    let mut start_vtxs = Vec::new();
    let mut apex_vtx = None;
    for vtx_shape in vertices {
        let pt = vertex_point(&vtx_shape)?;
        if dot(sub(pt, origin), dir) < h_apex * 0.5 {
            start_vtxs.push((vtx_shape, pt));
        } else {
            apex_vtx = Some((vtx_shape, apex));
        }
    }
    let mut kept_edges = Vec::new();
    let mut shapes = Vec::new();
    for mut rec in std::mem::take(&mut history.edges) {
        let pool = match rec.role {
            PrismSubentityRole::StartEdge => Some(&mut start_edges),
            PrismSubentityRole::EndEdge => Some(&mut end_edges),
            PrismSubentityRole::LateralEdge => Some(&mut lateral_edges),
            _ => None,
        };
        if let Some(pool) = pool
            && let Some((s, pt)) = take_nearest(pool, rec.point, origin, dir)
        {
            rec.point = pt;
            kept_edges.push(rec);
            shapes.push(s);
        }
    }
    history.edges = kept_edges;
    let mut kept_vertices = Vec::new();
    for mut rec in std::mem::take(&mut history.vertices) {
        let matched = match rec.role {
            PrismSubentityRole::StartVertex => {
                take_nearest(&mut start_vtxs, rec.point, origin, dir)
            }
            PrismSubentityRole::EndVertex => apex_vtx.take(),
            _ => None,
        };
        if let Some((s, pt)) = matched {
            rec.point = pt;
            kept_vertices.push(rec);
            shapes.push(s);
        }
    }
    history.vertices = kept_vertices;
    Ok(shapes)
}

fn take_nearest(
    pool: &mut Vec<(Shape, [f64; 3])>,
    target: [f64; 3],
    origin: [f64; 3],
    dir: [f64; 3],
) -> Option<(Shape, [f64; 3])> {
    let target_proj = sub(target, scale(dir, dot(sub(target, origin), dir)));
    let idx = pool
        .iter()
        .enumerate()
        .min_by(|(_, (_, a)), (_, (_, b))| {
            let da = dist_sq(target_proj, sub(*a, scale(dir, dot(sub(*a, origin), dir))));
            let db = dist_sq(target_proj, sub(*b, scale(dir, dot(sub(*b, origin), dir))));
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

fn face_wire_count(face: &Shape) -> Result<usize, EvaluationFailure> {
    let mut wires = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Wire, &mut wires)
        .map_err(|cause| native_err("taper start wires", cause))?;
    Ok(wires.extent())
}

fn vertex_point(shape: &Shape) -> Result<[f64; 3], EvaluationFailure> {
    let v = topods::vertex(shape).map_err(|cause| native_err("apex vertex cast", cause))?;
    let p = BRepTool::pnt(&v).map_err(|cause| native_err("apex vertex point", cause))?;
    Ok([p.x(), p.y(), p.z()])
}

fn orthogonal_x(x_axis: [f64; 3], dir: [f64; 3]) -> [f64; 3] {
    let proj = sub(x_axis, scale(dir, dot(x_axis, dir)));
    let len = dot(proj, proj).sqrt();
    if len > crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return [proj[0] / len, proj[1] / len, proj[2] / len];
    }
    let fallback = if dir[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let p = sub(fallback, scale(dir, dot(fallback, dir)));
    let l = dot(p, p).sqrt();
    [p[0] / l, p[1] / l, p[2] / l]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub(a, b);
    dot(d, d)
}
fn native_err(message: &str, cause: martensite_tkernel::standard::Failure) -> EvaluationFailure {
    Phase::Prism.native(Entity::Body, message.to_owned(), cause)
}
