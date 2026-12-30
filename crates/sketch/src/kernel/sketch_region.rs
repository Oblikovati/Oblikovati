// SPDX-License-Identifier: GPL-2.0-only
//! Bounded regions of a sketch's profile curves, from the kernel's general fuse and face builder.
#[path = "sketch_region_spline.rs"]
mod spline;
use crate::kernel::planar_curve::{
    PlanarGeometry,
    sketch::{SketchCurveFailure, measure_sketch_curve, resolve_sketch_curve},
};
use crate::sketch::{Sketch2D, SketchEntityId};
use martensite_tkbo::{bop_algo::BuilderFace, brep_algo_api::BRepAlgoAPIBuilderAlgo};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    topexp,
    topods::{Edge, Shape, edge, face},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::{ncollection::List, standard::Failure};
use martensite_tkg3d::{
    adaptor3d::Adaptor3dCurve,
    top_abs::{Orientation, ShapeEnum, State},
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Ellipse3, Plane3, Point2, Point3};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace},
    brep_gprop::BRepGProp,
    brep_lib,
    brep_top_adaptor::BRepTopAdaptorFClass2d,
};
use std::fmt;

/// What one bounded region measures, in the sketch's own coordinates and working units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchRegionMeasure {
    pub area: f64,
    pub perimeter: f64,
    pub centroid: [f64; 2],
}
/// One picked bounded region with centroidal second moments `[ixx, iyy, ixy]`.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchRegionPick {
    pub measure: SketchRegionMeasure,
    pub inertia: [f64; 3],
    /// The outer and the inner borders as short lines, for the shade in the window.
    pub outline: Vec<[[f64; 2]; 2]>,
}
/// A region could not be built; the text names the input and what was expected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchRegionFailure(String);
impl fmt::Display for SketchRegionFailure {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(&self.0)
    }
}
impl std::error::Error for SketchRegionFailure {}
impl From<Failure> for SketchRegionFailure {
    fn from(cause: Failure) -> Self {
        Self(format!("sketch region kernel operation: {cause}"))
    }
}
impl From<SketchCurveFailure> for SketchRegionFailure {
    fn from(cause: SketchCurveFailure) -> Self {
        Self(format!("sketch region curve: {cause}"))
    }
}
/// tol:native classification and pcurve accuracy, in working lengths.
const CLASSIFICATION_TOLERANCE: f64 = 1e-9;
/// The number of lines for each edge of an outline. The outline is only for the shade.
const OUTLINE_LINES: usize = 64;

/// Pick the smallest bounded region holding or near `point`, excluding `excluded` curve IDs.
pub fn sketch_region_pick_near_excluding(
    sketch: &Sketch2D,
    point: [f64; 2],
    boundary_tolerance: f64,
    excluded: &[SketchEntityId],
) -> Result<Option<SketchRegionPick>, SketchRegionFailure> {
    let mut found = None;
    for area in bounded_faces(sketch, excluded).unwrap_or_default() {
        if area_contains_point(&area, point, boundary_tolerance)? {
            keep_smaller_region(&mut found, pick_region(&area)?);
        }
    }
    if let Some(pick) =
        spline::closed_spline_region_pick_at(sketch, point, boundary_tolerance, excluded)?
    {
        keep_smaller_region(&mut found, pick);
    }
    Ok(found)
}

fn area_contains_point(
    area: &Shape,
    point: [f64; 2],
    boundary_tolerance: f64,
) -> Result<bool, SketchRegionFailure> {
    if boundary_tolerance > 0.0 {
        region_holds_or_near(area, point, boundary_tolerance)
    } else {
        region_holds(area, point)
    }
}

fn keep_smaller_region(best: &mut Option<SketchRegionPick>, candidate: SketchRegionPick) {
    if best
        .as_ref()
        .is_none_or(|b| candidate.measure.area < b.measure.area)
    {
        *best = Some(candidate);
    }
}

fn bounded_faces(
    sketch: &Sketch2D,
    excluded: &[SketchEntityId],
) -> Result<Vec<Shape>, SketchRegionFailure> {
    let sources = profile_edges(sketch, excluded)?;
    if sources.is_empty() {
        return Ok(Vec::new());
    }
    let builder = build_planar_faces(&sources)?;
    collect_bounded_areas(builder.areas())
}

