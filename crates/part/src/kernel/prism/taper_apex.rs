// SPDX-License-Identifier: GPL-2.0-only
//! Clamp inward-tapered extrusions that collapse to a cone or pyramid apex before the depth (#4236).
mod mapping;

use super::taper::TaperedPrism;
use super::*;
use martensite_tkbrep::{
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

#[derive(Clone, Copy)]
struct ApexContext {
    origin: [f64; 3],
    dir: [f64; 3],
    depth: f64,
    tan_angle: f64,
}

pub(super) fn try_build_apex_clamped(
    plane: SketchPlane,
    vector: Vector3,
    radians: f64,
    faces: &[(PrismFaceRole, Shape)],
    history: Option<&mut PrismSubentityHistory>,
) -> Result<Option<TaperedPrism>, EvaluationFailure> {
    let Some(ctx) = apex_context(plane, vector, radians) else {
        return Ok(None);
    };
    let Some(start_face) = single_wire_start_face(faces)? else {
        return Ok(None);
    };
    let sides = collect_side_faces(faces);
    match sides.as_slice() {
        [(id, side)] => try_build_cone_apex(plane, ctx, *id, side, history),
        s if s.len() >= 3 => try_build_pyramid_apex(ctx, start_face, s, history),
        _ => Ok(None),
    }
}

fn apex_context(plane: SketchPlane, vector: Vector3, radians: f64) -> Option<ApexContext> {
    if radians >= 0.0 {
        return None;
    }
    let depth = vector.magnitude();
    let tan_angle = (-radians).tan();
    if !depth.is_finite() || depth <= APEX_TOL || !tan_angle.is_finite() || tan_angle <= 0.0 {
        return None;
    }
    Some(ApexContext {
        origin: plane.recipe().origin,
        dir: [vector.x() / depth, vector.y() / depth, vector.z() / depth],
        depth,
        tan_angle,
    })
}

fn single_wire_start_face(
    faces: &[(PrismFaceRole, Shape)],
) -> Result<Option<&Shape>, EvaluationFailure> {
    let Some((_, start_face)) = faces.iter().find(|(role, _)| *role == PrismFaceRole::Start) else {
        return Ok(None);
    };
    Ok((face_wire_count(start_face)? == 1).then_some(start_face))
}

fn collect_side_faces(faces: &[(PrismFaceRole, Shape)]) -> Vec<(u64, &Shape)> {
    faces
        .iter()
        .filter_map(|(role, shape)| match role {
            PrismFaceRole::ProfileEdge(id) => Some((*id, shape)),
            _ => None,
        })
        .collect()
}

fn try_build_cone_apex(
    plane: SketchPlane,
    ctx: ApexContext,
    curve_id: u64,
    side: &Shape,
    history: Option<&mut PrismSubentityHistory>,
) -> Result<Option<TaperedPrism>, EvaluationFailure> {
    let Some((r, h, center)) = cone_apex_params(ctx, side)? else {
        return Ok(None);
    };
    let axes = build_cone_axes(center, ctx.dir, plane.recipe().x_axis)?;
    let (shape, faces) = build_cone_solid(axes, r, h, curve_id)?;
    let subentities =
        map_optional_subentities(&shape, ctx, h, add(center, scale(ctx.dir, h)), history)?;
    Ok(Some(TaperedPrism {
        shape,
        faces,
        subentities,
    }))
}

fn cone_apex_params(
    ctx: ApexContext,
    side_shape: &Shape,
) -> Result<Option<(f64, f64, [f64; 3])>, EvaluationFailure> {
    let Some(cyl) = side_cylinder(side_shape)? else {
        return Ok(None);
    };
    let (radius, h_apex) = (cyl.radius(), cyl.radius() / ctx.tan_angle);
    if !radius.is_finite() || radius <= APEX_TOL || h_apex > ctx.depth + APEX_TOL {
        return Ok(None);
    }
    let loc = cyl.axis().location();
    let cyl_loc = [loc.x(), loc.y(), loc.z()];
    let center = sub(
        cyl_loc,
        scale(ctx.dir, dot(sub(cyl_loc, ctx.origin), ctx.dir)),
    );
    Ok(Some((radius, h_apex, center)))
}

fn side_cylinder(
    side_shape: &Shape,
) -> Result<Option<martensite_tkmath::gp::Cylinder3>, EvaluationFailure> {
    let face =
        topods::face(side_shape).map_err(|cause| native_err("cone taper side face", cause))?;
    let adaptor = BRepAdaptorSurface::with_face(&face, false)
        .map_err(|cause| native_err("cone taper surface adaptor", cause))?;
    if !matches!(adaptor.get_type(), Ok(SurfaceType::Cylinder)) {
        return Ok(None);
    }
    adaptor
        .cylinder()
        .map(Some)
        .map_err(|cause| native_err("cone taper cylinder", cause))
}

fn build_cone_axes(
    center: [f64; 3],
    dir: [f64; 3],
    x_axis: [f64; 3],
) -> Result<Axis2, EvaluationFailure> {
    let x_dir = orthogonal_x(x_axis, dir);
    Axis2::with_x_direction(
        Point3::new(center[0], center[1], center[2]),
        Direction3::new(dir[0], dir[1], dir[2])
            .map_err(|cause| native_err("cone taper axis", cause))?,
        Direction3::new(x_dir[0], x_dir[1], x_dir[2])
            .map_err(|cause| native_err("cone taper x-axis", cause))?,
    )
    .map_err(|cause| native_err("cone taper frame", cause))
}

fn build_cone_solid(
    axes: Axis2,
    radius: f64,
    h_apex: f64,
    curve_id: u64,
) -> Result<(Shape, Vec<(PrismFaceRole, Shape)>), EvaluationFailure> {
    let mut maker = BRepPrimAPIMakeCone::with_axes(axes, radius, 0.0, h_apex)
        .map_err(|c| native_err("cone taper primitive", c))?;
    let shape = maker
        .shape()
        .cloned()
        .map_err(|c| native_err("cone taper shape", c))?;
    crate::kernel::checked_shape::require_geometry(&shape, "tapered cone apex")?;
    Ok((shape, cone_faces(maker.cone(), curve_id)?))
}

fn cone_faces(
    cone: &mut martensite_tkprim::brep_prim::BRepPrimCone,
    curve_id: u64,
) -> Result<Vec<(PrismFaceRole, Shape)>, EvaluationFailure> {
    let bottom = cone
        .bottom_face()
        .map_err(|c| native_err("cone taper bottom face", c))?
        .as_ref()
        .clone();
    let lateral = cone
        .lateral_face()
        .map_err(|c| native_err("cone taper lateral face", c))?
        .as_ref()
        .clone();
    Ok(vec![
        (PrismFaceRole::Start, bottom),
        (PrismFaceRole::ProfileEdge(curve_id), lateral),
    ])
}

fn try_build_pyramid_apex(
    ctx: ApexContext,
    start: &Shape,
    sides: &[(u64, &Shape)],
    history: Option<&mut PrismSubentityHistory>,
) -> Result<Option<TaperedPrism>, EvaluationFailure> {
    let Some((h, apex)) = pyramid_apex_point(ctx, start, sides)? else {
        return Ok(None);
    };
    let Some(shape) = build_pyramid_loft(start, apex)? else {
        return Ok(None);
    };
    let faces = mapping::match_pyramid_faces(&shape, ctx.origin, ctx.dir, sides)?;
    let subentities = map_optional_subentities(&shape, ctx, h, apex, history)?;
    Ok(Some(TaperedPrism {
        shape,
        faces,
        subentities,
    }))
}

fn pyramid_apex_point(
    ctx: ApexContext,
    start: &Shape,
    sides: &[(u64, &Shape)],
) -> Result<Option<(f64, [f64; 3])>, EvaluationFailure> {
    let (_, centroid, _) = report::face_measurement(
        start,
        Entity::Face(PrismFaceRole::Start),
        "pyramid taper start face",
    )?;
    let Some(h) = pyramid_apex_height(ctx, centroid, sides)? else {
        return Ok(None);
    };
    Ok(Some((h, add(centroid, scale(ctx.dir, h)))))
}

fn pyramid_apex_height(
    ctx: ApexContext,
    centroid: [f64; 3],
    sides: &[(u64, &Shape)],
) -> Result<Option<f64>, EvaluationFailure> {
    let mut distances = Vec::with_capacity(sides.len());
    for (_, side_shape) in sides {
        let Some(d) = side_plane_distance(side_shape, centroid)? else {
            return Ok(None);
        };
        distances.push(d);
    }
    let min_d = distances.iter().copied().fold(f64::INFINITY, f64::min);
    let max_d = distances.iter().copied().fold(0.0_f64, f64::max);
    if (max_d - min_d) > 1e-3 * max_d.max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL) {
        return Ok(None);
    }
    let h_apex = 0.5 * (min_d + max_d) / ctx.tan_angle;
    Ok((h_apex <= ctx.depth + APEX_TOL).then_some(h_apex))
}

