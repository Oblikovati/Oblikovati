// SPDX-License-Identifier: GPL-2.0-only
//! Build a solid from a current sketch region and directed planar path.
mod fixed;
pub(in crate::kernel) mod path;
mod spatial;
mod surface;
mod taper;
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase, PrismAchievedTolerance, PrismResolution, PrismResolutionPolicy,
    ReleaseProbeProperties,
    sketch_prism::{intersecting::ResolvedRegionList, regions::resolved_regions},
};
use crate::{
    feature::{
        sketch_prism::SketchPrismSelection, sketch_sweep::ResolvedSketchSweep,
        thin_feature::ResolvedThinFeature,
    },
    sketch::SketchEntityId,
};
use martensite_tkbo::profile_extrusion::{PlanarRegion, PlanarRegionSet};
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIMakePipe;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeSweep;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
pub use surface::{SurfaceSweepCandidate, build_surface_sweep};

/// Source roles from the native sweep, independent of result enumeration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SweepFaceRole {
    Start,
    End,
    Side {
        profile: SketchEntityId,
        path: SketchEntityId,
    },
}

/// A privately constructed solid with verified face lineage.
pub struct SweepCandidate {
    pub(crate) shape: Shape,
    pub(crate) faces: Vec<(SweepFaceRole, Shape)>,
    pub(crate) resolution: PrismResolution,
    surface_error: f64,
    achieved: PrismAchievedTolerance,
}

impl SweepCandidate {
    /// Integrate the current solid in working units. Example: `candidate.properties()?.volume`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
    pub fn properties(&self) -> Result<ReleaseProbeProperties, EvaluationFailure> {
        crate::kernel::checked_shape::analytic_properties(&self.shape, "sweep result")
    }

    /// List the validated construction roles. Example: `candidate.face_roles().count()`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
    pub fn face_roles(&self) -> impl Iterator<Item = SweepFaceRole> + '_ {
        self.faces.iter().map(|(role, _)| *role)
    }

    /// Report the kernel's surface approximation estimate. Example: `candidate.reported_surface_error()`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
    pub fn reported_surface_error(&self) -> f64 {
        self.surface_error
    }

    /// Read measured B-rep tolerances. Example: `candidate.achieved_tolerance().edge`.
    pub fn achieved_tolerance(&self) -> PrismAchievedTolerance {
        self.achieved
    }
}

/// Build a checked solid with the released path builder. Example: `build_sweep(input, resolution)?`.
pub fn build_sweep(
    input: ResolvedSketchSweep<'_>,
    policy: PrismResolutionPolicy,
) -> Result<SweepCandidate, EvaluationFailure> {
    let resolution = policy.for_sketch(&input.profile)?;
    if let crate::feature::sketch_sweep::ResolvedSweepPath::Spatial(spatial) = input.path {
        return spatial::build_spatial_sweep(input, spatial, resolution);
    }
    if input.orientation == crate::feature::sketch_sweep::SketchSweepOrientation::Fixed {
        let (shape, faces) = fixed::build(input, resolution)?;
        return checked_candidate(shape, faces, 0., resolution);
    }
    if input.twist != 0. {
        taper::require_coaxial_twist(&input, resolution)?;
    }
    if input.taper != 0. {
        return build_tapered_sweep(input, resolution);
    }
    build_planar_sweep(input, resolution)
}

fn build_tapered_sweep(
    input: ResolvedSketchSweep<'_>,
    resolution: PrismResolution,
) -> Result<SweepCandidate, EvaluationFailure> {
    if input.thin_feature.is_some() {
        return Err(Phase::Input.refused(
            Kind::Unsupported,
            Entity::Body,
            format!(
                "sweep taper {} with thin_feature: expected zero taper for thin-feature sweeps",
                input.taper
            ),
        ));
    }
    let (shape, faces) = taper::build(input, resolution)?;
    checked_candidate(shape, faces, 0., resolution)
}

fn build_planar_sweep(
    input: ResolvedSketchSweep<'_>,
    resolution: PrismResolution,
) -> Result<SweepCandidate, EvaluationFailure> {
    let profile_copy = crate::history::ResolvedDocumentSketch {
        sketch: input.profile.sketch,
        plane: input.profile.plane,
        verification: input.profile.verification,
    };
    let Some(planar_path) = input.path.into_planar() else {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            "sweep: expected a planar path sketch".into(),
        ));
    };
    let path = path::build_path(planar_path, input.traversal)?;
    if let Some(thin) = input.thin_feature {
        return build_thin_planar_sweep(&profile_copy, input.boundary, thin, &path, resolution);
    }
    build_solid_planar_sweep(profile_copy, input.boundary, &path, resolution)
}

