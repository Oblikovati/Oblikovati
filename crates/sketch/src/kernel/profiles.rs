// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite bounded-region profile extraction (`BuilderFace` + `BRepGProp`).

use crate::{
    error::SketchError,
    sketch2d::{Sketch2D, SketchEntity},
};
use martensite_tkbo::{bop_algo::BuilderFace, brep_algo_api::BRepAlgoAPIBuilderAlgo};
use martensite_tkbrep::{
    topexp,
    topods::{Edge, Face, Shape, edge, face},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum, State};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Plane3, Point2, Point3};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace},
    brep_gprop::BRepGProp,
    brep_lib,
    brep_top_adaptor::BRepTopAdaptorFClass2d,
};

/// Classification tolerance for planar face membership checks in working units.
const PROFILE_CLASSIFICATION_TOLERANCE: f64 = 1e-9; // tol:native

/// One bounded 2D profile region extracted by Martensite from a [`Sketch2D`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolvedSketchProfile {
    pub area: f64,
    pub perimeter: f64,
    pub centroid: [f64; 2],
}

pub(super) fn extract_profiles(sketch: &Sketch2D) -> Result<Vec<SolvedSketchProfile>, SketchError> {
    let edges = collect_profile_edges(sketch)?;
    if edges.is_empty() {
        return Ok(Vec::new());
    }
    let split = split_profile_edges(&edges)?;
    build_bounded_areas(&split)?
        .iter()
        .map(measure_face_area)
        .collect()
}

pub(super) fn pick_profile_at(
    sketch: &Sketch2D,
    point: [f64; 2],
) -> Result<Option<SolvedSketchProfile>, SketchError> {
    let edges = collect_profile_edges(sketch)?;
    if edges.is_empty() {
        return Ok(None);
    }
    let areas = build_bounded_areas(&split_profile_edges(&edges)?)?;
    smallest_containing(&areas, point)
}

fn smallest_containing(
    areas: &[Shape],
    point: [f64; 2],
) -> Result<Option<SolvedSketchProfile>, SketchError> {
    let mut smallest: Option<SolvedSketchProfile> = None;
    for area in areas {
        if face_contains(area, point)? {
            let measured = measure_face_area(area)?;
            if smallest.as_ref().is_none_or(|cur| measured.area < cur.area) {
                smallest = Some(measured);
            }
        }
    }
    Ok(smallest)
}

fn collect_profile_edges(sketch: &Sketch2D) -> Result<Vec<Edge>, SketchError> {
    let mut edges = Vec::new();
    for entity in sketch.entities() {
        if !entity.is_construction()
            && let Some(edge) = build_entity_edge(sketch, entity)?
        {
            edges.push(edge);
        }
    }
    Ok(edges)
}

fn build_entity_edge(
    sketch: &Sketch2D,
    entity: &SketchEntity,
) -> Result<Option<Edge>, SketchError> {
    match entity {
        SketchEntity::Line { start, end, .. } => Ok(Some(line_edge(sketch, *start, *end)?)),
        SketchEntity::Circle { center, radius, .. } => {
            Ok(Some(circle_edge(sketch, *center, *radius)?))
        }
        _ => Ok(None),
    }
}

fn line_edge(sketch: &Sketch2D, start: u64, end: u64) -> Result<Edge, SketchError> {
    let a = require_point(sketch, start)?;
    let b = require_point(sketch, end)?;
    BRepBuilderAPIMakeEdge::from_points(Point3::new(a[0], a[1], 0.0), Point3::new(b[0], b[1], 0.0))
        .map_err(|err| kernel_err("line edge", err))?
        .edge()
        .map_err(|err| kernel_err("line edge result", err))
}

fn circle_edge(sketch: &Sketch2D, center: u64, radius: f64) -> Result<Edge, SketchError> {
    let c = require_point(sketch, center)?;
    let frame = Axis2::new(
        Point3::new(c[0], c[1], 0.0),
        Direction3::new(0.0, 0.0, 1.0).unwrap(),
    )
    .map_err(|err| kernel_err("circle axis", err))?;
    let circle = Circle3::new(frame, radius).map_err(|err| kernel_err("circle3", err))?;
    BRepBuilderAPIMakeEdge::from_circ(circle)
        .map_err(|err| kernel_err("circle edge", err))?
        .edge()
        .map_err(|err| kernel_err("circle edge result", err))
}

