// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite B-Rep kernel boundary owned by `oblikovati-part` (`ADR-0046`).

pub mod analytic_body;
pub mod bend_part;
pub mod body_queries;
pub mod boundary_patch;
pub mod checked_shape;
pub mod coil;
pub mod copy_object;
pub mod decal;
pub mod derive;
pub mod emboss;
pub mod evaluation_failure;
pub mod export;
pub mod fit_mesh_face;
pub mod freeform;
pub mod import;
pub mod loft;
pub mod mass_system;
pub mod non_parametric_base;
pub mod prism;
pub mod prism_types;
pub mod region_identity;
pub mod revolve;
pub mod rib;
pub mod sketch_prism;
pub mod snapshot;
pub mod stored_prism;
pub mod sweep;
pub mod transient_brep;
pub mod unwrap;
pub mod wrapped_cylinder;

#[cfg(test)]
#[path = "probe_tests.rs"]
mod validity_errors;

use martensite_tkbrep::topods::Shape;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;

pub use analytic_body::AnalyticBodyProperties;
pub use body_queries::{
    BodyEdgeEvaluateOutput, BodyEdgeGeometryOutput, BodyFaceGeometryOutput,
    EDGE_EVAL_CLOSEST_POINT, EDGE_EVAL_CURVATURE, EDGE_EVAL_POINT, EDGE_EVAL_SECOND_DERIVATIVE,
    EDGE_EVAL_TANGENT, FACE_EVAL_CURVATURE, FACE_EVAL_SECOND_DERIVATIVES, FaceCurvatureSample,
    FaceDifferentialOutput, FaceSecondDerivativeSample, compute_surface_curvature,
    curve_curvature_and_normal, shape_to_brep_model,
};
pub use boundary_patch::{chain_sketch_boundary_loop, is_interior_diagonal_curve};
pub use evaluation_failure::{
    EvaluationEntity, EvaluationFailure, EvaluationFailureKind, EvaluationPhase,
};
pub use export::{EncodedShapes, ExportFormat, FacetLimits, StepSchema};
pub use loft::check_loft_guide_closure;
pub use mass_system::{MassItem, MassSystem, compose_mass_system};
pub use oblikovati_sketch::{PlanarSplineDefinition, PlanarSplineSample};
pub(crate) use prism::PreservedDerivedBody;
pub use prism::named::CutEdgeCurve2D;
pub use prism::{
    AnalyticEdgeAxis, AnalyticEdgeAxisKind, BlendCandidate, BlendHistoryRecord, BlendNamedTopology,
    BodyPresentationSource, CapturedNamedSolid, CertifiedNamedSolidEvaluator,
    CertifiedPrismEvidence, CertifiedPrismSnapshot, DisplayTriangle, DrawingBaseProjection,
    DrawingProjectedCurve, DrawingProjection, DrawingProjectionCurveKind, DrawingProjectionFrame,
    FaceProbe, MarkEligibility, NamedEdgeHit, NamedFaceMesh, NamedKeyedVertexHit,
    NamedPrismSnapshot, NamedSolid, NamedSurfaceHit, NamedVertexHit, PartEvalCounts,
    PartKernelEvaluator, PlanarProfileLoop, PrismAchievedTolerance, PrismFaceMesh, PrismFaceProbe,
    PrismFaceRole, PrismFaceTopology, PrismHistoryRelation, PrismHistorySource, PrismMeshOptions,
    PrismPresentation, PrismPresentationSource, PrismProbeDefinition, PrismProbeLoop,
    PrismProbeReport, PrismProbeSnapshot, PrismResolution, PrismResolutionPolicy,
    PrismSubentityHistory, PrismSubentityProvenance, PrismSubentityRole, PrismSurfaceKind,
    PrismTopologySummary, RepairBodyDiagnostic, RepairFaceNormalArrow, RigidMotion,
    RuledSurfaceArrow, SculptPreviewReport, SharedFilletVertex, SolidFilletEdgeGroups,
    StitchAnalysisReport, StitchFreeEdgeReport, SurfaceTrimRegionPreview, ThreadableFaceInfo,
    TopologySummary, analyze_stitch_surfaces, capture_full_named_candidate, check_mark_eligibility,
    complete_named_candidate, complete_named_checkpoints, drawing_base_view_bodies,
    drawing_base_view_solids, drawing_projection_bodies, drawing_projection_solids,
    finish_appearance_rgb_u8, finish_appearance_rgba, named_part_properties,
    named_solid_part_properties, prepare_dependent_named_publication,
    prepare_full_named_publication, preview_sculpt_curves, probe_planar_prism,
    retain_certified_named_sketch_prism, retain_certified_profile_prism,
    retain_certified_profile_prisms, retain_named_sketch_prism, retain_planar_prism,
    retain_prism_on_plane, validate_full_named_snapshot,
};
pub use prism_types::{ReleaseProbeProperties, require_finite_result};
pub use region_identity::{
    RegionSelectionError, equivalent_region_boundary, resolve_region_by_boundary,
};
pub use revolve::{
    RevolveFaceRole, RevolveProbeDefinition, RevolveProbeReport, probe_planar_revolve,
    probe_revolve_on_plane,
};
pub use sketch_prism::{
    SketchDirectedCurve, SketchPrismSelection, SketchProfileExtent, SketchProfilePickTarget,
    SketchRegionBoundary, SketchRegionCurveUse, SketchRegionMeasure,
    certified_sketch_region_measures, certified_sketch_regions,
    certified_sketch_regions_with_datums, certified_sketch_regions_with_policy,
    discover_open_sketch_chains, offset_sketch_profile, pick_sketch_profile,
    pick_sketch_profile_with_triangles, pick_sketch_region, pick_sketch_region_index,
    retain_certified_sketch_prism, retain_resolved_sketch_prism, retain_selected_sketch_prism,
    retain_sketch_prism_definition, sketch_profile_extent, sketch_profile_region_triangles,
    with_prewarmed_sketch_regions,
};
pub use snapshot::{ReleaseProbeSnapshot, retain_box_release};
pub use stored_prism::retain_stored_sketch_prism;
pub use transient_brep::{SurfacingBodyMetrics, TransientBrepRegistry};
pub use wrapped_cylinder::{
    WrappedCylinderSupportInfo, capture_cylinder_attachment, develop_cylinder_uv,
    evaluate_wrapped_cylinder_extrusion, inspect_named_cylinder_face,
    inspect_named_cylinder_face_with_policy, preview_wrapped_cylinder_extrusion,
};