fn side_plane_distance(
    side_shape: &Shape,
    centroid: [f64; 3],
) -> Result<Option<f64>, EvaluationFailure> {
    let face =
        topods::face(side_shape).map_err(|cause| native_err("pyramid taper side face", cause))?;
    let adaptor = BRepAdaptorSurface::with_face(&face, false)
        .map_err(|cause| native_err("pyramid taper surface adaptor", cause))?;
    if !matches!(adaptor.get_type(), Ok(SurfaceType::Plane)) {
        return Ok(None);
    }
    let plane = adaptor
        .plane()
        .map_err(|cause| native_err("pyramid taper side plane", cause))?;
    let (p, n) = (plane.location(), plane.axis().direction());
    let d = dot(sub([p.x(), p.y(), p.z()], centroid), [n.x(), n.y(), n.z()]).abs();
    Ok((d.is_finite() && d > APEX_TOL).then_some(d))
}

fn build_pyramid_loft(start: &Shape, apex: [f64; 3]) -> Result<Option<Shape>, EvaluationFailure> {
    let (wire, vtx) = (first_face_wire(start)?, make_apex_vertex(apex)?);
    let mut loft =
        BRepOffsetAPIThruSections::new(true, true, crate::tolerances::GEOMETRIC_COINCIDENCE_TOL);
    loft.add_wire(&wire);
    loft.add_vertex(&vtx)
        .map_err(|c| native_err("pyramid taper add apex", c))?;
    loft.build(&Default::default())
        .map_err(|c| native_err("pyramid taper build", c))?;
    if !loft.is_done() {
        return Ok(None);
    }
    let shape = loft
        .shape()
        .cloned()
        .map_err(|c| native_err("pyramid taper shape", c))?;
    crate::kernel::checked_shape::require_geometry(&shape, "tapered pyramid apex")?;
    Ok(Some(shape))
}

