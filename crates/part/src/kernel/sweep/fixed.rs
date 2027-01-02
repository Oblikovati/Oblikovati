// SPDX-License-Identifier: GPL-2.0-only
//! Preserve the profile's frame while translating along a straight Sweep path.
use super::{
    Entity, EvaluationFailure, Kind, Phase, PrismResolution, SweepFaceRole, history_failure,
    path::{difference, dot, straight_ends},
    resolved_regions, selected_region, sweep_failure,
};
use crate::feature::sketch_sweep::ResolvedSketchSweep;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::Vector3;
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakePrism, BRepPrimAPIMakeSweep};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

pub(super) fn build(
    input: ResolvedSketchSweep<'_>,
    resolution: PrismResolution,
) -> Result<(Shape, Vec<(SweepFaceRole, Shape)>), EvaluationFailure> {
    let (path, ends) = straight_ends(&input)?;
    let normal = input.profile.plane.normal();
    let origin = input.profile.plane.recipe().origin;
    let delta = validate_fixed_path(path, ends, normal, origin, resolution)?;
    if let Some(thin) = input.thin_feature {
        let (regions, thin_sel) =
            super::resolve_thin_region(&input.profile, input.boundary, thin, resolution)?;
        let region = super::selected_region(regions.iter_regions(), &thin_sel)?;
        return build_prism_from_region(region, path, delta);
    }
    let policy = crate::kernel::PrismResolutionPolicy::Fixed(resolution);
    let regions = resolved_regions(input.profile, policy)?;
    let region = selected_region(regions.iter().flat_map(|set| set.regions()), input.boundary)?;
    build_prism_from_region(region, path, delta)
}

fn validate_fixed_path(
    path: crate::sketch::SketchEntityId,
    [start, end]: [[f64; 3]; 2],
    normal: [f64; 3],
    origin: [f64; 3],
    resolution: PrismResolution,
) -> Result<[f64; 3], EvaluationFailure> {
    let distance = dot(difference(start, origin), normal).abs();
    let delta = difference(end, start);
    let valid = distance.is_finite()
        && distance <= resolution.maximum_tolerance
        && dot(delta, normal).abs() > resolution.maximum_tolerance
        && delta.iter().all(|v| v.is_finite());
    if valid {
        return Ok(delta);
    }
    let msg = "sweep Fixed orientation requires a straight path starting in and leaving the profile plane";
    Err(Phase::Input.refused(Kind::InvalidInput, Entity::SketchEntity(path.0), msg.into()))
}

fn build_prism_from_region(
    region: &martensite_tkbo::profile_extrusion::PlanarRegion,
    path: crate::sketch::SketchEntityId,
    delta: [f64; 3],
) -> Result<(Shape, Vec<(SweepFaceRole, Shape)>), EvaluationFailure> {
    let [x, y, z] = delta;
    let mut maker =
        BRepPrimAPIMakePrism::new(region.face().as_ref(), Vector3::new(x, y, z), true, true)
            .map_err(|cause| sweep_failure("expected a fixed-orientation Sweep", cause))?;
    let shape = maker
        .shape()
        .cloned()
        .map_err(|cause| sweep_failure("expected a completed fixed-orientation Sweep", cause))?;
    let faces = collect_prism_faces(&mut maker, region, path)?;
    Ok((shape, faces))
}

fn collect_prism_faces(
    maker: &mut BRepPrimAPIMakePrism,
    region: &martensite_tkbo::profile_extrusion::PlanarRegion,
    path: crate::sketch::SketchEntityId,
) -> Result<Vec<(SweepFaceRole, Shape)>, EvaluationFailure> {
    let cap_err = |cause| history_failure(Entity::Body, cause);
    let mut faces = vec![
        (SweepFaceRole::Start, maker.first_shape().map_err(cap_err)?),
        (SweepFaceRole::End, maker.last_shape().map_err(cap_err)?),
    ];
    for (curve, edge) in region.edges() {
        faces.push(prism_side_face(maker, curve.0, edge.as_ref(), path)?);
    }
    Ok(faces)
}

fn prism_side_face(
    maker: &mut BRepPrimAPIMakePrism,
    curve_id: u64,
    edge: &Shape,
    path: crate::sketch::SketchEntityId,
) -> Result<(SweepFaceRole, Shape), EvaluationFailure> {
    let generated = maker
        .generated(edge)
        .map_err(|cause| history_failure(Entity::SketchEntity(curve_id), cause))?;
    let Some(side) = generated.first().filter(|_| generated.len() == 1) else {
        return Err(missing_prism_side(curve_id));
    };
    let profile = crate::sketch::SketchEntityId(curve_id);
    Ok((SweepFaceRole::Side { profile, path }, side.clone()))
}

fn missing_prism_side(curve_id: u64) -> EvaluationFailure {
    let msg = "sweep Fixed orientation requires one side from each profile curve";
    Phase::History.refused(
        Kind::IncompleteHistory,
        Entity::SketchEntity(curve_id),
        msg.into(),
    )
}
