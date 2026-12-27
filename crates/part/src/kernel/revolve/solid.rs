// SPDX-License-Identifier: GPL-2.0-only
//! Build certified solid and surface revolutions from a resolved sketch region and axis.
use super::{
    RevolveFaceRole, model_axis,
    placement::{place_solid_revolve, place_surface_revolve, rotate_source},
    solid_build::{build_solid_shape, build_surface_shape},
};
use crate::feature::{
    sketch_prism::SketchPrismSelection,
    sketch_revolve::{ResolvedSketchRevolve, SketchRevolveDirection},
};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase, PrismAchievedTolerance, PrismResolution, PrismResolutionPolicy,
    sketch_prism::intersecting::ResolvedRegionList,
};
use crate::sketch::SketchPlane;
use martensite_tkbo::profile_extrusion::PlanarRegion;
use martensite_tkbrep::{brep_tools::outer_wire, topods::Shape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Axis1;
use std::f64::consts::TAU;

pub(super) const FULL_TURN_EPSILON: f64 = 1e-9;

/// A privately constructed revolved solid with verified face lineage.
pub struct RevolveCandidate {
    pub(crate) shape: Shape,
    pub(crate) faces: Vec<(RevolveFaceRole, Shape)>,
    pub(crate) resolution: PrismResolution,
    achieved: PrismAchievedTolerance,
}

/// A privately constructed revolved surface shell with verified face and trim lineage.
pub struct SurfaceRevolveCandidate {
    pub(crate) shell: Shape,
    pub(crate) faces: Vec<(RevolveFaceRole, Shape)>,
    pub(crate) start_trim: Option<Shape>,
    pub(crate) end_trim: Option<Shape>,
    pub(crate) resolution: PrismResolution,
    achieved: PrismAchievedTolerance,
}

impl RevolveCandidate {
    /// Read measured B-rep tolerances. Example: `candidate.achieved_tolerance().edge`.
    pub fn achieved_tolerance(&self) -> PrismAchievedTolerance {
        self.achieved
    }
}

impl SurfaceRevolveCandidate {
    /// Read measured B-rep tolerances. Example: `candidate.achieved_tolerance().edge`.
    pub fn achieved_tolerance(&self) -> PrismAchievedTolerance {
        self.achieved
    }
}

pub(super) struct RevolveSpan {
    pub(super) axis: Axis1,
    pub(super) start_offset: f64,
    pub(super) total_angle: f64,
    pub(super) full: bool,
}

/// Build a checked solid revolution from a resolved sketch profile, axis, and extent.
///
/// # Example
/// ```ignore
/// let candidate = build_revolve(input, policy)?;
/// ```ignore
pub fn build_revolve(
    input: ResolvedSketchRevolve<'_>,
    policy: PrismResolutionPolicy,
) -> Result<RevolveCandidate, EvaluationFailure> {
    let plane = input.sketch.plane;
    let resolution = policy.for_sketch(&input.sketch)?;
    let span = resolve_canonical_span(&input)?;
    let (regions, selection) =
        crate::kernel::sketch_prism::thin_profile::resolve_canonical_revolve_regions(
            &input, resolution,
        )?;
    let region = selected_region(regions.as_deref(), &selection)?;
    let edges = region_edges(region);
    let (profile, edges) =
        rotate_source(region.face().as_ref(), &edges, span.axis, span.start_offset)?;
    let (shape, faces) = build_solid_shape(&profile, &edges, &span)?;
    let (shape, faces) = place_solid_revolve(plane, shape, faces)?;
    checked_candidate(shape, faces, resolution)
}

/// Build a checked surface revolution shell from the profile's outer wire.
///
/// # Example
/// ```ignore
/// let candidate = build_surface_revolve(input, policy)?;
/// ```ignore
pub fn build_surface_revolve(
    input: ResolvedSketchRevolve<'_>,
    policy: PrismResolutionPolicy,
) -> Result<SurfaceRevolveCandidate, EvaluationFailure> {
    let plane = input.sketch.plane;
    let resolution = policy.for_sketch(&input.sketch)?;
    let span = resolve_canonical_span(&input)?;
    let (regions, selection) =
        crate::kernel::sketch_prism::thin_profile::resolve_canonical_revolve_regions(
            &input, resolution,
        )?;
    let region = selected_region(regions.as_deref(), &selection)?;
    let wire = surface_outer_wire(region)?;
    let edges = region_edges(region);
    let (profile, edges) = rotate_source(wire.as_ref(), &edges, span.axis, span.start_offset)?;
    let (shell, faces, start, end) = build_surface_shape(&profile, &edges, &span)?;
    let (shell, faces, start, end) = place_surface_revolve(plane, shell, faces, start, end)?;
    checked_surface_candidate(shell, faces, (start, end), resolution)
}

fn surface_outer_wire(
    region: &PlanarRegion,
) -> Result<martensite_tkbrep::topods::Wire, EvaluationFailure> {
    outer_wire(region.face()).map_err(|cause| {
        let msg = "surface revolve: expected closed profile wire".into();
        Phase::Profile.native(Entity::Body, msg, cause)
    })
}

fn resolve_canonical_span(
    input: &ResolvedSketchRevolve<'_>,
) -> Result<RevolveSpan, EvaluationFailure> {
    resolve_span(
        SketchPlane::xy(),
        input.axis,
        (input.angle, input.second_angle),
        input.full,
        input.direction,
    )
}

fn region_edges(region: &PlanarRegion) -> Vec<(u64, Shape)> {
    region
        .edges()
        .iter()
        .map(|(id, edge)| (id.0, edge.as_ref().clone()))
        .collect()
}

fn checked_surface_candidate(
    shell: Shape,
    faces: Vec<(RevolveFaceRole, Shape)>,
    (start_trim, end_trim): (Option<Shape>, Option<Shape>),
    resolution: PrismResolution,
) -> Result<SurfaceRevolveCandidate, EvaluationFailure> {
    require_surface_shell(&shell)?;
    let achieved = validate_revolve_geometry(&shell, resolution, "surface revolve")?;
    Ok(SurfaceRevolveCandidate {
        shell,
        faces,
        start_trim,
        end_trim,
        resolution,
        achieved,
    })
}

fn require_surface_shell(shell: &Shape) -> Result<(), EvaluationFailure> {
    let kind = shape_kind(shell, "surface revolve", "shell")?;
    if !matches!(kind, ShapeEnum::Shell | ShapeEnum::Face) {
        return Err(Phase::Prism.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("surface revolve result {kind:?}: expected a shell"),
        ));
    }
    Ok(())
}

