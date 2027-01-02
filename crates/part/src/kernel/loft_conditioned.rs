// SPDX-License-Identifier: GPL-2.0-only
//! Construct a circular surface with a weighted tangent at its first section.
use super::*;
use crate::feature::sketch_loft::LoftTakeoffCondition;
use martensite_tkbrep::{
    topexp,
    topods::{Builder, Shell},
};
use martensite_tkernel::{ncollection::Array1, standard::Handle};
use martensite_tkg3d::geom::{GeomBezierCurve, GeomCurve};
use martensite_tkmath::gp::Axis1;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeRevol;

pub(super) fn build(
    first: &ResolvedLoftCircle,
    last: &ResolvedLoftCircle,
    condition: LoftTakeoffCondition,
    separation: f64,
    resolution: PrismResolution,
) -> Result<LoftCandidate, EvaluationFailure> {
    let axis = axis_for_sections(first, last, separation, resolution.weld)?;
    let poles = meridian_poles(first, last, axis, condition, separation);
    let meridian = build_meridian_edge(&poles)?;
    let (mut revolved, wall, shape) = revolve_meridian(&meridian, first.center, axis)?;
    let achieved = validate_conditioned_shell(&shape, &wall, resolution)?;
    let trims = conditioned_surface_trims(&mut revolved, &meridian, &shape)?;
    Ok(LoftCandidate {
        shape,
        history: LoftTopology::Surface { trims, wall },
        resolution,
        achieved,
    })
}

fn meridian_poles(
    first: &ResolvedLoftCircle,
    last: &ResolvedLoftCircle,
    axis: [f64; 3],
    condition: LoftTakeoffCondition,
    separation: f64,
) -> [Point3; 4] {
    let (sin, cos) = condition.angle_degrees.to_radians().sin_cos();
    let handle = condition.weight * separation / 3.;
    let pt = |r: f64, h: f64| meridian_point(first.center, first.x_direction, axis, r, h);
    [
        pt(first.radius, 0.),
        pt(first.radius + handle * cos, handle * sin),
        pt((first.radius + 2. * last.radius) / 3., 2. * separation / 3.),
        pt(last.radius, separation),
    ]
}

fn meridian_point(c: [f64; 3], radial: [f64; 3], axis: [f64; 3], r: f64, h: f64) -> Point3 {
    let [x, y, z] = std::array::from_fn(|i| c[i] + radial[i] * r + axis[i] * h);
    Point3::new(x, y, z)
}

fn build_meridian_edge(poles: &[Point3; 4]) -> Result<Edge, EvaluationFailure> {
    let make = || -> Result<Edge, Failure> {
        let poles = Array1::from_shared(poles, 1);
        let curve: Handle<dyn GeomCurve> = Handle::new(GeomBezierCurve::new(&poles)?).into_upcast();
        BRepBuilderAPIMakeEdge::from_curve(&curve)?.edge()
    };
    make().map_err(|cause| native(Phase::Profile, "tangent meridian", cause))
}

fn revolve_meridian(
    meridian: &Edge,
    [x, y, z]: [f64; 3],
    [dx, dy, dz]: [f64; 3],
) -> Result<(BRepPrimAPIMakeRevol, Shape, Shape), EvaluationFailure> {
    let direction = Direction3::new(dx, dy, dz)
        .map_err(|cause| native(Phase::Profile, "section axis", cause))?;
    let axis = Axis1::new(Point3::new(x, y, z), direction);
    let mut revolved = BRepPrimAPIMakeRevol::full(meridian.as_ref(), axis, true)
        .map_err(|cause| native(Phase::Loft, "conditioned surface", cause))?;
    let wall = revolved
        .shape()
        .cloned()
        .map_err(|cause| native(Phase::Loft, "conditioned wall", cause))?;
    let shape =
        one_face_shell(&wall).map_err(|cause| native(Phase::Loft, "conditioned shell", cause))?;
    Ok((revolved, wall, shape))
}

fn validate_conditioned_shell(
    shape: &Shape,
    wall: &Shape,
    resolution: PrismResolution,
) -> Result<PrismAchievedTolerance, EvaluationFailure> {
    require_body_kind(shape, false)?;
    crate::kernel::checked_shape::require_geometry(shape, "conditioned Loft result")?;
    let achieved = crate::kernel::checked_shape::measured_tolerances(
        shape,
        resolution.maximum_tolerance,
        "loft",
    )?;
    verify_faces(shape, &[wall])?;
    Ok(achieved)
}

fn conditioned_surface_trims(
    revolved: &mut BRepPrimAPIMakeRevol,
    meridian: &Edge,
    shape: &Shape,
) -> Result<[Shape; 2], EvaluationFailure> {
    let [first, last] = [
        topexp::first_vertex(meridian, true),
        topexp::last_vertex(meridian, true),
    ];
    let trims = [
        generated_trim(revolved, first.as_ref())?,
        generated_trim(revolved, last.as_ref())?,
    ];
    surface_trims(shape, trims.each_ref())
}

fn axis_for_sections(
    first: &ResolvedLoftCircle,
    last: &ResolvedLoftCircle,
    separation: f64,
    tolerance: f64,
) -> Result<[f64; 3], EvaluationFailure> {
    let delta: [f64; 3] = std::array::from_fn(|i| last.center[i] - first.center[i]);
    if separation <= tolerance
        || off_axis_dist(delta, first.normal).max(off_axis_dist(delta, last.normal)) > tolerance
    {
        let msg = "A weighted Loft takeoff requires separate, coaxial circular sections.".into();
        return Err(Phase::Profile.refused(Kind::Unsupported, Entity::Body, msg));
    }
    Ok(delta.map(|component| component / separation))
}

fn off_axis_dist(delta: [f64; 3], normal: [f64; 3]) -> f64 {
    let proj: f64 = delta.into_iter().zip(normal).map(|(a, b)| a * b).sum();
    delta
        .into_iter()
        .zip(normal)
        .map(|(o, d)| o - proj * d)
        .fold(0.0_f64, f64::hypot)
}

fn one_face_shell(face: &Shape) -> Result<Shape, Failure> {
    let mut shell = Shell::default();
    let builder = Builder;
    builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    builder.add(&mut shape, face)?;
    Ok(shape)
}

fn generated_trim(
    revolved: &mut BRepPrimAPIMakeRevol,
    vertex: &Shape,
) -> Result<Shape, EvaluationFailure> {
    let generated = revolved
        .generated(vertex)
        .map_err(|cause| native(Phase::History, "conditioned section trim", cause))?;
    generated
        .first()
        .filter(|_| generated.len() == 1)
        .cloned()
        .ok_or_else(|| history_failure("expected one generated trim per section"))
}