/// Compatibility name for the shared blend candidate.
pub type FilletCandidate = BlendCandidate;
/// Compatibility name for a shared blend history record.
pub type FilletHistoryRecord = BlendHistoryRecord;
/// Compatibility name for a shared named blend result.
pub type FilletNamedTopology = BlendNamedTopology;

pub const SKETCH_PROJECTION_MIN_NORMAL_COSINE: f64 =
    oblikovati_sketch::SketchKernelService::MIN_PROJECTION_COSINE;

pub fn sketch_projection(
    plane: crate::sketch::SketchPlane,
    origin: [f64; 3],
    direction: [f64; 3],
    min_normal_cosine: f64,
) -> Result<Option<[f64; 2]>, String> {
    oblikovati_sketch::SketchKernelService::project_ray_to_plane(
        plane,
        origin,
        direction,
        min_normal_cosine,
    )
}

pub fn evaluate_planar_spline(
    definition: &PlanarSplineDefinition,
    parameter: f64,
    left_offset: f64,
) -> Result<PlanarSplineSample, String> {
    oblikovati_sketch::SketchKernelService::evaluate_planar_spline(
        definition,
        parameter,
        left_offset,
    )
}

/// Check the released modeling packages without sharing their mutable shape handles.
pub fn probe_box_release(extents: [f64; 3]) -> Result<ReleaseProbeProperties, String> {
    retain_box_release(extents)?.properties()
}

pub(crate) fn require_extents(extents: [f64; 3]) -> Result<(), String> {
    if extents
        .iter()
        .any(|extent| !extent.is_finite() || *extent <= 0.0)
    {
        return Err(format!(
            "probe extents {extents:?}: expected three finite positive working lengths"
        ));
    }
    Ok(())
}

pub(crate) fn build_probe(extents: [f64; 3]) -> Result<Shape, String> {
    let [width, depth, height] = extents;
    let mut maker = BRepPrimAPIMakeBox::from_sizes(width, depth, height).map_err(|error| {
        format!("probe extents {extents:?}: expected a constructible solid: {error}")
    })?;
    maker.solid().map(Into::into).map_err(|error| {
        format!("probe extents {extents:?}: expected a constructed solid: {error}")
    })
}

pub(crate) fn require_valid_probe(shape: &Shape, extents: [f64; 3]) -> Result<(), String> {
    require_geometric_shape(shape, &format!("probe extents {extents:?}"))
}

pub(crate) fn require_geometric_shape(shape: &Shape, context: &str) -> Result<(), String> {
    checked_shape::require_geometry(shape, context).map_err(|cause| cause.to_string())
}

pub(crate) fn analytic_probe_properties(
    shape: &Shape,
    extents: [f64; 3],
) -> Result<ReleaseProbeProperties, String> {
    analytic_shape_properties(shape, &format!("probe extents {extents:?}"))
}

pub(crate) fn analytic_shape_properties(
    shape: &Shape,
    context: &str,
) -> Result<ReleaseProbeProperties, String> {
    let properties = analytic_body::volume_integrals(shape, context)?;
    analytic_body::geometry_integrals(&properties, context)
}