fn shape_kind(
    shape: &Shape,
    context: &str,
    expected: &str,
) -> Result<ShapeEnum, EvaluationFailure> {
    shape.shape_type().map_err(|cause| {
        Phase::Prism.native(
            Entity::Body,
            format!("{context}: expected {expected} type"),
            cause,
        )
    })
}

fn validate_revolve_geometry(
    shape: &Shape,
    resolution: PrismResolution,
    label: &str,
) -> Result<PrismAchievedTolerance, EvaluationFailure> {
    crate::kernel::checked_shape::require_geometry(shape, label)?;
    crate::kernel::checked_shape::measured_tolerances(shape, resolution.maximum_tolerance, label)
}

fn resolve_span(
    plane: crate::sketch::SketchPlane,
    endpoints: [[f64; 2]; 2],
    (angle, second_angle): (f64, Option<f64>),
    full: bool,
    direction: SketchRevolveDirection,
) -> Result<RevolveSpan, EvaluationFailure> {
    let axis = resolve_revolve_axis(plane, endpoints)?;
    if full {
        return Ok(span_from_total(axis, 0., TAU));
    }
    require_primary_angle(angle)?;
    match direction {
        SketchRevolveDirection::Positive => Ok(span_from_total(axis, 0., angle)),
        SketchRevolveDirection::Negative => Ok(span_from_total(axis.reversed(), 0., angle)),
        SketchRevolveDirection::Symmetric => Ok(span_from_total(axis, -0.5 * angle, angle)),
        SketchRevolveDirection::Asymmetric => resolve_asymmetric_span(axis, angle, second_angle),
    }
}

fn resolve_revolve_axis(
    plane: crate::sketch::SketchPlane,
    endpoints: [[f64; 2]; 2],
) -> Result<Axis1, EvaluationFailure> {
    if endpoints.iter().flatten().any(|v| !v.is_finite()) || endpoints[0] == endpoints[1] {
        let msg =
            format!("revolve axis {endpoints:?}: expected two distinct finite sketch positions");
        return Err(Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg));
    }
    model_axis(plane, endpoints)
}

fn require_primary_angle(angle: f64) -> Result<(), EvaluationFailure> {
    if angle.is_finite() && 0. < angle && angle <= TAU + FULL_TURN_EPSILON {
        return Ok(());
    }
    let msg = format!("revolve angle {angle:?}: expected a finite angle in (0, 2π]");
    Err(Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg))
}

fn resolve_asymmetric_span(
    axis: Axis1,
    angle: f64,
    second_angle: Option<f64>,
) -> Result<RevolveSpan, EvaluationFailure> {
    let second = second_angle
        .ok_or_else(|| input_refused("revolve asymmetric: expected second angle".into()))?;
    if !second.is_finite() || second <= 0. {
        return Err(input_refused(format!(
            "revolve second angle {second:?}: expected a positive finite angle"
        )));
    }
    let total = angle + second;
    if total > TAU + FULL_TURN_EPSILON {
        return Err(input_refused(format!(
            "revolve asymmetric total {total:?}: expected combined angle <= 2π"
        )));
    }
    Ok(span_from_total(axis, -second, total))
}

fn input_refused(msg: String) -> EvaluationFailure {
    Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg)
}

fn span_from_total(axis: Axis1, start_offset: f64, total_angle: f64) -> RevolveSpan {
    let full = (total_angle - TAU).abs() <= FULL_TURN_EPSILON;
    RevolveSpan {
        axis,
        start_offset: if full { 0. } else { start_offset },
        total_angle: if full { TAU } else { total_angle },
        full,
    }
}

fn checked_candidate(
    shape: Shape,
    faces: Vec<(RevolveFaceRole, Shape)>,
    resolution: PrismResolution,
) -> Result<RevolveCandidate, EvaluationFailure> {
    let kind = shape_kind(&shape, "revolve result", "body")?;
    if kind != ShapeEnum::Solid {
        let msg = format!("revolve result {kind:?}: expected a solid");
        return Err(Phase::Prism.refused(Kind::InvalidResult, Entity::Body, msg));
    }
    let achieved = validate_revolve_geometry(&shape, resolution, "revolve")?;
    Ok(RevolveCandidate {
        shape,
        faces,
        resolution,
        achieved,
    })
}

fn selected_region<'a>(
    regions: Option<&'a ResolvedRegionList>,
    selection: &SketchPrismSelection,
) -> Result<&'a PlanarRegion, EvaluationFailure> {
    let mut matches = regions
        .into_iter()
        .flat_map(ResolvedRegionList::iter_regions)
        .filter(|region| super::matches_selection(region, selection));
    if let (Some(region), None) = (matches.next(), matches.next()) {
        return Ok(region);
    }
    Err(Phase::Profile.refused(
        Kind::InvalidInput,
        Entity::Body,
        format!(
            "revolve profile {selection:?}: expected one current region with the saved boundary"
        ),
    ))
}
