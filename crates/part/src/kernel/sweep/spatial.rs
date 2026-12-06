// SPDX-License-Identifier: GPL-2.0-only
//! Build a certified solid sweep along a 3D spatial helical curve (#3918).
use super::{
    Entity, EvaluationFailure, Kind, Phase, SweepCandidate, SweepFaceRole, checked_candidate,
    history_failure, path, sweep_failure,
};
use crate::kernel::PrismResolution;
use crate::{
    feature::sketch_sweep::ResolvedSketchSweep, sketch::SketchEntityId,
    spatial_sketch::SpatialSketch,
};
use martensite_tkbrep::topods::{Edge, Shape, Wire};
use martensite_tkernel::{
    message::ProgressRange,
    ncollection::{Array1, HArray1},
    standard::Handle,
};
use martensite_tkg3d::geom::GeomCurve;
use martensite_tkgeomalgo::geom_api::Interpolate;
use martensite_tkmath::gp::Point3;
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIMakePipeShell;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeSweep;
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeShape, BRepBuilderAPIMakeWire,
};

/// Build a checked solid by sweeping the resolved profile along a 3D helical path.
pub(super) fn build_spatial_sweep(
    input: ResolvedSketchSweep<'_>,
    spatial: &SpatialSketch,
    resolution: PrismResolution,
) -> Result<SweepCandidate, EvaluationFailure> {
    let [member] = input.traversal else {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            "spatial sweep: expected one helical curve in path traversal".into(),
        ));
    };
    let helix = spatial.helix(member.curve).ok_or_else(|| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::SketchEntity(member.curve.0),
            format!(
                "spatial sweep curve {:?}: expected a helical curve in 3D sketch {:?}",
                member.curve,
                spatial.id()
            ),
        )
    })?;
    let raw_points = helix.sample_points(12).map_err(|cause| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::SketchEntity(helix.id.0),
            format!("helical sweep spine: {cause}"),
        )
    })?;
    let profile = path::build_path(input.profile, &input.boundary.outer)?;
    let spine = build_helix_wire(helix.id, raw_points, member.reversed)?;
    let mut pipe = BRepOffsetAPIMakePipeShell::new(&spine)
        .map_err(|cause| sweep_failure("expected pipe shell builder for helical path", cause))?;
    pipe.set_mode_frenet(false)
        .map_err(|cause| sweep_failure("expected corrected Frenet trihedron", cause))?;
    let tol3d = (resolution.maximum_tolerance * 0.1).clamp(crate::tolerances::CONFUSION_TOL, 1e-4);
    pipe.set_tolerance(tol3d, tol3d, 1e-3);
    pipe.add(profile.wire.as_ref(), false, false)
        .map_err(|cause| sweep_failure("expected profile section on helical path", cause))?;
    pipe.build(&ProgressRange::default())
        .map_err(|cause| sweep_failure("expected completed helical sweep", cause))?;
    if !pipe.is_done() {
        return Err(Phase::Sweep.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("helical sweep did not complete: {:?}", pipe.get_status()),
        ));
    }
    let closed = pipe
        .make_solid()
        .map_err(|cause| sweep_failure("expected closed helical sweep solid", cause))?;
    if !closed {
        return Err(Phase::Sweep.refused(
            Kind::InvalidResult,
            Entity::Body,
            "helical sweep could not close into a solid".into(),
        ));
    }
    let shape = pipe
        .shape()
        .cloned()
        .map_err(|cause| sweep_failure("expected helical sweep solid shape", cause))?;
    let faces = spatial_face_history(&mut pipe, &profile.edges, member.curve)?;
    checked_candidate(shape, faces, 0., resolution)
}

fn build_helix_wire(
    helix_id: SketchEntityId,
    mut raw: Vec<[f64; 3]>,
    reversed: bool,
) -> Result<Wire, EvaluationFailure> {
    if reversed {
        raw.reverse();
    }
    let count = i32::try_from(raw.len()).map_err(|_| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::SketchEntity(helix_id.0),
            "helical sweep spine sample overflow".into(),
        )
    })?;
    let mut arr = Array1::with_bounds(1, count).map_err(|cause| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::SketchEntity(helix_id.0),
            format!("helical sweep spine point array: {cause:?}"),
        )
    })?;
    for (index, [x, y, z]) in raw.into_iter().enumerate() {
        arr[(index + 1) as i32] = Point3::new(x, y, z);
    }
    let mut interp = Interpolate::new(
        &Handle::new(HArray1::from_owned(arr)),
        false,
        crate::tolerances::CONFUSION_TOL,
    )
    .map_err(|cause| sweep_failure("expected helical spine interpolator", cause))?;
    interp
        .perform()
        .map_err(|cause| sweep_failure("expected helical spine interpolation", cause))?;
    let curve: Handle<dyn GeomCurve> = interp
        .curve()
        .map_err(|cause| sweep_failure("expected interpolated helical curve", cause))?
        .clone()
        .upcast();
    let edge = BRepBuilderAPIMakeEdge::from_curve(&curve)
        .and_then(|maker| maker.edge())
        .map_err(|cause| sweep_failure("expected helical spine edge", cause))?;
    BRepBuilderAPIMakeWire::from_edge(&edge)
        .and_then(|maker| maker.wire())
        .map_err(|cause| sweep_failure("expected helical spine wire", cause))
}

fn spatial_face_history(
    pipe: &mut BRepOffsetAPIMakePipeShell,
    profile_edges: &[(SketchEntityId, Edge)],
    path_id: SketchEntityId,
) -> Result<Vec<(SweepFaceRole, Shape)>, EvaluationFailure> {
    let start = pipe
        .first_shape()
        .map_err(|cause| history_failure(Entity::Body, cause))?;
    let end = pipe
        .last_shape()
        .map_err(|cause| history_failure(Entity::Body, cause))?;
    let mut faces = vec![(SweepFaceRole::Start, start), (SweepFaceRole::End, end)];
    for (curve, edge) in profile_edges {
        let generated = pipe
            .generated(edge.as_ref())
            .map_err(|cause| history_failure(Entity::SketchEntity(curve.0), cause))?;
        let side = generated
            .first()
            .filter(|_| generated.len() == 1)
            .ok_or_else(|| {
                Phase::History.refused(
                    Kind::IncompleteHistory,
                    Entity::SketchEntity(curve.0),
                    "helical sweep: expected one side face per profile edge".into(),
                )
            })?;
        faces.push((
            SweepFaceRole::Side {
                profile: *curve,
                path: path_id,
            },
            side.clone(),
        ));
    }
    Ok(faces)
}
