// SPDX-License-Identifier: GPL-2.0-only
//! Vertices and edges of a B-Rep definition. Edges share the vertices that the definition names,
//! so a loop closes on the topology and not on a comparison of coordinates (#4388).
use super::{
    definition_surfaces::{direction, point},
    nurbs::{build_bspline_curve, build_nurbs_edge},
};
use crate::{
    feature::non_parametric_base::{BrepBodyModel, BrepCurveModel, BrepEdgeModel},
    tolerances::{CONFUSION_TOL, DEFAULT_MAX_TOL_CM},
};
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topods::{Edge, Vertex},
};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::{
    geom::{GeomCircle, GeomCurve, GeomLine},
    top_abs::Orientation,
};
use martensite_tkmath::gp::{Axis1, Axis2, Circle3, Point3};

struct BoundedCurve {
    curve: Handle<dyn GeomCurve>,
    first: f64,
    last: f64,
}

/// Build one vertex for each definition vertex. Example: `build_vertices(&definition)?`.
pub(super) fn build_vertices(def: &BrepBodyModel) -> Result<Vec<Vertex>, String> {
    let build = |position: &[f64]| {
        let mut vertex = Vertex::default();
        BRepBuilder::default()
            .make_vertex_at(&mut vertex, point(position), CONFUSION_TOL)
            .map_err(|cause| format!("definition vertex {position:?}: {cause}"))?;
        Ok(vertex)
    };
    def.vertices.iter().map(|v| build(&v.position)).collect()
}

/// Build one edge for each definition edge. Example: `build_edges(&definition, &vertices)?`.
pub(super) fn build_edges(def: &BrepBodyModel, verts: &[Vertex]) -> Result<Vec<Edge>, String> {
    let build = |(index, edge)| {
        build_edge(edge, verts).map_err(|cause| format!("definition edges[{index}]: {cause}"))
    };
    def.edges.iter().enumerate().map(build).collect()
}

fn build_edge(def: &BrepEdgeModel, verts: &[Vertex]) -> Result<Edge, String> {
    // The contract lets a NURBS wire body leave out its vertices.
    if verts.is_empty() {
        let payload = def.curve.bspline.as_ref();
        return build_nurbs_edge(payload.ok_or("expected a bspline curve or vertices")?);
    }
    let bounded = bounded_curve(&def.curve)?;
    let ends = [def.start_vertex, def.end_vertex].map(|i| &verts[i as usize]);
    assemble_bounded_edge(&bounded, ends)
}

fn assemble_bounded_edge(bounded: &BoundedCurve, ends: [&Vertex; 2]) -> Result<Edge, String> {
    let failed = |c: martensite_tkernel::standard::Failure| c.to_string();
    let builder = BRepBuilder::default();
    let mut edge = Edge::default();
    builder
        .make_edge_with_curve(&mut edge, &bounded.curve, CONFUSION_TOL)
        .map_err(failed)?;
    attach_edge_ends(&builder, &mut edge, bounded, ends)?;
    builder
        .range(&edge, bounded.first, bounded.last, false)
        .map_err(failed)?;
    Ok(edge)
}

fn attach_edge_ends(
    builder: &BRepBuilder,
    edge: &mut Edge,
    bounded: &BoundedCurve,
    ends: [&Vertex; 2],
) -> Result<(), String> {
    let bounds = [
        (bounded.first, Orientation::Forward),
        (bounded.last, Orientation::Reversed),
    ];
    for (vertex, (param, orient)) in ends.into_iter().zip(bounds) {
        cover_curve_end(builder, vertex, &bounded.curve, param)?;
        builder
            .add(edge, &vertex.oriented(orient))
            .map_err(|c| c.to_string())?;
    }
    Ok(())
}

/// Raise the vertex tolerance to the measured gap, or refuse a gap that is not a tolerance.
fn cover_curve_end(
    builder: &BRepBuilder,
    vertex: &Vertex,
    curve: &Handle<dyn GeomCurve>,
    parameter: f64,
) -> Result<(), String> {
    let curve = curve.get().ok_or("expected a 3D curve")?;
    let end = curve.d0(parameter).map_err(|cause| cause.to_string())?;
    let position = BRepTool::pnt(vertex).map_err(|cause| cause.to_string())?;
    let gap = end.distance(&position);
    if gap > DEFAULT_MAX_TOL_CM {
        let (end, position) = (end.coordinates(), position.coordinates());
        return Err(format!(
            "vertex {position:?} is {gap} cm from the curve end {end:?}: expected at most {DEFAULT_MAX_TOL_CM} cm"
        ));
    }
    builder
        .update_vertex_tolerance(vertex, gap.max(CONFUSION_TOL))
        .map_err(|cause| cause.to_string())
}

fn bounded_curve(c: &BrepCurveModel) -> Result<BoundedCurve, String> {
    let coordinates = |field: &Option<Vec<f64>>| field.clone().unwrap_or_default();
    match c.kind.as_str() {
        "lineSegment" | "polyline" => {
            let points = coordinates(&c.points);
            bounded_line(point(&points), point(&points[points.len() - 3..]))
        }
        "arc" => bounded_arc(c),
        "bspline" => {
            let payload = c.bspline.as_ref().ok_or("missing bspline payload")?;
            let curve = build_bspline_curve(payload)?;
            let bounds = curve.get().ok_or("expected a 3D curve")?;
            let (first, last) = (bounds.first_parameter(), bounds.last_parameter());
            Ok(BoundedCurve { curve, first, last })
        }
        other => Err(format!("unsupported curve kind {other:?}")),
    }
}

fn bounded_line(start: Point3, end: Point3) -> Result<BoundedCurve, String> {
    let (a, b) = (start.coordinates(), end.coordinates());
    let along = direction(&[b[0] - a[0], b[1] - a[1], b[2] - a[2]])?;
    Ok(BoundedCurve {
        curve: Handle::new(GeomLine::new(Axis1::new(start, along))).cast(),
        first: 0.0,
        last: start.distance(&end),
    })
}

/// A negative sweep is a positive sweep about the opposite normal.
fn bounded_arc(c: &BrepCurveModel) -> Result<BoundedCurve, String> {
    let side = c.sweep_angle.signum();
    let part = |field: &Option<Vec<f64>>| field.clone().unwrap_or_default();
    let normal: Vec<f64> = part(&c.normal).iter().map(|value| value * side).collect();
    let frame = Axis2::with_x_direction(
        point(&part(&c.center)),
        direction(&normal)?,
        direction(&part(&c.ref_dir))?,
    )
    .map_err(|cause| cause.to_string())?;
    let circle = Circle3::new(frame, c.radius).map_err(|cause| cause.to_string())?;
    let first = c.start_angle * side;
    Ok(BoundedCurve {
        curve: Handle::new(GeomCircle::from_circ(circle)).cast(),
        first,
        last: first + c.sweep_angle.abs().min(std::f64::consts::TAU),
    })
}
