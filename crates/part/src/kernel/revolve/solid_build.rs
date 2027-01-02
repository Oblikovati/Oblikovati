// SPDX-License-Identifier: GPL-2.0-only
//! Solid and surface revolution shape construction and face lineage collection.
use super::{
    RevolveFaceRole, cap_lineage, require_completed, require_face, require_face_coverage,
    solid::RevolveSpan,
};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Axis1;
use martensite_tkprim::{
    brep_prim_api::{BRepPrimAPIMakeRevol, BRepPrimAPIMakeSweep},
    brep_sweep::BRepSweepRevol,
};
use martensite_tktopalgo::{brep_builder_api::BRepBuilderAPIMakeShape, brep_lib};
use std::f64::consts::TAU;

pub(super) type PartialSurfaceParts = (
    Shape,
    Vec<(RevolveFaceRole, Shape)>,
    Option<Shape>,
    Option<Shape>,
);

pub(super) fn build_solid_shape(
    profile: &Shape,
    edges: &[(u64, Shape)],
    span: &RevolveSpan,
) -> Result<(Shape, Vec<(RevolveFaceRole, Shape)>), EvaluationFailure> {
    if span.full {
        return build_full_shape(profile, edges, span.axis, true);
    }
    build_partial_solid(profile, edges, span.axis, span.total_angle)
}

pub(super) fn build_surface_shape(
    profile: &Shape,
    edges: &[(u64, Shape)],
    span: &RevolveSpan,
) -> Result<PartialSurfaceParts, EvaluationFailure> {
    if span.full {
        let (shape, faces) = build_full_shape(profile, edges, span.axis, false)?;
        return Ok((shape, faces, None, None));
    }
    build_partial_surface(profile, edges, span.axis, span.total_angle)
}

fn build_full_shape(
    profile: &Shape,
    edges: &[(u64, Shape)],
    axis: Axis1,
    is_solid: bool,
) -> Result<(Shape, Vec<(RevolveFaceRole, Shape)>), EvaluationFailure> {
    let (mut sweep, shape) = build_full_sweep(profile, axis)?;
    let faces = collect_full_side_faces(&mut sweep, edges, is_solid)?;
    require_face_coverage(&shape, &faces)?;
    Ok((shape, faces))
}

fn build_full_sweep(
    profile: &Shape,
    axis: Axis1,
) -> Result<(BRepSweepRevol, Shape), EvaluationFailure> {
    let validator = BRepPrimAPIMakeRevol::full(profile, axis, false)
        .map_err(|c| prism_err("revolve full: expected valid revolution", c))?;
    require_completed(&validator, TAU)?;
    let mut sweep = BRepSweepRevol::full(profile, axis, false)
        .map_err(|c| prism_err("revolve full: expected sweep", c))?;
    let shape = sweep
        .shape()
        .map_err(|c| prism_err("revolve full: expected shape", c))?;
    brep_lib::update_inner_tolerances(&shape).map_err(|c| {
        let msg = "revolve full: expected updated tolerances".into();
        Phase::Validation.native(Entity::Body, msg, c)
    })?;
    Ok((sweep, shape))
}

fn collect_full_side_faces(
    sweep: &mut BRepSweepRevol,
    edges: &[(u64, Shape)],
    is_solid: bool,
) -> Result<Vec<(RevolveFaceRole, Shape)>, EvaluationFailure> {
    let mut faces = Vec::new();
    for (curve, edge) in edges {
        let generated = sweep
            .shape_of(edge)
            .map_err(|c| edge_history_err(*curve, "sweep history", c))?;
        let skip = generated.is_null()
            || (!is_solid && generated.shape_type().ok() != Some(ShapeEnum::Face));
        if !skip {
            let face = require_face(generated, "revolve full side")?;
            faces.push((RevolveFaceRole::ProfileEdge(*curve), face));
        }
    }
    Ok(faces)
}

