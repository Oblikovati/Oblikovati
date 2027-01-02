// SPDX-License-Identifier: GPL-2.0-only
//! Analytic draft for a circular section transported along a normal straight path.
use super::path::{difference, dot, straight_ends};
use super::{Entity, EvaluationFailure, Kind, Phase, SweepFaceRole, sweep_failure};
use crate::kernel::PrismResolution;
use crate::{feature::sketch_sweep::ResolvedSketchSweep, sketch::SketchEntityId};
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Axis2, Direction3, Point3};
use martensite_tkprim::{brep_prim::BRepPrimOneAxis, brep_prim_api::BRepPrimAPIMakeCone};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

pub(super) fn build(
    input: ResolvedSketchSweep<'_>,
    resolution: PrismResolution,
) -> Result<(Shape, Vec<(SweepFaceRole, Shape)>), EvaluationFailure> {
    let (section, center, radius) = circular_section(&input, "taper")?;
    let (path, ends) = straight_ends(&input)?;
    let plane_normal = input.profile.plane.normal();
    let (normal, height) = normal_path(ends, plane_normal, center, resolution, "taper")?;
    let end_radius = tapered_end_radius(radius, height, input.taper, resolution)?;
    let x_axis = input.profile.plane.recipe().x_axis;
    validate_taper_profile(&input, resolution)?;
    let mut maker = make_taper_cone(center, normal, x_axis, radius, end_radius, height)?;
    let shape = maker
        .shape()
        .cloned()
        .map_err(|c| sweep_failure("expected a completed tapered sweep", c))?;
    Ok((shape, cone_faces(&mut maker, section, path)?))
}

fn validate_taper_profile(
    input: &ResolvedSketchSweep<'_>,
    resolution: PrismResolution,
) -> Result<(), EvaluationFailure> {
    let policy = crate::kernel::PrismResolutionPolicy::Fixed(resolution);
    let profile = crate::history::ResolvedDocumentSketch { ..input.profile };
    let regions = super::resolved_regions(profile, policy)?;
    super::selected_region(regions.iter().flat_map(|set| set.regions()), input.boundary).map(|_| ())
}

fn tapered_end_radius(
    radius: f64,
    height: f64,
    taper: f64,
    resolution: PrismResolution,
) -> Result<f64, EvaluationFailure> {
    let end_radius = radius + height * taper.tan();
    if !end_radius.is_finite() || end_radius <= resolution.maximum_tolerance {
        return Err(angle_input(
            "taper",
            format!("end radius {end_radius}: expected a circle larger than the model tolerance"),
        ));
    }
    Ok(end_radius)
}

fn make_taper_cone(
    center: [f64; 3],
    normal: [f64; 3],
    x_axis: [f64; 3],
    radius: f64,
    end_radius: f64,
    height: f64,
) -> Result<BRepPrimAPIMakeCone, EvaluationFailure> {
    let build = || {
        let dir = Direction3::new(normal[0], normal[1], normal[2])?;
        let xdir = Direction3::new(x_axis[0], x_axis[1], x_axis[2])?;
        let axes =
            Axis2::with_x_direction(Point3::new(center[0], center[1], center[2]), dir, xdir)?;
        BRepPrimAPIMakeCone::with_axes(axes, radius, end_radius, height)
    };
    build().map_err(|c| sweep_failure("expected an analytic tapered sweep", c))
}

pub(super) fn require_coaxial_twist(
    input: &ResolvedSketchSweep<'_>,
    resolution: PrismResolution,
) -> Result<(), EvaluationFailure> {
    let (_, center, _) = circular_section(input, "twist")?;
    let (_, ends) = straight_ends(input)?;
    let normal = input.profile.plane.normal();
    normal_path(ends, normal, center, resolution, "twist")?;
    for endpoint in ends {
        let offset = difference(endpoint, center);
        let along = dot(offset, normal);
        let radial = std::array::from_fn(|i| offset[i] - along * normal[i]);
        if dot(radial, radial).sqrt() > resolution.maximum_tolerance {
            let msg = "expected a straight path through the circle center";
            return Err(angle_input("twist", msg));
        }
    }
    Ok(())
}

fn circular_section(
    input: &ResolvedSketchSweep<'_>,
    option: &str,
) -> Result<(SketchEntityId, [f64; 3], f64), EvaluationFailure> {
    let ([section], []) = (
        input.boundary.outer.as_slice(),
        input.boundary.holes.as_slice(),
    ) else {
        return Err(angle_input(
            option,
            "expected one circular profile without holes",
        ));
    };
    let err = |c: oblikovati_sketch::SketchError| angle_input(option, c);
    let profile = input.profile.sketch.geometry();
    let circle = profile.circle(section.curve).map_err(err)?;
    let point = profile.point(circle.center).map_err(err)?;
    let center = input.profile.plane.to_model(point.position).map_err(err)?;
    Ok((section.curve, center, circle.radius))
}

fn normal_path(
    [start, end]: [[f64; 3]; 2],
    normal: [f64; 3],
    profile_center: [f64; 3],
    resolution: PrismResolution,
    option: &str,
) -> Result<([f64; 3], f64), EvaluationFailure> {
    let offset = difference(start, profile_center);
    let delta = difference(end, start);
    let axial = dot(delta, normal);
    let height = axial.abs();
    let off_axis = std::array::from_fn(|i| delta[i] - axial * normal[i]);
    let drift = dot(off_axis, off_axis).sqrt();
    if !is_valid_normal_path(height, drift, dot(offset, normal).abs(), resolution) {
        let msg = "expected a nonzero path normal to and starting in the profile plane";
        return Err(angle_input(option, msg));
    }
    Ok((normal.map(|v| v * axial.signum()), height))
}

fn is_valid_normal_path(
    height: f64,
    drift: f64,
    start_offset: f64,
    resolution: PrismResolution,
) -> bool {
    height > resolution.maximum_tolerance
        && drift <= height * resolution.angular
        && start_offset + drift <= resolution.maximum_tolerance
}

fn cone_faces(
    maker: &mut BRepPrimAPIMakeCone,
    profile: SketchEntityId,
    path: SketchEntityId,
) -> Result<Vec<(SweepFaceRole, Shape)>, EvaluationFailure> {
    let cone = maker.cone();
    let err = |c| super::history_failure(Entity::Body, c);
    let bottom = cone.bottom_face().map_err(err)?.as_ref().clone();
    let top = cone.top_face().map_err(err)?.as_ref().clone();
    let side = cone.lateral_face().map_err(err)?.as_ref().clone();
    Ok(vec![
        (SweepFaceRole::Start, bottom),
        (SweepFaceRole::End, top),
        (SweepFaceRole::Side { profile, path }, side),
    ])
}

fn angle_input(option: &str, cause: impl std::fmt::Display) -> EvaluationFailure {
    Phase::Input.refused(
        Kind::InvalidInput,
        Entity::Body,
        format!("sweep {option}: {cause}"),
    )
}
