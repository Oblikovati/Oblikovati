// SPDX-License-Identifier: GPL-2.0-only
//! Real Martensite planar wire/face construction from `Sketch2D`, solid Booleans, and bounds.

use crate::graph::BooleanOp;
use crate::tolerances::{CONFUSION_TOL, DIRECTION_TOL, SINGULARITY_TOL};
use martensite_tkbo::{bop_algo::Operation, brep_algo_api::BRepAlgoAPIBooleanOperation};
use martensite_tkbrep::topods::{Edge, Face, Shape, Wire};
use martensite_tkernel::ncollection::List;
use martensite_tkmath::{
    bnd::BoundingBox3,
    gp::{Axis2, Circle3, Direction3, Point3},
};
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakeWire},
};
use oblikovati_foundation::{DomainError, Vec3};
use oblikovati_sketch::{Sketch2D, SketchPlane};
use std::collections::{BTreeMap, BTreeSet};

/// Convert a 2D point on a [`SketchPlane`] into 3D model coordinates.
pub(crate) fn sketch_point_to_3d(plane: &SketchPlane, p: [f64; 2]) -> [f64; 3] {
    let r = plane.recipe();
    let (o, x, y) = (r.origin, r.x_axis, r.y_axis);
    [
        o[0] + x[0] * p[0] + y[0] * p[1],
        o[1] + x[1] * p[0] + y[1] * p[1],
        o[2] + x[2] * p[0] + y[2] * p[1],
    ]
}

/// Build a closed Martensite `Wire` from the first closed non-construction loop in `sketch`.
pub(crate) fn build_sketch_wire(
    sketch: &Sketch2D,
    plane: &SketchPlane,
) -> Result<Wire, DomainError> {
    if let Some(circle) = sketch
        .circles()
        .iter()
        .find(|c| !sketch.is_construction(c.id).unwrap_or(false))
    {
        let center = sketch
            .point(circle.center)
            .map_err(|e| err("SketchCircle", &e.to_string()))?;
        return build_circle_wire(plane, center.position, circle.radius);
    }
    let pts = extract_closed_polygon_3d(sketch, plane)?;
    build_polygon_wire(&pts)
}

/// Build a planar Martensite `Face` bounded by the closed outer wire of `sketch`.
pub(crate) fn build_sketch_face(
    sketch: &Sketch2D,
    plane: &SketchPlane,
) -> Result<Face, DomainError> {
    let wire = build_sketch_wire(sketch, plane)?;
    BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .and_then(|m| m.face())
        .map_err(|e| err("BRepBuilderAPIMakeFace", &e.to_string()))
}

/// Build a Martensite `Wire` from an ordered polyline of 3D points (open spine for Sweep).
pub(crate) fn build_open_polyline_wire(points: &[[f64; 3]]) -> Result<Wire, DomainError> {
    if points.len() < 2 {
        return Err(err("SweepPath", "at least two distinct 3D points"));
    }
    let mut maker = BRepBuilderAPIMakeWire::new();
    for seg in points.windows(2) {
        let edge = make_segment_edge(seg[0], seg[1])?;
        maker
            .add_edge(&edge)
            .map_err(|e| err("AddPolylineEdge", &e.to_string()))?;
    }
    maker
        .wire()
        .map_err(|e| err("BRepBuilderAPIMakeWire", &e.to_string()))
}

fn build_circle_wire(
    plane: &SketchPlane,
    center_2d: [f64; 2],
    r: f64,
) -> Result<Wire, DomainError> {
    if !r.is_finite() || r <= CONFUSION_TOL {
        return Err(err("SketchCircle", "finite positive circle radius"));
    }
    let c = sketch_point_to_3d(plane, center_2d);
    let n = plane.normal();
    let x = plane.recipe().x_axis;
    let dir_n =
        Direction3::new(n[0], n[1], n[2]).map_err(|e| err("CircleNormal", &e.to_string()))?;
    let dir_x =
        Direction3::new(x[0], x[1], x[2]).map_err(|e| err("CircleXAxis", &e.to_string()))?;
    let axis = Axis2::with_x_direction(Point3::new(c[0], c[1], c[2]), dir_n, dir_x)
        .map_err(|e| err("CircleAxis", &e.to_string()))?;
    let circle = Circle3::new(axis, r).map_err(|e| err("Circle3", &e.to_string()))?;
    let edge = BRepBuilderAPIMakeEdge::from_circ(circle)
        .and_then(|m| m.edge())
        .map_err(|e| err("MakeCircleEdge", &e.to_string()))?;
    BRepBuilderAPIMakeWire::from_edge(&edge)
        .and_then(|m| m.wire())
        .map_err(|e| err("MakeCircleWire", &e.to_string()))
}

fn build_polygon_wire(pts: &[[f64; 3]]) -> Result<Wire, DomainError> {
    if pts.len() < 3 {
        return Err(err("SketchProfile", "closed loop of at least 3 vertices"));
    }
    let mut maker = BRepBuilderAPIMakeWire::new();
    for i in 0..pts.len() {
        let edge = make_segment_edge(pts[i], pts[(i + 1) % pts.len()])?;
        maker
            .add_edge(&edge)
            .map_err(|e| err("AddPolylineEdge", &e.to_string()))?;
    }
    maker
        .wire()
        .map_err(|e| err("MakePolygonWire", &e.to_string()))
}