fn build_solid_planar_sweep(
    profile: crate::history::ResolvedDocumentSketch<'_>,
    boundary: &SketchPrismSelection,
    path: &path::NativePath,
    resolution: PrismResolution,
) -> Result<SweepCandidate, EvaluationFailure> {
    if boundary.holes.is_empty() {
        let profile_path = path::build_path(profile, &boundary.outer)?;
        return spatial::build_planar_pipe_shell(&profile_path, path, resolution);
    }
    let regions = resolved_regions(profile, PrismResolutionPolicy::Fixed(resolution))?;
    let region = selected_region(regions.as_ref(), boundary)?;
    sweep_region_pipe(path, region, resolution)
}

fn build_thin_planar_sweep(
    profile: &crate::history::ResolvedDocumentSketch<'_>,
    boundary: &SketchPrismSelection,
    thin: ResolvedThinFeature,
    path: &path::NativePath,
    resolution: PrismResolution,
) -> Result<SweepCandidate, EvaluationFailure> {
    let (regions, thin_sel) = resolve_thin_region(profile, boundary, thin, resolution)?;
    let region = selected_region_from_list(&regions, &thin_sel)?;
    if thin_sel.holes.is_empty() {
        let profile_path = region_outer_path(region)?;
        return spatial::build_planar_pipe_shell(&profile_path, path, resolution);
    }
    sweep_region_pipe(path, region, resolution)
}

fn resolve_thin_region(
    profile: &crate::history::ResolvedDocumentSketch<'_>,
    boundary: &SketchPrismSelection,
    thin: ResolvedThinFeature,
    resolution: PrismResolution,
) -> Result<(std::sync::Arc<ResolvedRegionList>, SketchPrismSelection), EvaluationFailure> {
    let (raw, _) = crate::kernel::sketch_prism::regions::input::profile(
        profile.sketch.geometry(),
        profile.plane,
    )?;
    let (thin_profile, thin_sel) = crate::kernel::sketch_prism::thin_profile::build_thin_profile(
        &raw,
        boundary,
        thin,
        resolution.kernel(),
    )?;
    let regions = ResolvedRegionList::build(&thin_profile, resolution.kernel())?;
    Ok((regions, thin_sel))
}

fn selected_region_from_list<'a>(
    regions: &'a ResolvedRegionList,
    selection: &SketchPrismSelection,
) -> Result<&'a PlanarRegion, EvaluationFailure> {
    let mut matches = regions
        .iter_regions()
        .into_iter()
        .filter(|region| matches_selection(region, selection));
    if let (Some(region), None) = (matches.next(), matches.next()) {
        return Ok(region);
    }
    Err(Phase::Profile.refused(
        Kind::InvalidInput,
        Entity::Body,
        format!("sweep profile {selection:?}: expected one current region with the saved boundary"),
    ))
}

fn region_outer_path(region: &PlanarRegion) -> Result<path::NativePath, EvaluationFailure> {
    let wire = martensite_tkbrep::brep_tools::outer_wire(region.face()).map_err(|cause| {
        sweep_failure("expected closed outer wire for thin sweep profile", cause)
    })?;
    let edges = region
        .edges()
        .iter()
        .map(|(curve, edge)| {
            martensite_tkbrep::topods::edge(edge.as_ref())
                .map(|owned| (SketchEntityId(curve.0), owned))
                .map_err(|cause| sweep_failure("expected edge in thin sweep profile", cause))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(path::NativePath { wire, edges })
}

fn sweep_region_pipe(
    path: &path::NativePath,
    region: &PlanarRegion,
    resolution: PrismResolution,
) -> Result<SweepCandidate, EvaluationFailure> {
    let mut maker =
        BRepOffsetAPIMakePipe::new(&path.wire, region.face().as_ref()).map_err(|cause| {
            sweep_failure("expected a sweep from the supplied region and path", cause)
        })?;
    let shape = maker
        .shape()
        .cloned()
        .map_err(|cause| sweep_failure("expected a completed sweep", cause))?;
    let surface_error = maker.error_on_surface();
    let faces = face_history(&mut maker, region, path)?;
    checked_candidate(shape, faces, surface_error, resolution)
}

fn checked_candidate(
    shape: Shape,
    faces: Vec<(SweepFaceRole, Shape)>,
    surface_error: f64,
    resolution: PrismResolution,
) -> Result<SweepCandidate, EvaluationFailure> {
    require_solid(&shape)?;
    require_surface_error(surface_error, resolution.maximum_tolerance)?;
    let achieved = crate::kernel::checked_shape::measured_tolerances(
        &shape,
        resolution.maximum_tolerance,
        "sweep",
    )?;
    verify_faces(&shape, &faces)?;
    Ok(SweepCandidate {
        shape,
        faces,
        resolution,
        surface_error,
        achieved,
    })
}

fn selected_region<'a>(
    regions: Option<&'a PlanarRegionSet>,
    selection: &SketchPrismSelection,
) -> Result<&'a PlanarRegion, EvaluationFailure> {
    let mut matches = regions
        .into_iter()
        .flat_map(|regions| regions.regions())
        .filter(|region| matches_selection(region, selection));
    if let (Some(region), None) = (matches.next(), matches.next()) {
        return Ok(region);
    }
    Err(Phase::Profile.refused(
        Kind::InvalidInput,
        Entity::Body,
        format!("sweep profile {selection:?}: expected one current region with the saved boundary"),
    ))
}