fn split_profile_edges(sources: &[Edge]) -> Result<IndexedMapOfShape, SketchError> {
    let mut arguments = List::default();
    for source in sources {
        arguments.append(source.clone().into_shape());
    }
    let mut fuse = BRepAlgoAPIBuilderAlgo::new();
    fuse.set_arguments(&arguments);
    fuse.set_non_destructive(true);
    fuse.build()
        .map_err(|err| kernel_err("profile fuse", err))?;
    if fuse.has_errors() {
        return Err(SketchError::Kernel("profile fuse reported errors".into()));
    }
    let mut split = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(fuse.shape(), ShapeEnum::Edge, &mut split)
        .map_err(|err| kernel_err("map split edges", err))?;
    Ok(split)
}

fn build_bounded_areas(split: &IndexedMapOfShape) -> Result<Vec<Shape>, SketchError> {
    let plane = BRepBuilderAPIMakeFace::from_plane(Plane3::default())
        .map_err(|err| kernel_err("plane face", err))?
        .face()
        .map_err(|err| kernel_err("plane face result", err))?;
    let mut builder = BuilderFace::new();
    builder.set_face(&plane);
    builder.set_shapes(&oriented_edges(split, &plane)?);
    builder
        .perform()
        .map_err(|err| kernel_err("builder face", err))?;
    filter_bounded_areas(&builder)
}

fn filter_bounded_areas(builder: &BuilderFace) -> Result<Vec<Shape>, SketchError> {
    let mut bounded = Vec::new();
    for shape in builder.areas().iter() {
        let f = face(shape).map_err(|err| kernel_err("area face", err))?;
        let classifier = BRepTopAdaptorFClass2d::new(&f, PROFILE_CLASSIFICATION_TOLERANCE)
            .map_err(|err| kernel_err("face classifier", err))?;
        if classifier
            .perform_infinite_point()
            .map_err(|err| kernel_err("infinite classify", err))?
            == State::Out
        {
            bounded.push(shape.clone());
        }
    }
    Ok(bounded)
}

fn oriented_edges(split: &IndexedMapOfShape, plane: &Face) -> Result<List<Shape>, SketchError> {
    let mut inputs = List::default();
    for index in 1..=split.extent() {
        let raw = split
            .find_key(index)
            .map_err(|err| kernel_err("split edge key", err))?;
        let segment = edge(raw).map_err(|err| kernel_err("cast edge", err))?;
        brep_lib::build_pcurve_for_edge_on_plane(&segment, plane)
            .map_err(|err| kernel_err("pcurve build", err))?;
        inputs.append(segment.oriented(Orientation::Forward));
        inputs.append(segment.oriented(Orientation::Reversed));
    }
    Ok(inputs)
}

fn face_contains(area: &Shape, point: [f64; 2]) -> Result<bool, SketchError> {
    let f = face(area).map_err(|err| kernel_err("area face", err))?;
    let classifier = BRepTopAdaptorFClass2d::new(&f, PROFILE_CLASSIFICATION_TOLERANCE)
        .map_err(|err| kernel_err("face classifier", err))?;
    let state = classifier
        .perform(Point2::new(point[0], point[1]), false)
        .map_err(|err| kernel_err("point classify", err))?;
    Ok(matches!(state, State::In | State::On))
}

fn measure_face_area(area: &Shape) -> Result<SolvedSketchProfile, SketchError> {
    let mut surface = GProps::new();
    BRepGProp::surface_properties(area, &mut surface, false, false)
        .map_err(|err| kernel_err("surface properties", err))?;
    let mut linear = GProps::new();
    BRepGProp::linear_properties(area, &mut linear, false, false)
        .map_err(|err| kernel_err("linear properties", err))?;
    let center = surface.centre_of_mass();
    Ok(SolvedSketchProfile {
        area: surface.mass().abs(),
        perimeter: linear.mass().abs(),
        centroid: [center.x(), center.y()],
    })
}

fn require_point(sketch: &Sketch2D, point_id: u64) -> Result<[f64; 2], SketchError> {
    sketch
        .point_position(point_id)
        .ok_or_else(|| SketchError::InvalidReference(format!("unknown sketch point {point_id}")))
}

fn kernel_err(label: &str, err: impl std::fmt::Display) -> SketchError {
    SketchError::Kernel(format!("{label}: {err}"))
}
