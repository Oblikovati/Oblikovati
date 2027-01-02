// SPDX-License-Identifier: GPL-2.0-only
//! Construct cutting surfaces and section edges for Martensite B-rep Split (#3918).
use crate::{
    feature::split::{ResolvedSplitCurve, ResolvedSplitTool},
    sketch::SketchPlane,
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISection;
use martensite_tkbrep::{topexp, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::{
    bnd::BoundingBox3,
    gp::{Axis2, Circle3, Direction3, Point3, Transform3, Vector3},
};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_builder_api::{
        BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon,
        BRepBuilderAPIMakeShape, BRepBuilderAPITransform,
    },
};

/// A built cutting tool surface along with its reference plane `(origin, normal)` for side classification.
pub(super) struct BuiltSplitTool {
    pub(super) surface: Shape,
    pub(super) plane_origin: [f64; 3],
    pub(super) plane_normal: [f64; 3],
}

/// Build an oversized planar or ruled cutting surface covering `body`'s bounding box.
pub(super) fn build_split_tool(
    body: &Shape,
    tool: &ResolvedSplitTool,
) -> Result<BuiltSplitTool, String> {
    let (center, extent) = body_bounds_center_and_extent(body)?;
    match tool {
        ResolvedSplitTool::Plane(plane) => build_plane_tool(*plane, center, extent),
        ResolvedSplitTool::Curve(curve) => build_curve_tool(curve, extent),
    }
}

/// Compute the 1D intersection edges between `target_faces` and `tool_surface`.
pub(super) fn build_section_edges(
    target_faces: &[Shape],
    tool_surface: &Shape,
) -> Result<Vec<Shape>, String> {
    let mut edges = Vec::new();
    for face in target_faces {
        append_face_section_edges(face, tool_surface, &mut edges)?;
    }
    if edges.is_empty() {
        return Err("split faces: splitting tool does not intersect the selected faces".into());
    }
    Ok(edges)
}

fn append_face_section_edges(
    face: &Shape,
    tool_surface: &Shape,
    edges: &mut Vec<Shape>,
) -> Result<(), String> {
    let section = BRepAlgoAPISection::from_shapes(face, tool_surface, None, true)
        .map_err(|c| format!("split face section: {c}"))?;
    if !section.is_done() || section.has_errors() {
        return Err("split face section: expected completed intersection".into());
    }
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(section.shape(), ShapeEnum::Edge, &mut map)
        .map_err(|c| c.to_string())?;
    for index in 1..=map.extent() {
        edges.push(map.find_key(index).cloned().map_err(|c| c.to_string())?);
    }
    Ok(())
}

pub(super) fn body_bounds_center_and_extent(body: &Shape) -> Result<([f64; 3], f64), String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(body, &mut bounds, false, false)
        .map_err(|c| format!("split bounds: {c}"))?;
    let [xmin, ymin, zmin, xmax, ymax, zmax] = bounds
        .get()
        .map_err(|c| format!("split bounds extent: {c}"))?;
    let center = [
        0.5 * (xmin + xmax),
        0.5 * (ymin + ymax),
        0.5 * (zmin + zmax),
    ];
    let (dx, dy, dz) = (xmax - xmin, ymax - ymin, zmax - zmin);
    let diag = (dx * dx + dy * dy + dz * dz).sqrt();
    if !diag.is_finite() || diag <= 0.0 {
        return Err("split bounds: expected a nonempty target solid".into());
    }
    Ok((center, (diag * 2.5).max(10.0)))
}

pub(super) fn build_plane_tool(
    plane: SketchPlane,
    center: [f64; 3],
    extent: f64,
) -> Result<BuiltSplitTool, String> {
    let origin = plane.recipe().origin;
    let normal = unit_vector(plane.normal(), "split plane normal")?;
    let u = unit_vector(plane.recipe().x_axis, "split plane x-axis")?;
    let v = unit_vector(cross(normal, u), "split plane y-axis")?;
    let anchor = sub(center, scale(normal, dot(sub(center, origin), normal)));
    let surface = quad_face_from_frame(anchor, u, v, extent)?;
    Ok(BuiltSplitTool {
        surface,
        plane_origin: origin,
        plane_normal: normal,
    })
}

fn quad_face_from_frame(
    anchor: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    extent: f64,
) -> Result<Shape, String> {
    let wire = quad_wire_from_frame(anchor, u, v, extent)?;
    Ok(BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|c| format!("split plane face: {c}"))?
        .face()
        .map_err(|c| format!("split plane face result: {c}"))?
        .into())
}

fn quad_wire_from_frame(
    anchor: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    e: f64,
) -> Result<martensite_tkbrep::topods::Wire, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for (su, sv) in [(-e, -e), (e, -e), (e, e), (-e, e)] {
        let c = add(add(anchor, scale(u, su)), scale(v, sv));
        poly.add_point(Point3::new(c[0], c[1], c[2]))
            .map_err(|cause| format!("split plane corner: {cause}"))?;
    }
    poly.close()
        .map_err(|c| format!("split plane wire close: {c}"))?;
    poly.wire().map_err(|c| format!("split plane wire: {c}"))
}

type CurveEdgeSpec = (Shape, [f64; 3], [f64; 3], [f64; 3]);

