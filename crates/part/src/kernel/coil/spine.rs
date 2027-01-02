// SPDX-License-Identifier: GPL-2.0-only
//! Helical and spiral spine-wire construction for Coil sweeps.
use super::coil_failure;
use crate::feature::sketch_coil::{CoilHandedness, ResolvedSketchCoil};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase,
};
use martensite_tkbrep::topods::Wire;
use martensite_tkernel::{
    ncollection::{Array1, HArray1},
    standard::Handle,
};
use martensite_tkg3d::geom::GeomCurve;
use martensite_tkgeomalgo::geom_api::Interpolate;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeWire};
use std::f64::consts::TAU;

pub(super) struct CoilRailSpec {
    pub(super) axis_origin: [f64; 3],
    pub(super) axis_direction: [f64; 3],
    pub(super) pitch: f64,
    pub(super) revolutions: f64,
    pub(super) taper: f64,
    pub(super) spiral: bool,
    pub(super) handedness: CoilHandedness,
    pub(super) start_end: Option<(f64, f64)>,
    pub(super) end_end: Option<(f64, f64)>,
}

#[derive(Clone, Copy)]
struct HelixFrame {
    origin: [f64; 3],
    axis: [f64; 3],
    radial_u: [f64; 3],
    radial_v: [f64; 3],
}

impl HelixFrame {
    fn point(self, r: f64, theta: f64, rise: f64) -> Point3 {
        let (c, s) = (theta.cos(), theta.sin());
        let [o, u, v, a] = [self.origin, self.radial_u, self.radial_v, self.axis];
        Point3::new(
            o[0] + r * (c * u[0] + s * v[0]) + rise * a[0],
            o[1] + r * (c * u[1] + s * v[1]) + rise * a[1],
            o[2] + r * (c * u[2] + s * v[2]) + rise * a[2],
        )
    }
}

#[derive(Clone, Copy)]
struct HelixSampleParams {
    radius: f64,
    sense: f64,
    tolerance: f64,
}

const RAIL_STEPS_PER_TURN: f64 = 48.0;
const MIN_RAIL_STEPS: usize = 16;

pub(super) fn rail_spec(input: &ResolvedSketchCoil<'_>) -> CoilRailSpec {
    CoilRailSpec {
        axis_origin: input.axis_origin,
        axis_direction: input.axis_direction,
        pitch: input.pitch,
        revolutions: input.revolutions,
        taper: input.taper,
        spiral: input.spiral,
        handedness: input.handedness,
        start_end: input.start_end,
        end_end: input.end_end,
    }
}

pub(super) fn total_coil_turns(spec: &CoilRailSpec) -> f64 {
    let (start_flat, start_trans) = end_turns(spec.start_end);
    let (end_flat, end_trans) = end_turns(spec.end_end);
    start_flat + start_trans + spec.revolutions + end_trans + end_flat
}

fn end_turns(end: Option<(f64, f64)>) -> (f64, f64) {
    end.map(|(f, t)| (f / TAU, t / TAU)).unwrap_or((0.0, 0.0))
}

pub(super) fn build_spine_wire(
    spec: &CoilRailSpec,
    centroid: [f64; 3],
    tolerance: f64,
) -> Result<Wire, EvaluationFailure> {
    let (frame, params) = build_helix_frame(spec, centroid, tolerance)?;
    let points = sample_rail_points(spec, frame, params)?;
    let arr = points_to_array1(points)?;
    interpolate_spine_wire(arr)
}

fn build_helix_frame(
    spec: &CoilRailSpec,
    centroid: [f64; 3],
    tolerance: f64,
) -> Result<(HelixFrame, HelixSampleParams), EvaluationFailure> {
    let (origin, axis) = (spec.axis_origin, spec.axis_direction);
    let along = (0..3)
        .map(|i| (centroid[i] - origin[i]) * axis[i])
        .sum::<f64>();
    let foot = std::array::from_fn(|i| origin[i] + along * axis[i]);
    let radial = std::array::from_fn(|i| centroid[i] - foot[i]);
    let r0 = radial.into_iter().fold(0.0_f64, f64::hypot);
    if !r0.is_finite() || r0 <= tolerance {
        let msg = "coil profile centroid lies on the coil axis".into();
        return Err(Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg));
    }
    Ok(assemble_helix_frame(spec, foot, radial, r0, tolerance))
}

fn assemble_helix_frame(
    spec: &CoilRailSpec,
    origin: [f64; 3],
    radial: [f64; 3],
    radius: f64,
    tolerance: f64,
) -> (HelixFrame, HelixSampleParams) {
    let radial_u = radial.map(|c| c / radius);
    let frame = make_helix_frame(origin, spec.axis_direction, radial_u);
    let params = make_sample_params(radius, spec.handedness, tolerance);
    (frame, params)
}

