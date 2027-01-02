// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::topods::{Edge, Face, Wire};
use martensite_tkmath::gp::{Axis2, Circle3, Direction3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon,
    BRepBuilderAPIMakeWire,
};
pub(crate) struct BuiltProfile {
    pub face: Face,
    pub edges: Vec<(u64, Edge)>,
}
pub(crate) fn build_profile(
    outer: &PrismProbeLoop,
    holes: &[PrismProbeLoop],
    plane: SketchPlane,
) -> Result<BuiltProfile, EvaluationFailure> {
    let (outer, mut edges) = build_loop(outer, plane)?;
    let mut maker = BRepBuilderAPIMakeFace::from_wire(&outer, true).map_err(|error| {
        Phase::Profile.native(
            Entity::Body,
            "prism outer face: expected planar construction".into(),
            error,
        )
    })?;
    append_profile_holes(&mut maker, holes, plane, &mut edges)?;
    let face = completed_profile_face(&maker)?;
    crate::kernel::checked_shape::require_geometry(&face, "prism profile")?;
    Ok(BuiltProfile { face, edges })
}
fn append_profile_holes(
    maker: &mut BRepBuilderAPIMakeFace,
    holes: &[PrismProbeLoop],
    plane: SketchPlane,
    edges: &mut Vec<(u64, Edge)>,
) -> Result<(), EvaluationFailure> {
    for hole in holes {
        append_profile_hole(maker, hole, plane, edges)?;
    }
    Ok(())
}

fn append_profile_hole(
    maker: &mut BRepBuilderAPIMakeFace,
    hole: &PrismProbeLoop,
    plane: SketchPlane,
    edges: &mut Vec<(u64, Edge)>,
) -> Result<(), EvaluationFailure> {
    let (wire, inner_edges) = build_loop(hole, plane)?;
    maker.add(&wire).map_err(|cause| {
        let keys = hole.edge_keys();
        let msg = format!("prism inner loop {keys:?}: expected accepted wire");
        Phase::Profile.native(Entity::Edges(keys), msg, cause)
    })?;
    edges.extend(inner_edges);
    Ok(())
}
fn completed_profile_face(maker: &BRepBuilderAPIMakeFace) -> Result<Face, EvaluationFailure> {
    maker.face().map_err(|cause| {
        Phase::Profile.native(
            Entity::Body,
            "prism profile: expected constructed face".into(),
            cause,
        )
    })
}
fn build_loop(
    profile: &PrismProbeLoop,
    plane: SketchPlane,
) -> Result<(Wire, Vec<(u64, Edge)>), EvaluationFailure> {
    match profile {
        PrismProbeLoop::Polygon {
            edge_keys,
            vertices,
        } => build_polygon_loop(edge_keys, vertices, plane),
        PrismProbeLoop::Circle {
            edge_key,
            center,
            radius,
        } => build_circle_loop(*edge_key, *center, *radius, plane),
    }
}
fn build_polygon_loop(
    edge_keys: &[u64],
    vertices: &[[f64; 2]],
    plane: SketchPlane,
) -> Result<(Wire, Vec<(u64, Edge)>), EvaluationFailure> {
    let mut maker = BRepBuilderAPIMakePolygon::new();
    let [x, y] = vertices[0];
    maker
        .add_point(placement::model_point(plane, [x, y], edge_keys[0])?)
        .map_err(|error| Phase::Profile.native(Entity::Edge(edge_keys[0]), String::new(), error))?;
    let mut edges = Vec::new();
    for (index, [x, y]) in vertices.iter().copied().enumerate().skip(1) {
        add_segment_point(&mut maker, [x, y], edge_keys[index - 1], plane)?;
        append_edge(&maker, edge_keys[index - 1], &mut edges)?;
    }
    close_profile_with_history(&mut maker, edge_keys, &mut edges)?;
    let wire = completed_polygon_wire(&maker, edge_keys)?;
    Ok((wire, edges))
}
fn build_circle_loop(
    edge_key: u64,
    center: [f64; 2],
    radius: f64,
    plane: SketchPlane,
) -> Result<(Wire, Vec<(u64, Edge)>), EvaluationFailure> {
    let circle = build_native_circle(edge_key, center, radius, plane)?;
    let edge = BRepBuilderAPIMakeEdge::from_circ(circle)
        .map_err(|c| circle_err(edge_key, "expected exact native edge", c))?
        .edge()
        .map_err(|c| circle_err(edge_key, "expected completed native edge", c))?;
    let wire = BRepBuilderAPIMakeWire::from_edge(&edge)
        .map_err(|c| circle_err(edge_key, "expected closed native wire", c))?
        .wire()
        .map_err(|c| circle_err(edge_key, "expected completed native wire", c))?;
    Ok((wire, vec![(edge_key, edge)]))
}