fn build_curve_tool(curve: &ResolvedSplitCurve, extent: f64) -> Result<BuiltSplitTool, String> {
    let (edge, normal, plane_origin, plane_normal) = build_curve_edge(curve)?;
    let surface = sweep_edge_ribbon(&edge, normal, extent)?;
    Ok(BuiltSplitTool {
        surface,
        plane_origin,
        plane_normal,
    })
}

fn build_curve_edge(curve: &ResolvedSplitCurve) -> Result<CurveEdgeSpec, String> {
    if let ResolvedSplitCurve::Line {
        start,
        end,
        plane_normal,
    } = *curve
    {
        return build_line_curve(start, end, plane_normal);
    }
    build_arc_or_circle_curve(curve)
}

fn build_arc_or_circle_curve(curve: &ResolvedSplitCurve) -> Result<CurveEdgeSpec, String> {
    match *curve {
        ResolvedSplitCurve::Arc {
            center,
            start,
            end,
            counter_clockwise,
            plane,
        } => build_arc_curve(center, start, end, counter_clockwise, plane),
        ResolvedSplitCurve::Circle {
            center,
            radius,
            plane,
        } => build_circle_curve(center, radius, plane),
        ResolvedSplitCurve::Line { .. } => unreachable!(),
    }
}

fn build_line_curve(
    start: [f64; 3],
    end: [f64; 3],
    plane_normal: [f64; 3],
) -> Result<CurveEdgeSpec, String> {
    let p0 = Point3::new(start[0], start[1], start[2]);
    let p1 = Point3::new(end[0], end[1], end[2]);
    let edge: Shape = BRepBuilderAPIMakeEdge::from_points(p0, p1)
        .map_err(|c| format!("split line edge: {c}"))?
        .edge()
        .map_err(|c| format!("split line edge result: {c}"))?
        .into();
    let line_dir = unit_vector(sub(end, start), "split line direction")?;
    let n = unit_vector(plane_normal, "split sketch plane normal")?;
    let side_normal = unit_vector(cross(n, line_dir), "split line side normal")?;
    Ok((edge, n, start, side_normal))
}

fn build_arc_curve(
    center: [f64; 3],
    start: [f64; 3],
    end: [f64; 3],
    ccw: bool,
    plane: SketchPlane,
) -> Result<CurveEdgeSpec, String> {
    let n = unit_vector(plane.normal(), "split arc normal")?;
    let circle = make_circle(center, n, length(sub(start, center)))?;
    let (a, b) = if ccw { (start, end) } else { (end, start) };
    let (p0, p1) = (Point3::new(a[0], a[1], a[2]), Point3::new(b[0], b[1], b[2]));
    let edge: Shape = BRepBuilderAPIMakeEdge::from_circ_points(circle, p0, p1)
        .map_err(|c| format!("split arc edge: {c}"))?
        .edge()
        .map_err(|c| format!("split arc edge result: {c}"))?
        .into();
    Ok((edge, n, center, n))
}

fn build_circle_curve(
    center: [f64; 3],
    radius: f64,
    plane: SketchPlane,
) -> Result<CurveEdgeSpec, String> {
    let n = unit_vector(plane.normal(), "split circle normal")?;
    let circle = make_circle(center, n, radius)?;
    let edge: Shape = BRepBuilderAPIMakeEdge::from_circ(circle)
        .map_err(|c| format!("split circle edge: {c}"))?
        .edge()
        .map_err(|c| format!("split circle edge result: {c}"))?
        .into();
    Ok((edge, n, center, n))
}

fn make_circle(center: [f64; 3], n: [f64; 3], radius: f64) -> Result<Circle3, String> {
    let dir = Direction3::new(n[0], n[1], n[2]).map_err(|c| c.to_string())?;
    let axes =
        Axis2::new(Point3::new(center[0], center[1], center[2]), dir).map_err(|c| c.to_string())?;
    Circle3::new(axes, radius).map_err(|c| c.to_string())
}

fn sweep_edge_ribbon(edge: &Shape, normal: [f64; 3], extent: f64) -> Result<Shape, String> {
    let shifted = translate_curve_edge(edge, scale(normal, -extent))?;
    let s = scale(normal, 2.0 * extent);
    let mut prism =
        BRepPrimAPIMakePrism::new(&shifted, Vector3::new(s[0], s[1], s[2]), false, true)
            .map_err(|c| format!("split curve ribbon: {c}"))?;
    prism
        .shape()
        .cloned()
        .map_err(|c| format!("split curve ribbon shape: {c}"))
}

fn translate_curve_edge(edge: &Shape, d: [f64; 3]) -> Result<Shape, String> {
    let mut shift = Transform3::default();
    shift.set_translation(Vector3::new(d[0], d[1], d[2]));
    let mut moved = BRepBuilderAPITransform::with_shape(edge, shift, true, false)
        .map_err(|c| format!("split curve shift: {c}"))?;
    moved
        .shape()
        .cloned()
        .map_err(|c| format!("split curve shift shape: {c}"))
}

use crate::vec3::add;
use crate::vec3::cross;
use crate::vec3::dot;
use crate::vec3::scale;
use crate::vec3::sub;
fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
fn unit_vector(v: [f64; 3], label: &str) -> Result<[f64; 3], String> {
    let len = length(v);
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return Err(format!("{label}: expected a nonzero finite vector"));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}
