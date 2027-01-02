// SPDX-License-Identifier: GPL-2.0-only
//! Planar edge arrangement and bounded face extraction for intersecting sketch profiles.
use super::*;
use crate::{
    feature::non_parametric_base::{BsplineCurveModel, BsplinePoint3},
    kernel::transient_brep::build_nurbs_edge,
};
use martensite_tkbo::{
    bop_algo::BuilderFace,
    brep_algo_api::BRepAlgoAPIBuilderAlgo,
    profile_extrusion::{ArcSense, ProfileCurve, ProfileVertexId},
};
use martensite_tkbrep::{
    topods::{Edge, Face, edge, face},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::{Orientation, State};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Ellipse3, Plane3, Point3};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace},
    brep_gprop::BRepGProp,
    brep_lib,
    brep_top_adaptor::BRepTopAdaptorFClass2d,
};
use std::collections::BTreeMap;

/// tol:native 2D face classification tolerance on the intrinsic sketch plane.
const CLASSIFICATION_TOLERANCE: f64 = 1e-9;

pub(super) fn build_profile_edges(
    curves: &[ProfileCurve],
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Vec<Edge>, EvaluationFailure> {
    let edge = |curve| edge_from_curve(curve, vertices);
    curves.iter().map(edge).collect()
}

fn edge_from_curve(
    curve: &ProfileCurve,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Edge, EvaluationFailure> {
    match curve {
        ProfileCurve::Line { start, end, .. } => line_edge(vertices, *start, *end),
        ProfileCurve::Circle { center, radius, .. } => circle_edge(*center, *radius),
        ProfileCurve::Arc { .. } => arc_edge(curve, vertices),
        ProfileCurve::Ellipse { .. } => ellipse_edge(curve),
        ProfileCurve::Spline { .. } => spline_edge(curve),
        ProfileCurve::EllipticArc { id, .. } => Err(no_edge(
            id.0,
            "a line, circle, arc, ellipse or spline".into(),
        )),
    }
}

fn no_edge(curve: u64, expected: String) -> EvaluationFailure {
    let msg = format!("sketch curve {curve} in an intersecting profile: expected {expected}");
    Phase::Profile.refused(Kind::Unsupported, Entity::SketchEntity(curve), msg)
}

fn spline_edge(curve: &ProfileCurve) -> Result<Edge, EvaluationFailure> {
    let id = curve.id().0;
    let model = spline_model(curve).ok_or_else(|| no_edge(id, "a spline".into()))?;
    build_nurbs_edge(&model).map_err(|cause| no_edge(id, cause))
}

fn spline_model(curve: &ProfileCurve) -> Option<BsplineCurveModel> {
    let ProfileCurve::Spline {
        degree,
        poles,
        weights,
        knots,
        ..
    } = curve
    else {
        return None;
    };
    let flat = |&[x, y]: &[f64; 2]| BsplinePoint3 { x, y, z: 0.0 };
    Some(BsplineCurveModel {
        degree: i32::try_from(*degree).ok()?,
        poles: poles.iter().map(flat).collect(),
        weights: weights.clone(),
        knots: knots.clone(),
        periodic: false,
    })
}

fn line_edge(
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    start: ProfileVertexId,
    end: ProfileVertexId,
) -> Result<Edge, EvaluationFailure> {
    let a = lookup_vertex(vertices, start)?;
    let b = lookup_vertex(vertices, end)?;
    BRepBuilderAPIMakeEdge::from_points(pt3(a), pt3(b))
        .and_then(|make| make.edge())
        .map_err(|cause| edge_err("build intersecting edge", cause))
}

fn circle_edge(center: [f64; 2], radius: f64) -> Result<Edge, EvaluationFailure> {
    Axis2::new(pt3(center), z_dir()?)
        .and_then(|ax| Circle3::new(ax, radius))
        .and_then(BRepBuilderAPIMakeEdge::from_circ)
        .and_then(|make| make.edge())
        .map_err(|cause| edge_err("build intersecting edge", cause))
}

fn arc_edge(
    curve: &ProfileCurve,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Edge, EvaluationFailure> {
    let ProfileCurve::Arc {
        start,
        end,
        center,
        sense,
        ..
    } = curve
    else {
        unreachable!("arc_edge requires ProfileCurve::Arc");
    };
    let a = lookup_vertex(vertices, *start)?;
    let b = lookup_vertex(vertices, *end)?;
    build_arc_edge(a, b, *center, *sense)
}

fn build_arc_edge(
    a: [f64; 2],
    b: [f64; 2],
    center: [f64; 2],
    sense: ArcSense,
) -> Result<Edge, EvaluationFailure> {
    let radius = (a[0] - center[0]).hypot(a[1] - center[1]);
    let (first, last) = match sense {
        ArcSense::CounterClockwise => (pt3(a), pt3(b)),
        ArcSense::Clockwise => (pt3(b), pt3(a)),
    };
    Axis2::new(pt3(center), z_dir()?)
        .and_then(|ax| Circle3::new(ax, radius))
        .and_then(|circ| BRepBuilderAPIMakeEdge::from_circ_points(circ, first, last))
        .and_then(|make| make.edge())
        .map_err(|cause| edge_err("build intersecting edge", cause))
}

fn ellipse_edge(curve: &ProfileCurve) -> Result<Edge, EvaluationFailure> {
    let ProfileCurve::Ellipse {
        center,
        major_axis,
        minor_radius,
        ..
    } = curve
    else {
        unreachable!("ellipse_edge requires ProfileCurve::Ellipse");
    };
    let major = major_axis[0].hypot(major_axis[1]);
    let x_dir = Direction3::new(major_axis[0], major_axis[1], 0.)
        .map_err(|cause| edge_err("ellipse axis", cause))?;
    Axis2::with_x_direction(pt3(*center), z_dir()?, x_dir)
        .and_then(|ax| Ellipse3::new(ax, major, *minor_radius))
        .and_then(BRepBuilderAPIMakeEdge::from_elips)
        .and_then(|make| make.edge())
        .map_err(|cause| edge_err("build intersecting edge", cause))
}

/// Split the edges where they meet; the result keeps the history of each source edge.
pub(super) fn fuse_edges(sources: &[Edge]) -> Result<BRepAlgoAPIBuilderAlgo, EvaluationFailure> {
    let mut arguments = List::default();
    for source in sources {
        arguments.append(source.clone().into_shape());
    }
    let mut fuse = BRepAlgoAPIBuilderAlgo::new();
    fuse.set_arguments(&arguments);
    fuse.set_non_destructive(true);
    fuse.build()
        .map_err(|cause| edge_err("fuse intersecting curves", cause))?;
    Ok(fuse)
}

pub(super) fn build_bounded_faces(
    split: &IndexedMapOfShape,
) -> Result<Vec<Face>, EvaluationFailure> {
    let plane = BRepBuilderAPIMakeFace::from_plane(Plane3::default())
        .and_then(|make| make.face())
        .map_err(|cause| edge_err("make sketch plane", cause))?;
    let inputs = collect_oriented_split_edges(split, &plane)?;
    let mut builder = BuilderFace::new();
    builder.set_face(&plane);
    builder.set_shapes(&inputs);
    builder
        .perform()
        .map_err(|cause| edge_err("build atomic faces", cause))?;
    sort_bounded_faces(&builder)
}

fn collect_oriented_split_edges(
    split: &IndexedMapOfShape,
    plane: &Face,
) -> Result<List<martensite_tkbrep::topods::Shape>, EvaluationFailure> {
    let mut inputs = List::default();
    for index in 1..=split.extent() {
        let shape = split
            .find_key(index)
            .map_err(|cause| edge_err("split edge", cause))?;
        let segment = edge(shape).map_err(|cause| edge_err("cast split edge", cause))?;
        brep_lib::build_pcurve_for_edge_on_plane(&segment, plane)
            .map_err(|cause| edge_err("edge pcurve", cause))?;
        inputs.append(segment.oriented(Orientation::Forward));
        inputs.append(segment.oriented(Orientation::Reversed));
    }
    Ok(inputs)
}

fn sort_bounded_faces(builder: &BuilderFace) -> Result<Vec<Face>, EvaluationFailure> {
    let mut bounded: Vec<([f64; 3], Face)> = Vec::new();
    for shape in builder.areas().iter() {
        if let Some(item) = extract_bounded_face(shape)? {
            bounded.push(item);
        }
    }
    bounded.sort_by(|(a, _), (b, _)| {
        a[0].total_cmp(&b[0])
            .then_with(|| a[1].total_cmp(&b[1]))
            .then_with(|| a[2].total_cmp(&b[2]))
    });
    Ok(bounded.into_iter().map(|(_, face)| face).collect())
}

fn extract_bounded_face(
    shape: &martensite_tkbrep::topods::Shape,
) -> Result<Option<([f64; 3], Face)>, EvaluationFailure> {
    let candidate = face(shape).map_err(|cause| edge_err("atomic face", cause))?;
    if !is_bounded_face(&candidate)? {
        return Ok(None);
    }
    let mut props = GProps::default();
    BRepGProp::surface_properties(candidate.as_ref(), &mut props, false, false)
        .map_err(|cause| edge_err("face props", cause))?;
    let (center, area) = (props.centre_of_mass(), props.mass());
    if area <= crate::tolerances::SINGULARITY_TOL {
        return Ok(None);
    }
    Ok(Some(([center.x(), center.y(), area], candidate)))
}

fn is_bounded_face(candidate: &Face) -> Result<bool, EvaluationFailure> {
    let classifier = BRepTopAdaptorFClass2d::new(candidate, CLASSIFICATION_TOLERANCE)
        .map_err(|cause| edge_err("classify infinite", cause))?;
    let state = classifier
        .perform_infinite_point()
        .map_err(|cause| edge_err("infinite point", cause))?;
    Ok(state == State::Out)
}

fn lookup_vertex(
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    id: ProfileVertexId,
) -> Result<[f64; 2], EvaluationFailure> {
    vertices.get(&id).copied().ok_or_else(|| {
        Phase::Profile.refused(
            Kind::InvalidInput,
            Entity::Body,
            format!("profile vertex {id:?}: expected a defined coordinate"),
        )
    })
}

fn pt3(point: [f64; 2]) -> Point3 {
    Point3::new(point[0], point[1], 0.)
}

fn z_dir() -> Result<Direction3, EvaluationFailure> {
    Direction3::new(0., 0., 1.).map_err(|cause| edge_err("z direction", cause))
}

fn edge_err(context: &str, cause: martensite_tkernel::standard::Failure) -> EvaluationFailure {
    Phase::Profile.native(Entity::Body, context.into(), cause)
}