fn first_face_wire(face: &Shape) -> Result<topods::Wire, EvaluationFailure> {
    let mut wires = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Wire, &mut wires)
        .map_err(|cause| native_err("pyramid taper start wire", cause))?;
    let wire_shape = wires
        .find_key(1)
        .map_err(|cause| native_err("pyramid taper wire lookup", cause))?;
    topods::wire(wire_shape).map_err(|cause| native_err("pyramid taper wire cast", cause))
}

fn make_apex_vertex(apex: [f64; 3]) -> Result<topods::Vertex, EvaluationFailure> {
    let vtx_maker = BRepBuilderAPIMakeVertex::new(Point3::new(apex[0], apex[1], apex[2]))
        .map_err(|cause| native_err("pyramid taper apex vertex", cause))?;
    vtx_maker
        .vertex()
        .map_err(|cause| native_err("pyramid taper apex vertex read", cause))
}

fn map_optional_subentities(
    shape: &Shape,
    ctx: ApexContext,
    h_apex: f64,
    apex: [f64; 3],
    history: Option<&mut PrismSubentityHistory>,
) -> Result<Vec<Shape>, EvaluationFailure> {
    match history {
        Some(h) => mapping::map_apex_subentities(shape, ctx, h_apex, apex, h),
        None => Ok(Vec::new()),
    }
}

fn face_wire_count(face: &Shape) -> Result<usize, EvaluationFailure> {
    let mut wires = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Wire, &mut wires)
        .map_err(|cause| native_err("taper start wires", cause))?;
    Ok(wires.extent())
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