fn build_planar_faces(sources: &[Edge]) -> Result<BuilderFace, SketchRegionFailure> {
    let plane = BRepBuilderAPIMakeFace::from_plane(Plane3::default())?.face()?;
    let mut builder = BuilderFace::new();
    builder.set_face(&plane);
    let closed = prune_dangling_edges(&split_edges(sources)?)?;
    builder.set_shapes(&oriented_edges(&closed, &plane)?);
    builder.perform()?;
    if builder.options().has_errors() {
        return Err(SketchRegionFailure(format!(
            "{} profile edges: expected the face builder to complete",
            sources.len()
        )));
    }
    Ok(builder)
}

fn collect_bounded_areas(
    areas: &martensite_tkernel::ncollection::List<Shape>,
) -> Result<Vec<Shape>, SketchRegionFailure> {
    let mut bounded = Vec::new();
    for shape in areas.iter() {
        let classifier = BRepTopAdaptorFClass2d::new(&face(shape)?, CLASSIFICATION_TOLERANCE)?;
        if classifier.perform_infinite_point()? == State::Out {
            bounded.push(shape.clone());
        }
    }
    Ok(bounded)
}
/// Curves meeting at a point split there, so a divided loop yields each of its parts.
fn split_edges(sources: &[Edge]) -> Result<Shape, SketchRegionFailure> {
    let mut arguments = List::default();
    for source in sources {
        arguments.append(source.clone().into_shape());
    }
    let mut fuse = BRepAlgoAPIBuilderAlgo::new();
    fuse.set_arguments(&arguments);
    fuse.set_non_destructive(true);
    fuse.build()?;
    if fuse.has_errors() {
        return Err(SketchRegionFailure(format!(
            "{} profile edges: expected the general fuse to complete",
            sources.len()
        )));
    }
    Ok(fuse.shape().clone())
}
/// Prune open/dangling split edges (2-core) so they never pollute closed-profile boundaries.
fn prune_dangling_edges(fused: &Shape) -> Result<Vec<Edge>, SketchRegionFailure> {
    let (mut split, mut vertices) = (IndexedMapOfShape::default(), IndexedMapOfShape::default());
    topexp::map_shapes_of_type(fused, ShapeEnum::Edge, &mut split)?;
    topexp::map_shapes_of_type(fused, ShapeEnum::Vertex, &mut vertices)?;
    let endpoints = edge_vertex_pairs(&split, &vertices)?;
    let kept = peel_open_edges(&endpoints, vertices.extent());
    let mut result = Vec::with_capacity(kept.len());
    for (index, keep) in kept.into_iter().enumerate() {
        if keep {
            result.push(edge(split.find_key(index + 1)?)?);
        }
    }
    Ok(result)
}
fn edge_vertex_pairs(
    split: &IndexedMapOfShape,
    vertices: &IndexedMapOfShape,
) -> Result<Vec<Option<[usize; 2]>>, SketchRegionFailure> {
    let mut pairs = Vec::with_capacity(split.extent());
    for index in 1..=split.extent() {
        pairs.push(edge_endpoints(split.find_key(index)?, vertices)?);
    }
    Ok(pairs)
}
fn edge_endpoints(
    edge_shape: &Shape,
    vertices: &IndexedMapOfShape,
) -> Result<Option<[usize; 2]>, SketchRegionFailure> {
    let mut ends = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(edge_shape, ShapeEnum::Vertex, &mut ends)?;
    if ends.extent() != 2 {
        return Ok(None);
    }
    let v0 = vertices.find_index(ends.find_key(1)?);
    let v1 = vertices.find_index(ends.find_key(2)?);
    Ok(Some([v0, v1]))
}
fn peel_open_edges(endpoints: &[Option<[usize; 2]>], vertex_count: usize) -> Vec<bool> {
    let mut degree = vec![0usize; vertex_count + 1];
    for pair in endpoints.iter().flatten() {
        degree[pair[0]] += 1;
        degree[pair[1]] += 1;
    }
    let mut active = vec![true; endpoints.len()];
    while peel_one_pass(endpoints, &mut degree, &mut active) {}
    active
}
fn peel_one_pass(
    endpoints: &[Option<[usize; 2]>],
    degree: &mut [usize],
    active: &mut [bool],
) -> bool {
    let mut removed = false;
    for (i, pair) in endpoints.iter().enumerate() {
        if let (true, Some([a, b])) = (active[i], pair)
            && (degree[*a] < 2 || degree[*b] < 2)
        {
            active[i] = false;
            degree[*a] = degree[*a].saturating_sub(1);
            degree[*b] = degree[*b].saturating_sub(1);
            removed = true;
        }
    }
    removed
}
fn oriented_edges(
    closed: &[Edge],
    plane: &martensite_tkbrep::topods::Face,
) -> Result<List<Shape>, SketchRegionFailure> {
    let mut inputs = List::default();
    for segment in closed {
        brep_lib::build_pcurve_for_edge_on_plane(segment, plane)?;
        inputs.append(segment.oriented(Orientation::Forward));
        inputs.append(segment.oriented(Orientation::Reversed));
    }
    Ok(inputs)
}
fn region_holds(area: &Shape, point: [f64; 2]) -> Result<bool, SketchRegionFailure> {
    let classifier = BRepTopAdaptorFClass2d::new(&face(area)?, CLASSIFICATION_TOLERANCE)?;
    Ok(classifier.perform(Point2::new(point[0], point[1]), false)? == State::In)
}
fn region_holds_or_near(
    area: &Shape,
    point: [f64; 2],
    tol: f64,
) -> Result<bool, SketchRegionFailure> {
    let cls = BRepTopAdaptorFClass2d::new(&face(area)?, tol.max(CLASSIFICATION_TOLERANCE))?;
    if matches!(
        cls.perform(Point2::new(point[0], point[1]), false)?,
        State::In | State::On
    ) {
        return Ok(true);
    }
    for [dx, dy] in [[tol, 0.0], [-tol, 0.0], [0.0, tol], [0.0, -tol]] {
        if cls.perform(Point2::new(point[0] + dx, point[1] + dy), false)? == State::In {
            return Ok(true);
        }
    }
    Ok(false)
}
fn pick_region(area: &Shape) -> Result<SketchRegionPick, SketchRegionFailure> {
    let mut surface = GProps::default();
    BRepGProp::surface_properties(area, &mut surface, false, false)?;
    let mut boundary = GProps::default();
    BRepGProp::linear_properties(area, &mut boundary, false, false)?;
    let center = surface.centre_of_mass();
    let matrix = surface.matrix_of_inertia();
    let ixx = matrix.value(1, 1)?;
    let iyy = matrix.value(2, 2)?;
    let ixy = -matrix.value(1, 2)?;
    Ok(SketchRegionPick {
        measure: SketchRegionMeasure {
            area: surface.mass(),
            perimeter: boundary.mass(),
            centroid: [center.x(), center.y()],
        },
        inertia: [ixx, iyy, ixy],
        outline: outline_of(area)?,
    })
}
fn outline_of(area: &Shape) -> Result<Vec<[[f64; 2]; 2]>, SketchRegionFailure> {
    let mut edges = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(area, ShapeEnum::Edge, &mut edges)?;
    let mut lines = Vec::new();
    for index in 1..=edges.extent() {
        let curve = BRepAdaptorCurve::with_edge(&edge(edges.find_key(index)?)?)?;
        let (first, last) = (curve.first_parameter()?, curve.last_parameter()?);
        let mut points = Vec::with_capacity(OUTLINE_LINES + 1);
        for step in 0..=OUTLINE_LINES {
            let at = curve.value(first + (last - first) * step as f64 / OUTLINE_LINES as f64)?;
            points.push([at.x(), at.y()]);
        }
        lines.extend(points.array_windows().copied());
    }
    Ok(lines)
}
fn profile_edges(
    sketch: &Sketch2D,
    excluded: &[SketchEntityId],
) -> Result<Vec<Edge>, SketchRegionFailure> {
    let mut edges = Vec::new();
    for entity in sketch
        .region_curve_ids()
        .into_iter()
        .filter(|entity| !excluded.contains(entity))
        .filter(|&entity| sketch.spline(entity).is_err() && sketch.offset_spline(entity).is_err())
    {
        append_profile_edges(sketch, entity, &mut edges)?;
    }
    Ok(edges)
}
fn append_profile_edges(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    edges: &mut Vec<Edge>,
) -> Result<(), SketchRegionFailure> {
    let definition = resolve_sketch_curve(sketch, entity)?;
    let ends = measure_sketch_curve(sketch, entity)?.endpoints;
    append_resolved_profile_edges(entity, &definition.geometry, ends, edges)
}