fn make_sample_params(
    radius: f64,
    handedness: CoilHandedness,
    tolerance: f64,
) -> HelixSampleParams {
    let sense = match handedness {
        CoilHandedness::Right => 1.0,
        CoilHandedness::Left => -1.0,
    };
    HelixSampleParams {
        radius,
        sense,
        tolerance,
    }
}

fn make_helix_frame(origin: [f64; 3], axis: [f64; 3], radial_u: [f64; 3]) -> HelixFrame {
    let radial_v = cross3(axis, radial_u);
    HelixFrame {
        origin,
        axis,
        radial_u,
        radial_v,
    }
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn points_to_array1(points: Vec<Point3>) -> Result<Array1<'static, Point3>, EvaluationFailure> {
    let n = i32::try_from(points.len()).map_err(|_| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            "coil spine sample overflow".into(),
        )
    })?;
    let mut arr = Array1::with_bounds(1, n).map_err(|cause| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            format!("coil spine point array: {cause:?}"),
        )
    })?;
    for (index, pt) in points.into_iter().enumerate() {
        arr[(index + 1) as i32] = pt;
    }
    Ok(arr)
}

fn interpolate_spine_wire(arr: Array1<'static, Point3>) -> Result<Wire, EvaluationFailure> {
    let curve = interpolate_spine_curve(arr)?;
    let edge = BRepBuilderAPIMakeEdge::from_curve(&curve)
        .and_then(|maker| maker.edge())
        .map_err(|cause| coil_failure("expected coil spine edge", cause))?;
    BRepBuilderAPIMakeWire::from_edge(&edge)
        .and_then(|maker| maker.wire())
        .map_err(|cause| coil_failure("expected coil spine wire", cause))
}

fn interpolate_spine_curve(
    arr: Array1<'static, Point3>,
) -> Result<Handle<dyn GeomCurve>, EvaluationFailure> {
    let pts = Handle::new(HArray1::from_owned(arr));
    let mut interp = Interpolate::new(&pts, false, crate::tolerances::CONFUSION_TOL)
        .map_err(|cause| coil_failure("expected spine spline interpolator", cause))?;
    interp
        .perform()
        .map_err(|cause| coil_failure("expected spine spline interpolation", cause))?;
    Ok(interp
        .curve()
        .map_err(|cause| coil_failure("expected interpolated coil curve", cause))?
        .clone()
        .upcast())
}

fn sample_rail_points(
    spec: &CoilRailSpec,
    frame: HelixFrame,
    params: HelixSampleParams,
) -> Result<Vec<Point3>, EvaluationFailure> {
    let total_turns = total_coil_turns(spec);
    let steps = ((total_turns * RAIL_STEPS_PER_TURN).ceil() as usize).max(MIN_RAIL_STEPS);
    let dt = total_turns / steps as f64;
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f64 * dt;
        let advance = exact_advance_at(spec, t);
        points.push(rail_point_at(spec, frame, params, t, advance)?);
    }
    Ok(points)
}

fn exact_advance_at(spec: &CoilRailSpec, t: f64) -> f64 {
    let (start_flat, start_trans) = end_turns(spec.start_end);
    let (_, end_trans) = end_turns(spec.end_end);
    let body_start = start_flat + start_trans;
    let body_end = body_start + spec.revolutions;
    // Analytic integral of piecewise-linear pitch(tau) over [0, t] avoids the
    // t=0 <= start_flat half-step drop and trapezoidal end-transition error (#4359).
    let ramp_in = transition_ramp(spec.pitch, t - start_flat, start_trans, true);
    let body = spec.pitch * (t.min(body_end) - body_start).max(0.0);
    let ramp_out = transition_ramp(spec.pitch, t - body_end, end_trans, false);
    ramp_in + body + ramp_out
}

fn transition_ramp(pitch: f64, dt: f64, span: f64, rising: bool) -> f64 {
    if span <= 0.0 || dt <= 0.0 {
        return 0.0;
    }
    let u = dt.min(span);
    let quad = 0.5 * u * u / span;
    pitch * if rising { quad } else { u - quad }
}

fn rail_point_at(
    spec: &CoilRailSpec,
    frame: HelixFrame,
    params: HelixSampleParams,
    t: f64,
    advance: f64,
) -> Result<Point3, EvaluationFailure> {
    let theta = params.sense * TAU * t;
    let (rise, radial_delta) = if spec.spiral {
        (0.0, advance)
    } else {
        (advance, advance * spec.taper.tan())
    };
    let r = params.radius + radial_delta;
    if !r.is_finite() || r <= params.tolerance {
        let msg = format!("coil taper collapses radius at turn {t:.2}");
        return Err(Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg));
    }
    Ok(frame.point(r, theta, rise))
}
