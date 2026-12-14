// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig bridge over `oblikovati-part`'s Martensite kernel boundary.
//! Assembly occurrence placement (`occurrence_line.rs`) and conditional profile mapping stay here until T08/T10.

mod occurrence_line;
pub use occurrence_line::{line_in_occurrence, validate_occurrence_placement};

#[path = "sketch_prism/conditional_profile.rs"]
mod conditional_profile;
pub use conditional_profile::{
    ConditionalProfileLine, ConditionalProfileMapping, ConditionalProfileVertex,
    conditional_profile_mapping,
};

pub mod planar_curve;
mod planar_spline;
pub mod sketch_region;
pub use planar_spline::{PlanarSplineDefinition, PlanarSplineSample, evaluate_planar_spline};
mod sketch_projection;
pub use sketch_projection::{SKETCH_PROJECTION_MIN_NORMAL_COSINE, sketch_projection};

pub use oblikovati_part::legacy::kernel::{
    AnalyticBodyProperties, AnalyticEdgeAxis, AnalyticEdgeAxisKind, BlendCandidate,
    BlendHistoryRecord, BlendNamedTopology, BodyEdgeEvaluateOutput, BodyEdgeGeometryOutput,
    BodyFaceGeometryOutput, BodyPresentationSource, CapturedNamedSolid,
    CertifiedNamedSolidEvaluator, CertifiedPrismEvidence, CertifiedPrismSnapshot, CutEdgeCurve2D,
    DisplayTriangle, DrawingBaseProjection, DrawingProjectedCurve, DrawingProjection,
    DrawingProjectionCurveKind, DrawingProjectionFrame, EDGE_EVAL_CLOSEST_POINT,
    EDGE_EVAL_CURVATURE, EDGE_EVAL_POINT, EDGE_EVAL_SECOND_DERIVATIVE, EDGE_EVAL_TANGENT,
    EvaluationEntity, EvaluationFailure, EvaluationFailureKind, EvaluationPhase,
    FACE_EVAL_CURVATURE, FACE_EVAL_SECOND_DERIVATIVES, FaceCurvatureSample, FaceDifferentialOutput,
    FaceProbe, FaceSecondDerivativeSample, FilletCandidate, FilletHistoryRecord,
    FilletNamedTopology, MarkEligibility, NamedEdgeHit, NamedFaceMesh, NamedKeyedVertexHit,
    NamedPrismSnapshot, NamedSolid, NamedVertexHit, PartEvalCounts, PartKernelEvaluator,
    PlanarProfileLoop, PrismAchievedTolerance, PrismFaceMesh, PrismFaceProbe, PrismFaceRole,
    PrismFaceTopology, PrismHistoryRelation, PrismHistorySource, PrismMeshOptions,
    PrismPresentation, PrismPresentationSource, PrismProbeDefinition, PrismProbeLoop,
    PrismProbeReport, PrismProbeSnapshot, PrismResolution, PrismResolutionPolicy,
    PrismSubentityHistory, PrismSubentityProvenance, PrismSubentityRole, PrismSurfaceKind,
    PrismTopologySummary, RegionSelectionError, ReleaseProbeProperties, ReleaseProbeSnapshot,
    RepairBodyDiagnostic, RepairFaceNormalArrow, RevolveFaceRole, RevolveProbeDefinition,
    RevolveProbeReport, RigidMotion, RuledSurfaceArrow, SculptPreviewReport, SharedFilletVertex,
    SketchDirectedCurve, SketchPrismSelection, SketchProfileExtent, SketchProfilePickTarget,
    SketchRegionBoundary, SketchRegionCurveUse, SketchRegionMeasure, SolidFilletEdgeGroups,
    StitchAnalysisReport, StitchFreeEdgeReport, SurfaceTrimRegionPreview, SurfacingBodyMetrics,
    ThreadableFaceInfo, TopologySummary, TransientBrepRegistry, WrappedCylinderSupportInfo,
    analyze_stitch_surfaces, capture_cylinder_attachment, capture_full_named_candidate,
    certified_sketch_region_measures, certified_sketch_regions,
    certified_sketch_regions_with_datums, certified_sketch_regions_with_policy,
    chain_sketch_boundary_loop, check_loft_guide_closure, check_mark_eligibility, coil,
    complete_named_candidate, complete_named_checkpoints, compute_surface_curvature,
    curve_curvature_and_normal, develop_cylinder_uv, discover_open_sketch_chains,
    drawing_projection_bodies, drawing_projection_solids, equivalent_region_boundary,
    evaluate_wrapped_cylinder_extrusion, finish_appearance_rgb_u8, finish_appearance_rgba, import,
    inspect_named_cylinder_face, inspect_named_cylinder_face_with_policy,
    is_interior_diagonal_curve, named_part_properties, named_solid_part_properties,
    offset_sketch_profile, pick_sketch_profile, pick_sketch_profile_with_triangles,
    pick_sketch_region, pick_sketch_region_index, prepare_dependent_named_publication,
    prepare_full_named_publication, preview_sculpt_curves, preview_wrapped_cylinder_extrusion,
    probe_box_release, probe_planar_prism, probe_planar_revolve, probe_revolve_on_plane,
    require_finite_result, resolve_region_by_boundary, retain_box_release,
    retain_certified_named_sketch_prism, retain_certified_profile_prism,
    retain_certified_profile_prisms, retain_certified_sketch_prism, retain_named_sketch_prism,
    retain_planar_prism, retain_prism_on_plane, retain_resolved_sketch_prism,
    retain_selected_sketch_prism, retain_sketch_prism_definition, retain_stored_sketch_prism,
    shape_to_brep_model, sketch_profile_extent, sketch_profile_region_triangles, sweep,
    validate_full_named_snapshot, with_prewarmed_sketch_regions, wrapped_cylinder,
};

fn base_view_spec(
    view: &oblikovati_model::drawing::DrawingBaseViewDefinition,
) -> oblikovati_part::legacy::kernel::prism::named::base_view::DrawingBaseViewSpec {
    oblikovati_part::legacy::kernel::prism::named::base_view::DrawingBaseViewSpec {
        center_x_mm: view.center_x_mm,
        center_y_mm: view.center_y_mm,
        scale: view.scale,
        orientation: view.orientation,
        rotation_deg: view.rotation_deg,
        auxiliary_frame: view.auxiliary_frame.map(|aux| {
            oblikovati_part::legacy::kernel::prism::named::base_view::DrawingAuxiliaryFrameSpec {
                normal: aux.normal,
                x_direction: aux.x_direction,
            }
        }),
    }
}

/// Project all current bodies in one standard view.
pub fn drawing_base_view_bodies(
    history: &oblikovati_model::history::DocumentEditHistory,
    document: oblikovati_model::identity::DocumentGuid,
    bodies: &[&NamedPrismSnapshot],
    view: &oblikovati_model::drawing::DrawingBaseViewDefinition,
) -> Result<DrawingBaseProjection, String> {
    oblikovati_part::legacy::kernel::drawing_base_view_bodies(
        history,
        document,
        bodies,
        &base_view_spec(view),
    )
}

/// Project current named solids in a standard view.
pub fn drawing_base_view_solids(
    history: &oblikovati_model::history::DocumentEditHistory,
    document: oblikovati_model::identity::DocumentGuid,
    bodies: &[&NamedSolid],
    view: &oblikovati_model::drawing::DrawingBaseViewDefinition,
) -> Result<DrawingBaseProjection, String> {
    oblikovati_part::legacy::kernel::drawing_base_view_solids(
        history,
        document,
        bodies,
        &base_view_spec(view),
    )
}
