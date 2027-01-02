// SPDX-License-Identifier: GPL-2.0-only
//! Build certified helical and spiral Coil solids from a resolved sketch profile and axis.
mod spine;

use crate::feature::{sketch_coil::ResolvedSketchCoil, sketch_prism::SketchPrismSelection};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase, PrismAchievedTolerance, PrismResolution, PrismResolutionPolicy,
    checked_shape::measured_tolerances, sketch_prism::regions::resolved_regions,
};
use martensite_tkbo::profile_extrusion::{PlanarRegion, PlanarRegionSet};
use martensite_tkbrep::{
    brep_tools::outer_wire,
    topexp::Explorer,
    topods::{Shape, Wire},
};
use martensite_tkernel::{message::ProgressRange, standard::Failure};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::Direction3;
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIMakePipeShell;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeSweep;
use martensite_tktopalgo::{brep_builder_api::BRepBuilderAPIMakeShape, brep_gprop::BRepGProp};
use spine::{CoilRailSpec, build_spine_wire, rail_spec, total_coil_turns};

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
    let achieved = measured_tolerances(&shape, resolution.maximum_tolerance, "coil")?;
    let faces = face_history(pipe, region)?;
    verify_faces(&shape, &faces)?;
    Ok(CoilCandidate {
        shape,
        faces,
        resolution,
        achieved,
    })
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
    configure_coil_pipe_precision(&mut pipe, spec, resolution);
    Ok(pipe)
}

fn configure_coil_pipe_precision(
    pipe: &mut BRepOffsetAPIMakePipeShell,
    spec: &CoilRailSpec,
    resolution: PrismResolution,
) {
    let tol3d = (resolution.maximum_tolerance * 0.1).clamp(
        crate::tolerances::CONFUSION_TOL,
        crate::tolerances::PLANARITY_SEW_TOL,
    );
    pipe.set_tolerance(tol3d, tol3d, crate::tolerances::SWEEP_ANGULAR_TOL);
    let max_segments =
        ((total_coil_turns(spec) * PIPE_SEGMENTS_PER_TURN).ceil() as i32).max(MIN_PIPE_SEGMENTS);
    pipe.set_max_segments(max_segments);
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

fn profile_centroid(region: &PlanarRegion) -> Result<[f64; 3], EvaluationFailure> {
    let mut props = GProps::default();
    BRepGProp::surface_properties(region.face().as_ref(), &mut props, false, false)
        .map_err(|cause| coil_failure("expected profile area properties", cause))?;
    let p = props.centre_of_mass();
    Ok([p.x(), p.y(), p.z()])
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
        faces.push((
            CoilFaceRole::Side(curve.0),
            side_face_for_edge(pipe, curve.0, edge.as_ref())?,
        ));
    }
    Ok(faces)
}

fn side_face_for_edge(
    pipe: &mut BRepOffsetAPIMakePipeShell,
    curve_id: u64,
    edge: &Shape,
) -> Result<Shape, EvaluationFailure> {
    let generated = pipe
        .generated(edge)
        .map_err(|cause| history_failure(Entity::SketchEntity(curve_id), cause))?;
    generated
        .first()
        .filter(|_| generated.len() == 1)
        .cloned()
        .ok_or_else(|| {
            Phase::History.refused(
                Kind::IncompleteHistory,
                Entity::SketchEntity(curve_id),
                "coil: expected one side face per profile edge".into(),
            )
        })
}

fn verify_faces(shape: &Shape, sources: &[(CoilFaceRole, Shape)]) -> Result<(), EvaluationFailure> {
    let actual: Vec<_> = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| history_failure(Entity::Body, cause))?
        .collect();
    if faces_match_roles(&actual, sources) {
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

fn faces_match_roles(actual: &[Shape], sources: &[(CoilFaceRole, Shape)]) -> bool {
    actual.len() == sources.len()
        && actual.iter().all(|face| {
            sources
                .iter()
                .filter(|(_, candidate)| candidate.is_same(face))
                .count()
                == 1
        })
}

pub(super) fn coil_failure(message: &str, cause: Failure) -> EvaluationFailure {
    Phase::Sweep.native(Entity::Body, format!("coil: {message}"), cause)
}

fn history_failure(entity: Entity, cause: Failure) -> EvaluationFailure {
    Phase::History.native(
        entity,
        "coil: expected source-to-result face history".into(),
        cause,
    )
}