fn matches_selection(region: &PlanarRegion, selection: &SketchPrismSelection) -> bool {
    crate::kernel::sketch_prism::regions::matches_region_selection(region, selection)
}

fn require_solid(shape: &Shape) -> Result<(), EvaluationFailure> {
    let kind = shape
        .shape_type()
        .map_err(|cause| sweep_failure("expected body type", cause))?;
    if kind != ShapeEnum::Solid {
        return Err(Phase::Sweep.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("sweep result {kind:?}: expected a solid"),
        ));
    }
    crate::kernel::checked_shape::require_geometry(shape, "sweep result")
}

fn require_surface_error(actual: f64, maximum: f64) -> Result<(), EvaluationFailure> {
    if actual.is_finite() && (0.0..=maximum).contains(&actual) {
        return Ok(());
    }
    Err(Phase::Validation.refused(
        Kind::ToleranceExceeded,
        Entity::Body,
        format!("sweep surface estimate {actual}: expected a finite error in 0..={maximum}"),
    ))
}

fn face_history(
    maker: &mut BRepOffsetAPIMakePipe,
    region: &PlanarRegion,
    path: &path::NativePath,
) -> Result<Vec<(SweepFaceRole, Shape)>, EvaluationFailure> {
    let start = maker
        .first_shape()
        .map_err(|cause| history_failure(Entity::Body, cause))?;
    let end = maker
        .last_shape()
        .map_err(|cause| history_failure(Entity::Body, cause))?;
    let mut faces = vec![(SweepFaceRole::Start, start), (SweepFaceRole::End, end)];
    faces.extend(side_history(maker, region, path)?);
    Ok(faces)
}

fn side_history(
    maker: &mut BRepOffsetAPIMakePipe,
    region: &PlanarRegion,
    path: &path::NativePath,
) -> Result<Vec<(SweepFaceRole, Shape)>, EvaluationFailure> {
    let mut faces = Vec::new();
    for (path_id, spine) in &path.edges {
        for (curve, profile) in region.edges() {
            let side = maker
                .generated_by(spine.as_ref(), profile.as_ref())
                .map_err(|cause| history_failure(Entity::SketchEntity(curve.0), cause))?;
            faces.push((
                SweepFaceRole::Side {
                    profile: SketchEntityId(curve.0),
                    path: *path_id,
                },
                side,
            ));
        }
    }
    Ok(faces)
}

fn verify_faces(
    shape: &Shape,
    sources: &[(SweepFaceRole, Shape)],
) -> Result<(), EvaluationFailure> {
    let actual = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| history_failure(Entity::Body, cause))?
        .collect::<Vec<_>>();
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
            "sweep faces {}, source roles {}: expected one unique role per face",
            actual.len(),
            sources.len()
        ),
    ))
}

fn sweep_failure(message: &str, cause: Failure) -> EvaluationFailure {
    Phase::Sweep.native(Entity::Body, format!("sweep: {message}"), cause)
}

fn history_failure(entity: Entity, cause: Failure) -> EvaluationFailure {
    Phase::History.native(
        entity,
        "sweep: expected source-to-result face history".into(),
        cause,
    )
}
