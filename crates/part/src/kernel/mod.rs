// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite B-Rep kernel boundary owned by `oblikovati-part` (`ADR-0046`).

pub mod analytic_body;
pub mod bend_part;
pub(crate) mod body_outline;
pub mod body_queries;
pub mod boundary_patch;
pub(crate) mod box_tree;
pub mod checked_shape;
pub mod coil;
pub mod copy_object;
pub(crate) mod curve_face_gap;
pub(crate) mod curve_projection;
mod curve_projection_sides;
pub mod decal;
pub mod derive;
pub(crate) mod edge_projection;
pub mod emboss;
pub(crate) mod envelope;
pub mod evaluation_failure;
pub mod export;
pub(crate) mod face_outline;
pub mod fit_mesh_face;
pub mod freeform;
pub mod import;
mod kernel_messages;
pub mod loft;
pub mod mass_system;
mod mass_wire;
mod mesh_shells;
mod named_bytes;
pub mod non_parametric_base;
pub(crate) mod overlap;
pub mod prism;
pub mod prism_types;
pub(crate) mod profile_sheet;
pub mod region_identity;
pub mod revolve;
pub mod rib;
mod rib_to_next;
pub(crate) mod section_cut;
pub(crate) mod shape_voids;
pub mod sketch_prism;
mod source_resolution;
pub(crate) mod step_bodies;
mod stl_shape;
pub mod stored_prism;
pub mod sweep;
pub mod transient_brep;
pub mod unwrap;
mod unwrap_chain;
pub mod wrapped_cylinder;

pub use analytic_body::AnalyticBodyProperties;
pub use body_queries::{
    BodyEdgeEvaluateOutput, FaceCurvatureSample, FaceDifferentialOutput, FaceSecondDerivativeSample,
};
pub use evaluation_failure::{
    EvaluationEntity, EvaluationFailure, EvaluationFailureKind, EvaluationPhase,
};
#[cfg(test)]
pub use loft::check_loft_guide_closure;
pub use mass_wire::MassRollup;

pub use overlap::SolidOverlap;
pub use prism::named::ReferenceShape;
pub(crate) use prism::named::solid::simplify_evaluation::shape_bounding_box;
#[cfg(test)]
pub use prism::{
    AnalyticEdgeAxisKind, NamedPrismSnapshot, PrismFaceRole, PrismHistorySource, PrismProbeReport,
    PrismSubentityRole, PrismSurfaceKind, PrismTopologySummary, analyze_stitch_surfaces,
    finish_appearance_rgba, named_part_properties, named_solid_part_properties,
    preview_sculpt_curves, probe_planar_prism, retain_certified_named_sketch_prism,
    retain_certified_profile_prism, retain_certified_profile_prisms, retain_planar_prism,
    retain_prism_on_plane,
};
pub use prism::{
    BlendNamedTopology, BodyPresentationSource, CertifiedNamedSolidEvaluator,
    CertifiedPrismSnapshot, DisplayDetail, DisplayTriangle, DrawingProjectionFrame, NamedEdgeHit,
    NamedFaceMesh, NamedSolid, NamedSurfaceHit, PartKernelEvaluator, PrismAchievedTolerance,
    PrismMeshOptions, PrismPresentation, PrismProbeDefinition, PrismProbeLoop, PrismProbeSnapshot,
    PrismResolution, PrismResolutionPolicy, RigidMotion, TopologySummary,
    retain_named_sketch_prism,
};
pub(crate) use prism::{FaceChain, FaceGraph, PreservedDerivedBody};
pub use prism::{MarkEligibility, check_mark_eligibility};
pub use prism_types::ReleaseProbeProperties;
pub use region_identity::{
    RegionSelectionError, equivalent_region_boundary, resolve_region_by_boundary,
};

#[cfg(test)]
pub use sketch_prism::{
    SketchPrismSelection, SketchRegionCurveUse, certified_sketch_regions,
    discover_open_sketch_chains, offset_sketch_profile, pick_sketch_region,
    retain_certified_sketch_prism, retain_selected_sketch_prism, retain_sketch_prism_definition,
    sketch_profile_extent,
};
pub use sketch_prism::{
    SketchRegionBoundary, SketchRegionProperties, certified_sketch_region_properties,
    certified_sketch_regions_with_policy,
};
#[cfg(test)]
pub use stored_prism::retain_stored_sketch_prism;
pub use transient_brep::TransientBrepRegistry;
pub use wrapped_cylinder::{
    WrappedCylinderSupportInfo, inspect_named_cylinder_face_with_policy,
    preview_wrapped_cylinder_extrusion,
};

pub const SKETCH_PROJECTION_MIN_NORMAL_COSINE: f64 =
    oblikovati_sketch::SketchKernelService::MIN_PROJECTION_COSINE;

/// Project a 3D ray onto a sketch plane if the ray is not nearly parallel to the plane.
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