fn build_native_circle(
    edge_key: u64,
    center: [f64; 2],
    radius: f64,
    plane: SketchPlane,
) -> Result<Circle3, EvaluationFailure> {
    let origin = placement::model_point(plane, center, edge_key)?;
    let normal = plane.normal();
    let dir = Direction3::new(normal[0], normal[1], normal[2])
        .map_err(|c| circle_err(edge_key, "expected usable sketch-plane normal", c))?;
    let axis = Axis2::new(origin, dir)
        .map_err(|c| circle_err(edge_key, "expected usable local frame", c))?;
    Circle3::new(axis, radius).map_err(|c| {
        let msg = format!("prism circle radius {radius:?}: expected positive radius");
        Phase::Profile.native(Entity::Edge(edge_key), msg, c)
    })
}

fn circle_err(
    edge_key: u64,
    expected: &str,
    cause: martensite_tkernel::standard::Failure,
) -> EvaluationFailure {
    Phase::Profile.native(
        Entity::Edge(edge_key),
        format!("prism circle: {expected}"),
        cause,
    )
}
fn close_profile_with_history(
    maker: &mut BRepBuilderAPIMakePolygon,
    edge_keys: &[u64],
    edges: &mut Vec<(u64, Edge)>,
) -> Result<(), EvaluationFailure> {
    close_loop(maker, edge_keys)?;
    append_edge(maker, *edge_keys.last().expect("validated keys"), edges)
}
fn add_segment_point(
    maker: &mut BRepBuilderAPIMakePolygon,
    point: [f64; 2],
    key: u64,
    plane: SketchPlane,
) -> Result<(), EvaluationFailure> {
    maker
        .add_point(placement::model_point(plane, point, key)?)
        .map_err(|error| {
            Phase::Profile.native(
                Entity::Edge(key),
                format!("prism edge {key}, point {point:?}: expected connected point"),
                error,
            )
        })
}
fn close_loop(
    maker: &mut BRepBuilderAPIMakePolygon,
    edge_keys: &[u64],
) -> Result<(), EvaluationFailure> {
    maker.close().map_err(|error| {
        Phase::Profile.native(
            Entity::Edges(edge_keys.to_vec()),
            format!("prism loop {edge_keys:?}: expected closed wire"),
            error,
        )
    })
}
fn completed_polygon_wire(
    maker: &BRepBuilderAPIMakePolygon,
    edge_keys: &[u64],
) -> Result<Wire, EvaluationFailure> {
    maker.wire().map_err(|error| {
        Phase::Profile.native(
            Entity::Edges(edge_keys.to_vec()),
            format!("prism loop {:?}: expected completed wire", edge_keys),
            error,
        )
    })
}
fn append_edge(
    maker: &BRepBuilderAPIMakePolygon,
    key: u64,
    edges: &mut Vec<(u64, Edge)>,
) -> Result<(), EvaluationFailure> {
    if !maker.added() || maker.edge().is_null() {
        return Err(Phase::Profile.refused(
            Kind::InvalidGeometry,
            Entity::Edge(key),
            format!(
            "prism edge {key}: expected a distinct constructed segment; kernel collapsed the input"
        ),
        ));
    }
    edges.push((key, maker.edge().clone()));
    Ok(())
}