fn build_partial_solid(
    profile: &Shape,
    edges: &[(u64, Shape)],
    axis: Axis1,
    angle: f64,
) -> Result<(Shape, Vec<(RevolveFaceRole, Shape)>), EvaluationFailure> {
    let mut maker = make_partial_revol(profile, axis, angle, "expected constructed solid")?;
    let shape = maker
        .shape()
        .cloned()
        .map_err(|c| prism_err("revolve result: expected shape", c))?;
    let mut faces = cap_lineage(&mut maker)?;
    collect_partial_side_faces(&mut maker, edges, &mut faces)?;
    require_face_coverage(&shape, &faces)?;
    Ok((shape, faces))
}

fn build_partial_surface(
    profile: &Shape,
    edges: &[(u64, Shape)],
    axis: Axis1,
    angle: f64,
) -> Result<PartialSurfaceParts, EvaluationFailure> {
    let mut maker = make_partial_revol(profile, axis, angle, "expected constructed shell")?;
    let shell = maker
        .shape()
        .cloned()
        .map_err(|c| prism_err("surface revolve: expected shell", c))?;
    let mut faces = Vec::new();
    collect_partial_side_faces(&mut maker, edges, &mut faces)?;
    require_face_coverage(&shell, &faces)?;
    let (start, end) = partial_surface_trims(&mut maker)?;
    Ok((shell, faces, Some(start), Some(end)))
}

fn partial_surface_trims(
    maker: &mut BRepPrimAPIMakeRevol,
) -> Result<(Shape, Shape), EvaluationFailure> {
    let start = maker
        .first_shape()
        .map_err(|c| history_err("surface revolve start trim", c))?;
    let end = maker
        .last_shape()
        .map_err(|c| history_err("surface revolve end trim", c))?;
    Ok((start, end))
}

fn history_err(msg: &str, cause: martensite_tkernel::standard::Failure) -> EvaluationFailure {
    Phase::History.native(Entity::Body, msg.into(), cause)
}

fn make_partial_revol(
    profile: &Shape,
    axis: Axis1,
    angle: f64,
    expected: &str,
) -> Result<BRepPrimAPIMakeRevol, EvaluationFailure> {
    let maker = BRepPrimAPIMakeRevol::new(profile, axis, angle, false)
        .map_err(|c| prism_err(&format!("revolve angle {angle:?}: {expected}"), c))?;
    require_completed(&maker, angle)?;
    Ok(maker)
}

fn collect_partial_side_faces(
    maker: &mut BRepPrimAPIMakeRevol,
    edges: &[(u64, Shape)],
    faces: &mut Vec<(RevolveFaceRole, Shape)>,
) -> Result<(), EvaluationFailure> {
    for (curve, edge) in edges {
        if let Some(face) = partial_side_face(maker, *curve, edge)? {
            faces.push((RevolveFaceRole::ProfileEdge(*curve), face));
        }
    }
    Ok(())
}

fn partial_side_face(
    maker: &mut BRepPrimAPIMakeRevol,
    curve: u64,
    edge: &Shape,
) -> Result<Option<Shape>, EvaluationFailure> {
    let generated = maker
        .generated(edge)
        .map_err(|c| edge_history_err(curve, "generated face", c))?;
    let mut faces = generated
        .iter()
        .filter(|s| s.shape_type().ok() == Some(ShapeEnum::Face))
        .cloned();
    match (faces.next(), faces.next()) {
        (None, _) => Ok(None),
        (Some(first), None) => Ok(Some(require_face(first, "revolve side")?)),
        (Some(_), Some(_)) => Err(extra_side_faces_err(curve, 2 + faces.count())),
    }
}

fn edge_history_err(
    curve: u64,
    expected: &str,
    cause: martensite_tkernel::standard::Failure,
) -> EvaluationFailure {
    let msg = format!("revolve edge {curve}: expected {expected}");
    Phase::History.native(Entity::Edge(curve), msg, cause)
}

fn extra_side_faces_err(curve: u64, count: usize) -> EvaluationFailure {
    let msg = format!("revolve edge {curve} generated {count} faces: expected 0 or 1");
    Phase::History.refused(Kind::IncompleteHistory, Entity::Edge(curve), msg)
}

fn prism_err(msg: &str, cause: martensite_tkernel::standard::Failure) -> EvaluationFailure {
    Phase::Prism.native(Entity::Body, msg.into(), cause)
}
