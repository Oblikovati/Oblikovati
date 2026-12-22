// SPDX-License-Identifier: GPL-2.0-only
//! Build certified helical and spiral Coil solids from a resolved sketch profile and axis.
use crate::feature::{
    sketch_coil::{CoilHandedness, ResolvedSketchCoil},
    sketch_prism::SketchPrismSelection,
};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase, PrismAchievedTolerance, PrismResolution, PrismResolutionPolicy,
    sketch_prism::regions::resolved_regions,
};
use martensite_tkbo::profile_extrusion::{PlanarRegion, PlanarRegionSet};
use martensite_tkbrep::{
    brep_tools::outer_wire,
    topexp::Explorer,
    topods::{Shape, Wire},
};
use martensite_tkernel::{
    message::ProgressRange,
    ncollection::{Array1, HArray1},
    standard::{Failure, Handle},
};
use martensite_tkg3d::{geom::GeomCurve, top_abs::ShapeEnum};
use martensite_tkgeomalgo::geom_api::Interpolate;
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Direction3, Point3};
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIMakePipeShell;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeSweep;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeShape, BRepBuilderAPIMakeWire},
    brep_gprop::BRepGProp,
};
use std::f64::consts::TAU;

/// Source roles from a native Coil sweep, independent of result enumeration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoilFaceRole {
    Start,
    End,
    Side(u64),
}

/// A privately constructed Coil solid with verified face lineage.
pub struct CoilCandidate {
    pub(crate) shape: Shape,
    pub(crate) faces: Vec<(CoilFaceRole, Shape)>,
    pub(crate) resolution: PrismResolution,
    achieved: PrismAchievedTolerance,
}

impl CoilCandidate {
    /// Read measured B-rep tolerances. Example: `candidate.achieved_tolerance().edge`.
    pub fn achieved_tolerance(&self) -> PrismAchievedTolerance {
        self.achieved
    }
}