fn append_resolved_profile_edges(
    entity: SketchEntityId,
    geometry: &PlanarGeometry,
    ends: Option<[[f64; 2]; 2]>,
    edges: &mut Vec<Edge>,
) -> Result<(), SketchRegionFailure> {
    match (geometry, ends) {
        (PlanarGeometry::Line { .. }, Some(ends)) => append_line_edge(ends, edges),
        (PlanarGeometry::Circle { frame, radius }, Some(ends)) => {
            append_arc_edge(frame.center, *radius, frame.counterclockwise, ends, edges)
        }
        (PlanarGeometry::Circle { frame, radius }, None) => {
            append_circle_edges(frame.center, *radius, edges)
        }
        (PlanarGeometry::Ellipse { frame, radii }, None) => {
            append_ellipse_edge(frame.center, frame.axis, *radii, edges)
        }
        (geom, _) => Err(unsupported_profile_curve(entity, geom)),
    }
}

fn unsupported_profile_curve(entity: SketchEntityId, geom: &PlanarGeometry) -> SketchRegionFailure {
    SketchRegionFailure(format!(
        "sketch curve {entity:?} {geom:?}: expected a line, circle, arc or ellipse"
    ))
}

fn append_line_edge(
    [first, last]: [[f64; 2]; 2],
    edges: &mut Vec<Edge>,
) -> Result<(), SketchRegionFailure> {
    edges.push(BRepBuilderAPIMakeEdge::from_points(model_point(first), model_point(last))?.edge()?);
    Ok(())
}