fn make_segment_edge(a: [f64; 3], b: [f64; 3]) -> Result<Edge, DomainError> {
    if Vec3::dist(a, b) <= CONFUSION_TOL {
        return Err(err("WireEdge", "non-degenerate edge endpoints"));
    }
    BRepBuilderAPIMakeEdge::from_points(
        Point3::new(a[0], a[1], a[2]),
        Point3::new(b[0], b[1], b[2]),
    )
    .and_then(|m| m.edge())
    .map_err(|e| err("BRepBuilderAPIMakeEdge", &e.to_string()))
}

fn extract_closed_polygon_3d(
    sketch: &Sketch2D,
    plane: &SketchPlane,
) -> Result<Vec<[f64; 3]>, DomainError> {
    let adj = build_line_adjacency(sketch);
    let Some(&start) = adj.keys().next() else {
        return Err(err(
            "SketchProfile",
            "closed non-construction loop of lines or circle",
        ));
    };
    let chain = trace_closed_chain(&adj, start)?;
    let pos_map: BTreeMap<u64, [f64; 2]> = sketch
        .points()
        .iter()
        .map(|p| (p.id.0, p.position))
        .collect();
    let mut pts = Vec::with_capacity(chain.len());
    for pid in chain {
        let &pos = pos_map
            .get(&pid)
            .ok_or_else(|| err("SketchPoint", "existing sketch vertex"))?;
        pts.push(sketch_point_to_3d(plane, pos));
    }
    Ok(pts)
}

fn build_line_adjacency(sketch: &Sketch2D) -> BTreeMap<u64, Vec<u64>> {
    let mut adj: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for line in sketch.lines() {
        if sketch.is_construction(line.id).unwrap_or(false) {
            continue;
        }
        let (a, b) = (line.endpoints[0].0, line.endpoints[1].0);
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }
    adj
}

fn trace_closed_chain(adj: &BTreeMap<u64, Vec<u64>>, start: u64) -> Result<Vec<u64>, DomainError> {
    let mut visited = BTreeSet::new();
    let mut order = vec![start];
    visited.insert(start);
    let mut curr = start;
    loop {
        let next = adj
            .get(&curr)
            .and_then(|nbrs| nbrs.iter().find(|n| !visited.contains(*n)).copied());
        match next {
            Some(n) => {
                visited.insert(n);
                order.push(n);
                curr = n;
            }
            None => break,
        }
    }
    let closes = order.len() >= 3 && adj.get(&curr).is_some_and(|n| n.contains(&start));
    if !closes {
        return Err(err("SketchProfile", "closed loop of at least 3 segments"));
    }
    Ok(order)
}

/// Apply a Martensite solid Boolean (`Join`, `Cut`, `Intersect`) to `base` and `tool`.
pub(crate) fn apply_solid_boolean(
    base: &Shape,
    tool: &Shape,
    op: BooleanOp,
) -> Result<Shape, DomainError> {
    let kind = match op {
        BooleanOp::NewBody => return Ok(tool.clone()),
        BooleanOp::Join => Operation::Fuse,
        BooleanOp::Cut => Operation::Cut,
        BooleanOp::Intersect => Operation::Common,
    };
    let mut args = List::default();
    args.append(base.clone());
    let mut tools = List::default();
    tools.append(tool.clone());
    let mut boolean = BRepAlgoAPIBooleanOperation::new();
    boolean.set_arguments(&args);
    boolean.set_tools(&tools);
    boolean.set_operation(kind);
    boolean
        .build()
        .map_err(|e| err("BRepAlgoAPI", &e.to_string()))?;
    let shape = boolean.shape().to_owned();
    super::checked_shape::require_geometry(&shape, "boolean")
        .map_err(|e| err("BooleanValidation", &e.to_string()))?;
    Ok(shape)
}

/// Compute exact 3D axis-aligned bounding box `[min, max]` of a Martensite `Shape`.
pub(crate) fn shape_bounding_box(shape: &Shape) -> Result<[[f64; 3]; 2], DomainError> {
    let mut bnd = BoundingBox3::default();
    BRepBndLib::add(shape, &mut bnd, false).map_err(|e| err("BRepBndLib", &e.to_string()))?;
    let [xmin, ymin, zmin, xmax, ymax, zmax] =
        bnd.get().map_err(|e| err("BoundingBox3", &e.to_string()))?;
    Ok([[xmin, ymin, zmin], [xmax, ymax, zmax]])
}

/// Normalize a 3D vector, returning an error if near-zero or non-finite.
pub(crate) fn unit_vec3(v: [f64; 3], label: &str) -> Result<[f64; 3], DomainError> {
    if v.iter().any(|c| !c.is_finite()) {
        return Err(err(label, "finite 3D direction"));
    }
    let len = Vec3::norm(v);
    if len <= DIRECTION_TOL.max(SINGULARITY_TOL) {
        return Err(err(label, "non-zero 3D direction"));
    }
    Ok(Vec3::scale(v, 1.0 / len))
}

fn err(subject: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