struct CoilRailSpec {
    axis_origin: [f64; 3],
    axis_direction: [f64; 3],
    pitch: f64,
    revolutions: f64,
    taper: f64,
    spiral: bool,
    handedness: CoilHandedness,
    start_end: Option<(f64, f64)>,
    end_end: Option<(f64, f64)>,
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
const PIPE_SEGMENTS_PER_TURN: f64 = 32.0;
const MIN_PIPE_SEGMENTS: i32 = 100;

/// Build a checked helical or spiral solid from a resolved Coil recipe.
///
/// # Example
/// ```ignore
/// let candidate = build_coil(resolved, policy)?;
/// ```ignore
pub fn build_coil(
    input: ResolvedSketchCoil<'_>,
    policy: PrismResolutionPolicy,
) -> Result<CoilCandidate, EvaluationFailure> {
    let spec = rail_spec(&input);
    let resolution = policy.for_sketch(&input.sketch)?;
    let regions = resolved_regions(input.sketch, PrismResolutionPolicy::Fixed(resolution))?;
    let region = selected_region(regions.as_ref(), input.selection)?;
    let centroid = profile_centroid(region)?;
    let spine = build_spine_wire(&spec, centroid, resolution.maximum_tolerance)?;
    let profile_wire = profile_outer_wire(region)?;
    let mut pipe = sweep_coil_pipe(&spec, &spine, &profile_wire, resolution)?;
    finalize_coil_candidate(&mut pipe, region, resolution)
}

fn finalize_coil_candidate(
    pipe: &mut BRepOffsetAPIMakePipeShell,
    region: &PlanarRegion,
    resolution: PrismResolution,
) -> Result<CoilCandidate, EvaluationFailure> {
    let shape = close_coil_solid(pipe)?;
    require_solid(&shape)?;
    let achieved = crate::kernel::checked_shape::measured_tolerances(
        &shape,
        resolution.maximum_tolerance,
        "coil",
    )?;
    let faces = face_history(pipe, region)?;
    verify_faces(&shape, &faces)?;
    Ok(CoilCandidate {
        shape,
        faces,
        resolution,
        achieved,
    })
}

fn rail_spec(input: &ResolvedSketchCoil<'_>) -> CoilRailSpec {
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

fn profile_outer_wire(region: &PlanarRegion) -> Result<Wire, EvaluationFailure> {
    outer_wire(region.face()).map_err(|cause| {
        Phase::Profile.native(
            Entity::Body,
            "coil: expected closed outer profile wire".into(),
            cause,
        )
    })
}

fn sweep_coil_pipe(
    spec: &CoilRailSpec,
    spine: &Wire,
    profile_wire: &Wire,
    resolution: PrismResolution,
) -> Result<BRepOffsetAPIMakePipeShell, EvaluationFailure> {
    let mut pipe = init_coil_pipe(spec, spine, resolution)?;
    pipe.add(profile_wire.as_ref(), false, false)
        .map_err(|cause| coil_failure("expected profile section addition", cause))?;
    pipe.build(&ProgressRange::default())
        .map_err(|cause| coil_failure("expected completed coil sweep", cause))?;
    if !pipe.is_done() {
        return Err(Phase::Sweep.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("coil sweep did not complete: {:?}", pipe.get_status()),
        ));
    }
    Ok(pipe)
}

fn init_coil_pipe(
    spec: &CoilRailSpec,
    spine: &Wire,
    resolution: PrismResolution,
) -> Result<BRepOffsetAPIMakePipeShell, EvaluationFailure> {
    let mut pipe = BRepOffsetAPIMakePipeShell::new(spine)
        .map_err(|cause| coil_failure("expected pipe shell builder", cause))?;
    // Constant binormal along the coil axis keeps the swept section in the meridional
    // plane (pure rigid rotation about the axis) with zero Frenet torsion twist (#4359).
    let d = spec.axis_direction;
    let bi_normal = Direction3::new(d[0], d[1], d[2])
        .map_err(|cause| coil_failure("expected unit coil axis direction", cause))?;
    pipe.set_mode_bi_normal(bi_normal)
        .map_err(|cause| coil_failure("expected constant-binormal coil trihedron", cause))?;
    let tol3d = (resolution.maximum_tolerance * 0.1).clamp(
        crate::tolerances::CONFUSION_TOL,
        crate::tolerances::PLANARITY_SEW_TOL,
    );
    pipe.set_tolerance(tol3d, tol3d, crate::tolerances::SWEEP_ANGULAR_TOL);
    let max_segments =
        ((total_coil_turns(spec) * PIPE_SEGMENTS_PER_TURN).ceil() as i32).max(MIN_PIPE_SEGMENTS);
    pipe.set_max_segments(max_segments);
    Ok(pipe)
}

fn close_coil_solid(pipe: &mut BRepOffsetAPIMakePipeShell) -> Result<Shape, EvaluationFailure> {
    let closed = pipe
        .make_solid()
        .map_err(|cause| coil_failure("expected closed coil solid", cause))?;
    if !closed {
        return Err(Phase::Sweep.refused(
            Kind::InvalidResult,
            Entity::Body,
            "coil sweep could not close into a solid".into(),
        ));
    }
    pipe.shape()
        .cloned()
        .map_err(|cause| coil_failure("expected coil solid shape", cause))
}

fn total_coil_turns(spec: &CoilRailSpec) -> f64 {
    let (start_flat, start_trans) = end_turns(spec.start_end);
    let (end_flat, end_trans) = end_turns(spec.end_end);
    start_flat + start_trans + spec.revolutions + end_trans + end_flat
}

fn end_turns(end: Option<(f64, f64)>) -> (f64, f64) {
    end.map(|(f, t)| (f / TAU, t / TAU)).unwrap_or((0.0, 0.0))
}

fn profile_centroid(region: &PlanarRegion) -> Result<[f64; 3], EvaluationFailure> {
    let mut props = GProps::default();
    BRepGProp::surface_properties(region.face().as_ref(), &mut props, false, false)
        .map_err(|cause| coil_failure("expected profile area properties", cause))?;
    let p = props.centre_of_mass();
    Ok([p.x(), p.y(), p.z()])
}

fn build_spine_wire(
    spec: &CoilRailSpec,
    centroid: [f64; 3],
    tolerance: f64,
) -> Result<Wire, EvaluationFailure> {
    let (origin, axis) = (spec.axis_origin, spec.axis_direction);
    let rel: [f64; 3] = std::array::from_fn(|i| centroid[i] - origin[i]);
    let along = rel[0] * axis[0] + rel[1] * axis[1] + rel[2] * axis[2];
    let foot: [f64; 3] = std::array::from_fn(|i| origin[i] + along * axis[i]);
    let radial: [f64; 3] = std::array::from_fn(|i| centroid[i] - foot[i]);
    let r0 = (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2]).sqrt();
    if !r0.is_finite() || r0 <= tolerance {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            "coil profile centroid lies on the coil axis".into(),
        ));
    }
    let radial_u: [f64; 3] = std::array::from_fn(|i| radial[i] / r0);
    let radial_v = [
        axis[1] * radial_u[2] - axis[2] * radial_u[1],
        axis[2] * radial_u[0] - axis[0] * radial_u[2],
        axis[0] * radial_u[1] - axis[1] * radial_u[0],
    ];
    let sense = match spec.handedness {
        CoilHandedness::Right => 1.0,
        CoilHandedness::Left => -1.0,
    };
    let frame = HelixFrame {
        origin: foot,
        axis,
        radial_u,
        radial_v,
    };
    let params = HelixSampleParams {
        radius: r0,
        sense,
        tolerance,
    };
    let points = sample_rail_points(spec, frame, params)?;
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
    let mut interp = Interpolate::new(
        &Handle::new(HArray1::from_owned(arr)),
        false,
        crate::tolerances::CONFUSION_TOL,
    )
    .map_err(|cause| coil_failure("expected spine spline interpolator", cause))?;
    interp
        .perform()
        .map_err(|cause| coil_failure("expected spine spline interpolation", cause))?;
    let curve: Handle<dyn GeomCurve> = interp
        .curve()
        .map_err(|cause| coil_failure("expected interpolated coil curve", cause))?
        .clone()
        .upcast();
    let edge = BRepBuilderAPIMakeEdge::from_curve(&curve)
        .and_then(|maker| maker.edge())
        .map_err(|cause| coil_failure("expected coil spine edge", cause))?;
    BRepBuilderAPIMakeWire::from_edge(&edge)
        .and_then(|maker| maker.wire())
        .map_err(|cause| coil_failure("expected coil spine wire", cause))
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
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            format!("coil taper collapses radius at turn {t:.2}"),
        ));
    }
    Ok(frame.point(r, theta, rise))
}

