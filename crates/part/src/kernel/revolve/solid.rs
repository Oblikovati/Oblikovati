// SPDX-License-Identifier: GPL-2.0-only
//! Build certified solid and surface revolutions from a resolved sketch region and axis.
use super::{
    RevolveFaceRole, cap_lineage, model_axis,
    placement::{place_solid_revolve, place_surface_revolve, rotate_source},
    require_completed, require_face, require_face_coverage,
};
use crate::feature::{
    sketch_prism::SketchPrismSelection,
    sketch_revolve::{ResolvedSketchRevolve, SketchRevolveDirection},
};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase, PrismAchievedTolerance, PrismResolution, PrismResolutionPolicy,
    sketch_prism::{intersecting::ResolvedRegionList, regions::resolved_region_list},
};
use crate::sketch::SketchPlane;
use martensite_tkbo::profile_extrusion::PlanarRegion;
use martensite_tkbrep::{brep_tools::outer_wire, topods::Shape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Axis1;
use martensite_tkprim::{
    brep_prim_api::{BRepPrimAPIMakeRevol, BRepPrimAPIMakeSweep},
    brep_sweep::BRepSweepRevol,
};
use martensite_tktopalgo::{brep_builder_api::BRepBuilderAPIMakeShape, brep_lib};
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

struct RevolveSpan {
    axis: Axis1,
    start_offset: f64,
    total_angle: f64,
    full: bool,
}

/// Build a checked solid revolution from a resolved sketch profile, axis, and extent.
///
/// # Example
/// ```ignore
/// let candidate = build_revolve(input, policy)?;
/// ```
pub fn build_revolve(
    input: ResolvedSketchRevolve<'_>,
    policy: PrismResolutionPolicy,
) -> Result<RevolveCandidate, EvaluationFailure> {
    let plane = input.sketch.plane;
    let resolution = policy.for_sketch(&input.sketch)?;
    let span = resolve_canonical_span(&input)?;
    let regions = canonical_regions(input.sketch, resolution)?;
    let region = selected_region(regions.as_deref(), input.selection)?;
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
/// ```
pub fn build_surface_revolve(
    input: ResolvedSketchRevolve<'_>,
    policy: PrismResolutionPolicy,
) -> Result<SurfaceRevolveCandidate, EvaluationFailure> {
    let plane = input.sketch.plane;
    let resolution = policy.for_sketch(&input.sketch)?;
    let span = resolve_canonical_span(&input)?;
    let regions = canonical_regions(input.sketch, resolution)?;
    let region = selected_region(regions.as_deref(), input.selection)?;
    let wire = outer_wire(region.face()).map_err(|cause| {
        Phase::Profile.native(
            Entity::Body,
            "surface revolve: expected closed profile wire".into(),
            cause,
        )
    })?;
    let edges = region_edges(region);
    let (profile, edges) = rotate_source(wire.as_ref(), &edges, span.axis, span.start_offset)?;
    let (shell, faces, start_trim, end_trim) = build_surface_shape(&profile, &edges, &span)?;
    let (shell, faces, start_trim, end_trim) =
        place_surface_revolve(plane, shell, faces, start_trim, end_trim)?;
    checked_surface_candidate(shell, faces, start_trim, end_trim, resolution)
}

fn canonical_regions(
    mut sketch: crate::history::ResolvedDocumentSketch<'_>,
    resolution: PrismResolution,
) -> Result<Option<std::sync::Arc<ResolvedRegionList>>, EvaluationFailure> {
    // Certify in canonical XY so tilted-plane profiles avoid self-join declines (#4212, #4355).
    sketch.plane = SketchPlane::xy();
    resolved_region_list(sketch, PrismResolutionPolicy::Fixed(resolution))
}

fn resolve_canonical_span(
    input: &ResolvedSketchRevolve<'_>,
) -> Result<RevolveSpan, EvaluationFailure> {
    resolve_span(
        SketchPlane::xy(),
        input.axis,
        input.angle,
        input.second_angle,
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

fn build_solid_shape(
    profile: &Shape,
    edges: &[(u64, Shape)],
    span: &RevolveSpan,
) -> Result<(Shape, Vec<(RevolveFaceRole, Shape)>), EvaluationFailure> {
    if span.full {
        return build_full_shape(profile, edges, span.axis, true);
    }
    build_partial_solid(profile, edges, span.axis, span.total_angle)
}

fn build_surface_shape(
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

fn checked_surface_candidate(
    shell: Shape,
    faces: Vec<(RevolveFaceRole, Shape)>,
    start_trim: Option<Shape>,
    end_trim: Option<Shape>,
    resolution: PrismResolution,
) -> Result<SurfaceRevolveCandidate, EvaluationFailure> {
    let kind = shape_kind(&shell, "surface revolve", "shell")?;
    if !matches!(kind, ShapeEnum::Shell | ShapeEnum::Face) {
        return Err(Phase::Prism.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("surface revolve result {kind:?}: expected a shell"),
        ));
    }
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
    angle: f64,
    second_angle: Option<f64>,
    full: bool,
    direction: SketchRevolveDirection,
) -> Result<RevolveSpan, EvaluationFailure> {
    if endpoints.iter().flatten().any(|value| !value.is_finite()) || endpoints[0] == endpoints[1] {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            format!("revolve axis {endpoints:?}: expected two distinct finite sketch positions"),
        ));
    }
    let axis = model_axis(plane, endpoints)?;
    if full {
        return Ok(RevolveSpan {
            axis,
            start_offset: 0.,
            total_angle: TAU,
            full: true,
        });
    }
    if !angle.is_finite() || !(0. < angle && angle <= TAU + FULL_TURN_EPSILON) {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            format!("revolve angle {angle:?}: expected a finite angle in (0, 2π]"),
        ));
    }
    match direction {
        SketchRevolveDirection::Positive => Ok(span_from_total(axis, 0., angle)),
        SketchRevolveDirection::Negative => Ok(span_from_total(axis.reversed(), 0., angle)),
        SketchRevolveDirection::Symmetric => Ok(span_from_total(axis, -0.5 * angle, angle)),
        SketchRevolveDirection::Asymmetric => {
            let second = second_angle.ok_or_else(|| {
                Phase::Input.refused(
                    Kind::InvalidInput,
                    Entity::Body,
                    "revolve asymmetric: expected second angle".into(),
                )
            })?;
            if !second.is_finite() || second <= 0. {
                return Err(Phase::Input.refused(
                    Kind::InvalidInput,
                    Entity::Body,
                    format!("revolve second angle {second:?}: expected a positive finite angle"),
                ));
            }
            let total = angle + second;
            if total > TAU + FULL_TURN_EPSILON {
                return Err(Phase::Input.refused(
                    Kind::InvalidInput,
                    Entity::Body,
                    format!("revolve asymmetric total {total:?}: expected combined angle <= 2π"),
                ));
            }
            Ok(span_from_total(axis, -second, total))
        }
    }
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

fn build_full_shape(
    profile: &Shape,
    edges: &[(u64, Shape)],
    axis: Axis1,
    is_solid: bool,
) -> Result<(Shape, Vec<(RevolveFaceRole, Shape)>), EvaluationFailure> {
    let validator = BRepPrimAPIMakeRevol::full(profile, axis, false).map_err(|cause| {
        Phase::Prism.native(
            Entity::Body,
            "revolve full: expected valid revolution".into(),
            cause,
        )
    })?;
    require_completed(&validator, TAU)?;
    let mut sweep = BRepSweepRevol::full(profile, axis, false).map_err(|cause| {
        Phase::Prism.native(Entity::Body, "revolve full: expected sweep".into(), cause)
    })?;
    let shape = sweep.shape().map_err(|cause| {
        Phase::Prism.native(Entity::Body, "revolve full: expected shape".into(), cause)
    })?;
    brep_lib::update_inner_tolerances(&shape).map_err(|cause| {
        Phase::Validation.native(
            Entity::Body,
            "revolve full: expected updated tolerances".into(),
            cause,
        )
    })?;
    let mut faces = Vec::new();
    for (curve, edge) in edges {
        let generated = sweep.shape_of(edge).map_err(|cause| {
            Phase::History.native(
                Entity::Edge(*curve),
                format!("revolve edge {curve}: expected sweep history"),
                cause,
            )
        })?;
        if generated.is_null() {
            continue;
        }
        if !is_solid && generated.shape_type().ok() != Some(ShapeEnum::Face) {
            continue;
        }
        faces.push((
            RevolveFaceRole::ProfileEdge(*curve),
            require_face(generated, "revolve full side")?,
        ));
    }
    require_face_coverage(&shape, &faces)?;
    Ok((shape, faces))
}

fn build_partial_solid(
    profile: &Shape,
    edges: &[(u64, Shape)],
    axis: Axis1,
    angle: f64,
) -> Result<(Shape, Vec<(RevolveFaceRole, Shape)>), EvaluationFailure> {
    let mut maker = BRepPrimAPIMakeRevol::new(profile, axis, angle, false).map_err(|cause| {
        Phase::Prism.native(
            Entity::Body,
            format!("revolve angle {angle:?}: expected constructed solid"),
            cause,
        )
    })?;
    require_completed(&maker, angle)?;
    let shape = maker.shape().cloned().map_err(|cause| {
        Phase::Prism.native(Entity::Body, "revolve result: expected shape".into(), cause)
    })?;
    let mut faces = cap_lineage(&mut maker)?;
    collect_partial_side_faces(&mut maker, edges, &mut faces)?;
    require_face_coverage(&shape, &faces)?;
    Ok((shape, faces))
}

type PartialSurfaceParts = (
    Shape,
    Vec<(RevolveFaceRole, Shape)>,
    Option<Shape>,
    Option<Shape>,
);

fn build_partial_surface(
    profile: &Shape,
    edges: &[(u64, Shape)],
    axis: Axis1,
    angle: f64,
) -> Result<PartialSurfaceParts, EvaluationFailure> {
    let mut maker = BRepPrimAPIMakeRevol::new(profile, axis, angle, false).map_err(|cause| {
        Phase::Prism.native(
            Entity::Body,
            format!("surface revolve angle {angle:?}: expected constructed shell"),
            cause,
        )
    })?;
    require_completed(&maker, angle)?;
    let shell = maker.shape().cloned().map_err(|cause| {
        Phase::Prism.native(
            Entity::Body,
            "surface revolve: expected shell".into(),
            cause,
        )
    })?;
    let mut faces = Vec::new();
    collect_partial_side_faces(&mut maker, edges, &mut faces)?;
    require_face_coverage(&shell, &faces)?;
    let start = maker.first_shape().map_err(|cause| {
        Phase::History.native(Entity::Body, "surface revolve start trim".into(), cause)
    })?;
    let end = maker.last_shape().map_err(|cause| {
        Phase::History.native(Entity::Body, "surface revolve end trim".into(), cause)
    })?;
    Ok((shell, faces, Some(start), Some(end)))
}

fn collect_partial_side_faces(
    maker: &mut BRepPrimAPIMakeRevol,
    edges: &[(u64, Shape)],
    faces: &mut Vec<(RevolveFaceRole, Shape)>,
) -> Result<(), EvaluationFailure> {
    for (curve, edge) in edges {
        let generated = maker.generated(edge).map_err(|cause| {
            Phase::History.native(
                Entity::Edge(*curve),
                format!("revolve edge {curve}: expected generated face"),
                cause,
            )
        })?;
        let face_list: Vec<_> = generated
            .iter()
            .filter(|shape| shape.shape_type().ok() == Some(ShapeEnum::Face))
            .cloned()
            .collect();
        match face_list.len() {
            0 => continue,
            1 => faces.push((
                RevolveFaceRole::ProfileEdge(*curve),
                require_face(face_list[0].clone(), "revolve side")?,
            )),
            count => {
                return Err(Phase::History.refused(
                    Kind::IncompleteHistory,
                    Entity::Edge(*curve),
                    format!("revolve edge {curve} generated {count} faces: expected 0 or 1"),
                ));
            }
        }
    }
    Ok(())
}

fn checked_candidate(
    shape: Shape,
    faces: Vec<(RevolveFaceRole, Shape)>,
    resolution: PrismResolution,
) -> Result<RevolveCandidate, EvaluationFailure> {
    let kind = shape_kind(&shape, "revolve result", "body")?;
    if kind != ShapeEnum::Solid {
        return Err(Phase::Prism.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("revolve result {kind:?}: expected a solid"),
        ));
    }
    crate::kernel::checked_shape::require_geometry(&shape, "revolve result")?;
    let achieved = crate::kernel::checked_shape::measured_tolerances(
        &shape,
        resolution.maximum_tolerance,
        "revolve",
    )?;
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
