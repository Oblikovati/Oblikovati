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
    brep::BRepTool,
    topexp,
    topods::{Edge, Shape, edge, face},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::{ncollection::List, standard::Failure};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum, State};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::{
    gp::{Axis2, Circle3, Direction3, Ellipse3, Plane3, Point2, Point3},
    poly::mesh_purpose,
};
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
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
/// One picked bounded region with centroidal second moments `[ixx, iyy, ixy]` and 2D fill triangles.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchRegionPick {
    pub measure: SketchRegionMeasure,
    pub inertia: [f64; 3],
    pub triangles: Vec<[[f64; 2]; 3]>,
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

/// The smallest bounded region holding `point`, if any; open curves bound nothing.
/// Example: `sketch_region_at(&sketch, [1., 1.])?.map(|region| region.area)`.
pub fn sketch_region_at(
    sketch: &Sketch2D,
    point: [f64; 2],
) -> Result<Option<SketchRegionMeasure>, SketchRegionFailure> {
    sketch_region_near(sketch, point, 0.0)
}
/// Like `sketch_region_at`, also matching a closed region whose boundary lies within `boundary_tolerance`.
pub fn sketch_region_near(
    sketch: &Sketch2D,
    point: [f64; 2],
    boundary_tolerance: f64,
) -> Result<Option<SketchRegionMeasure>, SketchRegionFailure> {
    Ok(
        sketch_region_pick_near_excluding(sketch, point, boundary_tolerance, &[])?
            .map(|pick| pick.measure),
    )
}
/// Pick the smallest bounded region holding or near `point`, excluding `excluded` curve IDs.
pub fn sketch_region_pick_near_excluding(
    sketch: &Sketch2D,
    point: [f64; 2],
    boundary_tolerance: f64,
    excluded: &[SketchEntityId],
) -> Result<Option<SketchRegionPick>, SketchRegionFailure> {
    let mut found: Option<SketchRegionPick> = None;
    for area in bounded_faces(sketch, excluded).unwrap_or_default() {
        let holds = if boundary_tolerance > 0.0 {
            region_holds_or_near(&area, point, boundary_tolerance)?
        } else {
            region_holds(&area, point)?
        };
        if !holds {
            continue;
        }
        let pick = pick_region(&area)?;
        if found
            .as_ref()
            .is_none_or(|best| pick.measure.area < best.measure.area)
        {
            found = Some(pick);
        }
    }
    if let Some(spline_pick) =
        spline::closed_spline_region_pick_at(sketch, point, boundary_tolerance, excluded)?
        && found
            .as_ref()
            .is_none_or(|best| spline_pick.measure.area < best.measure.area)
    {
        found = Some(spline_pick);
    }
    Ok(found)
}
fn bounded_faces(
    sketch: &Sketch2D,
    excluded: &[SketchEntityId],
) -> Result<Vec<Shape>, SketchRegionFailure> {
    let sources = profile_edges(sketch, excluded)?;
    if sources.is_empty() {
        return Ok(Vec::new());
    }
    let split = split_edges(&sources)?;
    let plane = BRepBuilderAPIMakeFace::from_plane(Plane3::default())?.face()?;
    let mut builder = BuilderFace::new();
    builder.set_face(&plane);
    builder.set_shapes(&oriented_edges(&split, &plane)?);
    builder.perform()?;
    if builder.options().has_errors() {
        return Err(SketchRegionFailure(format!(
            "{} profile edges: expected the face builder to complete",
            sources.len()
        )));
    }
    let mut bounded = Vec::new();
    for shape in builder.areas().iter() {
        let classifier = BRepTopAdaptorFClass2d::new(&face(shape)?, CLASSIFICATION_TOLERANCE)?;
        if classifier.perform_infinite_point()? == State::Out {
            bounded.push(shape.clone());
        }
    }
    Ok(bounded)
}
/// Curves meeting at a point split there, so a divided loop yields each of its parts.
fn split_edges(sources: &[Edge]) -> Result<IndexedMapOfShape, SketchRegionFailure> {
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
    let mut split = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(fuse.shape(), ShapeEnum::Edge, &mut split)?;
    Ok(split)
}
fn oriented_edges(
    split: &IndexedMapOfShape,
    plane: &martensite_tkbrep::topods::Face,
) -> Result<List<Shape>, SketchRegionFailure> {
    let mut inputs = List::default();
    for index in 1..=split.extent() {
        let segment = edge(split.find_key(index)?)?;
        brep_lib::build_pcurve_for_edge_on_plane(&segment, plane)?;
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
    tolerance: f64,
) -> Result<bool, SketchRegionFailure> {
    let classifier =
        BRepTopAdaptorFClass2d::new(&face(area)?, tolerance.max(CLASSIFICATION_TOLERANCE))?;
    let state = classifier.perform(Point2::new(point[0], point[1]), false)?;
    if matches!(state, State::In | State::On) {
        return Ok(true);
    }
    for offset in [
        [tolerance, 0.0],
        [-tolerance, 0.0],
        [0.0, tolerance],
        [0.0, -tolerance],
    ] {
        if classifier.perform(
            Point2::new(point[0] + offset[0], point[1] + offset[1]),
            false,
        )? == State::In
        {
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
    let triangles = planar_face_triangles(area)?;
    Ok(SketchRegionPick {
        measure: SketchRegionMeasure {
            area: surface.mass(),
            perimeter: boundary.mass(),
            centroid: [center.x(), center.y()],
        },
        inertia: [ixx, iyy, ixy],
        triangles,
    })
}

fn planar_face_triangles(area: &Shape) -> Result<Vec<[[f64; 2]; 3]>, SketchRegionFailure> {
    let mesher = BRepMeshIncrementalMesh::with_shape(area, 0.05, false, 0.25, false)?;
    if !mesher.is_done() || mesher.get_status_flags() != 0 {
        return Err(SketchRegionFailure(
            "region face: kernel meshing failed".into(),
        ));
    }
    let (handle, loc) = BRepTool::triangulation(&face(area)?, mesh_purpose::NONE)?;
    let tri = handle
        .get()
        .ok_or_else(|| SketchRegionFailure("region face: expected planar triangulation".into()))?;
    let transform = loc.transformation();
    let mut out = Vec::with_capacity(tri.nb_triangles() as usize);
    for idx in 1..=tri.nb_triangles() {
        let (i1, i2, i3) = tri.triangle(idx)?.get();
        let p = |i| tri.node(i).map(|n| n.transformed(transform));
        let (p1, p2, p3) = (p(i1)?, p(i2)?, p(i3)?);
        out.push([[p1.x(), p1.y()], [p2.x(), p2.y()], [p3.x(), p3.y()]]);
    }
    Ok(out)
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
    let measure = measure_sketch_curve(sketch, entity)?;
    let ends = measure.endpoints;
    match (&definition.geometry, ends) {
        (PlanarGeometry::Line { .. }, Some([first, last])) => {
            edges.push(
                BRepBuilderAPIMakeEdge::from_points(model_point(first), model_point(last))?
                    .edge()?,
            );
        }
        (PlanarGeometry::Circle { frame, radius }, Some([first, last])) => {
            let circle = Circle3::new(axis(frame.center)?, *radius)?;
            // The kernel's circle runs counterclockwise; a clockwise arc swaps its ends.
            let edge = if frame.counterclockwise {
                BRepBuilderAPIMakeEdge::from_circ_points(
                    circle,
                    model_point(first),
                    model_point(last),
                )?
                .edge()?
            } else {
                BRepBuilderAPIMakeEdge::from_circ_points(
                    circle,
                    model_point(last),
                    model_point(first),
                )?
                .edge()?
            };
            edges.push(edge);
        }
        (PlanarGeometry::Circle { frame, radius }, None) => {
            let circle = Circle3::new(axis(frame.center)?, *radius)?;
            let p0 = model_point([frame.center[0] + radius, frame.center[1]]);
            let p1 = model_point([frame.center[0] - radius, frame.center[1]]);
            edges.push(BRepBuilderAPIMakeEdge::from_circ_points(circle, p0, p1)?.edge()?);
            edges.push(BRepBuilderAPIMakeEdge::from_circ_points(circle, p1, p0)?.edge()?);
        }
        (PlanarGeometry::Ellipse { frame, radii }, None) => {
            let axes = Axis2::with_x_direction(
                model_point(frame.center),
                Direction3::new(0., 0., 1.)?,
                Direction3::new(frame.axis[0], frame.axis[1], 0.)?,
            )?;
            edges.push(
                BRepBuilderAPIMakeEdge::from_elips(Ellipse3::new(axes, radii[0], radii[1])?)?
                    .edge()?,
            );
        }
        (geometry, _) => {
            return Err(SketchRegionFailure(format!(
                "sketch curve {entity:?} {geometry:?}: expected a line, circle, arc or ellipse"
            )));
        }
    }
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