fn selected_region<'a>(
    regions: Option<&'a PlanarRegionSet>,
    selection: &SketchPrismSelection,
) -> Result<&'a PlanarRegion, EvaluationFailure> {
    let mut matches = regions
        .into_iter()
        .flat_map(|set| set.regions())
        .filter(|region| {
            crate::kernel::sketch_prism::regions::matches_region_selection(region, selection)
        });
    if let (Some(region), None) = (matches.next(), matches.next()) {
        return Ok(region);
    }
    Err(Phase::Profile.refused(
        Kind::InvalidInput,
        Entity::Body,
        format!("coil profile {selection:?}: expected one matching sketch region"),
    ))
}

fn require_solid(shape: &Shape) -> Result<(), EvaluationFailure> {
    let kind = shape
        .shape_type()
        .map_err(|cause| coil_failure("expected body type", cause))?;
    if kind != ShapeEnum::Solid {
        return Err(Phase::Sweep.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("coil result {kind:?}: expected a solid"),
        ));
    }
    crate::kernel::checked_shape::require_geometry(shape, "coil result")
}

fn face_history(
    pipe: &mut BRepOffsetAPIMakePipeShell,
    region: &PlanarRegion,
) -> Result<Vec<(CoilFaceRole, Shape)>, EvaluationFailure> {
    let start = pipe
        .first_shape()
        .map_err(|cause| history_failure(Entity::Body, cause))?;
    let end = pipe
        .last_shape()
        .map_err(|cause| history_failure(Entity::Body, cause))?;
    let mut faces = vec![(CoilFaceRole::Start, start), (CoilFaceRole::End, end)];
    for (curve, edge) in region.edges() {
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
                    "coil: expected one side face per profile edge".into(),
                )
            })?;
        faces.push((CoilFaceRole::Side(curve.0), side.clone()));
    }
    Ok(faces)
}

fn verify_faces(shape: &Shape, sources: &[(CoilFaceRole, Shape)]) -> Result<(), EvaluationFailure> {
    let actual: Vec<_> = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| history_failure(Entity::Body, cause))?
        .collect();
    if actual.len() == sources.len()
        && actual.iter().all(|face| {
            sources
                .iter()
                .filter(|(_, candidate)| candidate.is_same(face))
                .count()
                == 1
        })
    {
        return Ok(());
    }
    Err(Phase::History.refused(
        Kind::IncompleteHistory,
        Entity::Body,
        format!(
            "coil faces {}, source roles {}: expected one unique role per face",
            actual.len(),
            sources.len()
        ),
    ))
}

fn coil_failure(message: &str, cause: Failure) -> EvaluationFailure {
    Phase::Sweep.native(Entity::Body, format!("coil: {message}"), cause)
}

fn history_failure(entity: Entity, cause: Failure) -> EvaluationFailure {
    Phase::History.native(
        entity,
        "coil: expected source-to-result face history".into(),
        cause,
    )
}
