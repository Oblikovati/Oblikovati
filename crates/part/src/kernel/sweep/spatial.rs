// SPDX-License-Identifier: GPL-2.0-only
//! Build a certified solid sweep along any 3D spatial sketch curve or connected chain (#3918, #4190).
#[path = "spatial_edges.rs"]
mod edges;

use super::{
    Entity, EvaluationFailure, Kind, Phase, SweepCandidate, SweepFaceRole, checked_candidate,
    history_failure, path, sweep_failure,
};
use crate::kernel::PrismResolution;
use crate::{
    feature::sketch_sweep::ResolvedSketchSweep, sketch::SketchEntityId,
    spatial_sketch::SpatialSketch,
};
use martensite_tkbrep::topods::{Edge, Shape};
use martensite_tkernel::message::ProgressRange;
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIMakePipeShell;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeSweep;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

/// Build a checked solid by sweeping the resolved profile along a 3D spatial sketch path.
pub(super) fn build_spatial_sweep(
    input: ResolvedSketchSweep<'_>,
    spatial: &SpatialSketch,
    resolution: PrismResolution,
) -> Result<SweepCandidate, EvaluationFailure> {
    let profile = path::build_path(input.profile, &input.boundary.outer)?;
    let spine = edges::build_spatial_spine(spatial, input.traversal)?;
    let mut pipe = build_spatial_pipe_shell(&profile.wire, &spine.wire, resolution)?;
    let shape = close_spatial_pipe_solid(&mut pipe)?;
    let faces = spatial_face_history(&mut pipe, &profile.edges, &spine.edges)?;
    checked_candidate(shape, faces, 0., resolution)
}

fn build_spatial_pipe_shell(
    profile_wire: &martensite_tkbrep::topods::Wire,
    spine_wire: &martensite_tkbrep::topods::Wire,
    resolution: PrismResolution,
) -> Result<BRepOffsetAPIMakePipeShell, EvaluationFailure> {
    let mut pipe = init_spatial_pipe(spine_wire, resolution)?;
    pipe.add(profile_wire.as_ref(), false, false)
        .map_err(|c| sweep_failure("expected profile section on 3D spatial path", c))?;
    pipe.build(&ProgressRange::default())
        .map_err(|c| sweep_failure("expected completed 3D spatial sweep", c))?;
    if !pipe.is_done() {
        return Err(Phase::Sweep.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("3D spatial sweep did not complete: {:?}", pipe.get_status()),
        ));
    }
    Ok(pipe)
}

fn init_spatial_pipe(
    spine_wire: &martensite_tkbrep::topods::Wire,
    resolution: PrismResolution,
) -> Result<BRepOffsetAPIMakePipeShell, EvaluationFailure> {
    let mut pipe = BRepOffsetAPIMakePipeShell::new(spine_wire)
        .map_err(|c| sweep_failure("expected pipe shell builder for 3D spatial path", c))?;
    pipe.set_mode_frenet(false)
        .map_err(|c| sweep_failure("expected corrected Frenet trihedron", c))?;
    let tol3d = (resolution.maximum_tolerance * 0.1).clamp(
        crate::tolerances::CONFUSION_TOL,
        crate::tolerances::PLANARITY_SEW_TOL,
    );
    pipe.set_tolerance(tol3d, tol3d, crate::tolerances::SWEEP_ANGULAR_TOL);
    Ok(pipe)
}

fn close_spatial_pipe_solid(
    pipe: &mut BRepOffsetAPIMakePipeShell,
) -> Result<Shape, EvaluationFailure> {
    let closed = pipe
        .make_solid()
        .map_err(|cause| sweep_failure("expected closed 3D spatial sweep solid", cause))?;
    if !closed {
        return Err(Phase::Sweep.refused(
            Kind::InvalidResult,
            Entity::Body,
            "3D spatial sweep could not close into a solid".into(),
        ));
    }
    pipe.shape()
        .cloned()
        .map_err(|cause| sweep_failure("expected 3D spatial sweep solid shape", cause))
}

fn spatial_face_history(
    pipe: &mut BRepOffsetAPIMakePipeShell,
    profile_edges: &[(SketchEntityId, Edge)],
    spine_edges: &[(SketchEntityId, Edge)],
) -> Result<Vec<(SweepFaceRole, Shape)>, EvaluationFailure> {
    let start = pipe
        .first_shape()
        .map_err(|cause| history_failure(Entity::Body, cause))?;
    let end = pipe
        .last_shape()
        .map_err(|cause| history_failure(Entity::Body, cause))?;
    let mut faces = vec![(SweepFaceRole::Start, start), (SweepFaceRole::End, end)];
    for (curve, edge) in profile_edges {
        let generated: Vec<Shape> = pipe
            .generated(edge.as_ref())
            .map_err(|cause| history_failure(Entity::SketchEntity(curve.0), cause))?
            .iter()
            .cloned()
            .collect();
        append_side_faces(&mut faces, *curve, &generated, spine_edges)?;
    }
    Ok(faces)
}

fn append_side_faces(
    faces: &mut Vec<(SweepFaceRole, Shape)>,
    profile: SketchEntityId,
    generated: &[Shape],
    spine_edges: &[(SketchEntityId, Edge)],
) -> Result<(), EvaluationFailure> {
    if generated.len() != spine_edges.len() {
        return Err(side_face_count_error(
            profile,
            spine_edges.len(),
            generated.len(),
        ));
    }
    faces.extend(spine_edges.iter().zip(generated).map(|((path, _), side)| {
        (
            SweepFaceRole::Side {
                profile,
                path: *path,
            },
            side.clone(),
        )
    }));
    Ok(())
}

fn side_face_count_error(
    profile: SketchEntityId,
    expected: usize,
    got: usize,
) -> EvaluationFailure {
    Phase::History.refused(
        Kind::IncompleteHistory,
        Entity::SketchEntity(profile.0),
        format!("3D spatial sweep: expected {expected} side face(s) for profile edge {profile:?}, got {got}"),
    )
}