fn append_arc_edge(
    center: [f64; 2],
    radius: f64,
    ccw: bool,
    [first, last]: [[f64; 2]; 2],
    edges: &mut Vec<Edge>,
) -> Result<(), SketchRegionFailure> {
    let circle = Circle3::new(axis(center)?, radius)?;
    // The kernel's circle runs counterclockwise; a clockwise arc swaps its ends.
    let (p0, p1) = if ccw { (first, last) } else { (last, first) };
    edges.push(
        BRepBuilderAPIMakeEdge::from_circ_points(circle, model_point(p0), model_point(p1))?
            .edge()?,
    );
    Ok(())
}

fn append_circle_edges(
    center: [f64; 2],
    radius: f64,
    edges: &mut Vec<Edge>,
) -> Result<(), SketchRegionFailure> {
    let circle = Circle3::new(axis(center)?, radius)?;
    let p0 = model_point([center[0] + radius, center[1]]);
    let p1 = model_point([center[0] - radius, center[1]]);
    edges.push(BRepBuilderAPIMakeEdge::from_circ_points(circle, p0, p1)?.edge()?);
    edges.push(BRepBuilderAPIMakeEdge::from_circ_points(circle, p1, p0)?.edge()?);
    Ok(())
}

fn append_ellipse_edge(
    center: [f64; 2],
    major_axis: [f64; 2],
    radii: [f64; 2],
    edges: &mut Vec<Edge>,
) -> Result<(), SketchRegionFailure> {
    let axes = Axis2::with_x_direction(
        model_point(center),
        Direction3::new(0., 0., 1.)?,
        Direction3::new(major_axis[0], major_axis[1], 0.)?,
    )?;
    edges.push(
        BRepBuilderAPIMakeEdge::from_elips(Ellipse3::new(axes, radii[0], radii[1])?)?.edge()?,
    );
    Ok(())
}
fn axis(center: [f64; 2]) -> Result<Axis2, Failure> {
    Axis2::new(model_point(center), Direction3::new(0., 0., 1.)?)
}
fn model_point(point: [f64; 2]) -> Point3 {
    Point3::new(point[0], point[1], 0.)
}

#[cfg(test)]
#[path = "sketch_region_tests.rs"]
mod tests;
