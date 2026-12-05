// SPDX-License-Identifier: GPL-2.0-only
//! Domain state containers and option-window / palette descriptors for M49 Wave 11-A
//! (`advanced_surfacing_eval_ext1`).

use oblikovati_model::document_sketch::DocumentSketchId;
use oblikovati_model::feature::FeatureId;
use oblikovati_model::feature::surfacing_feature::SurfacingFeatureDefinition;
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::deform::SurfacingScriptPipeline;
use oblikovati_model::surfacing::locators::DeviationReport;
use oblikovati_model::surfacing::mesh::{PointCloud3D, TriangleMesh};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::MaterialProperties;
use oblikovati_model::surfacing::tool_contract::ContinuityOrder;
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub(super) struct LocatorEvalState {
    pub angular_deg: Option<f64>,
    pub angular_flagged_red: bool,
    pub annotation_label: Option<String>,
    pub annotation_anchor: Option<[f64; 3]>,
    pub annotation_uv: Option<[f64; 2]>,
    pub closest_distance_mm: Option<f64>,
    pub closest_foot_point: Option<[f64; 3]>,
    pub closest_label: Option<String>,
    pub deviation_report: Option<DeviationReport>,
    pub deviation_scalar_mm: Option<f64>,
    pub gap_min_mm: Option<f64>,
    pub gap_max_mm: Option<f64>,
    pub dynamic_distance_mm: Option<f64>,
    pub dynamic_scene_count_before: usize,
    pub dynamic_anchored_pt_a: Option<[f64; 3]>,
    pub dynamic_anchored_pt_b: Option<[f64; 3]>,
    pub camera: Option<NamedViewCamera>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CurvatureMatchType {
    Geometric,
    Parametric,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DirectionRule {
    Free,
    Fixed([i32; 3]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InterpRule {
    Location,
    Direction,
    Geometry,
}

#[derive(Clone, Debug)]
pub(super) struct BlendConstraintState {
    pub curve_a: Option<NurbsCurve3D>,
    pub curve_b: Option<NurbsCurve3D>,
    pub parent_curve: Option<NurbsCurve3D>,
    pub parent_is_linear: bool,
    pub attached: bool,
    pub continuity: ContinuityOrder,
    pub end_continuity: ContinuityOrder,
    pub curvature_type: CurvatureMatchType,
    pub curvature_control_greyed: bool,
    pub direction_rule: DirectionRule,
    pub fixed_tangent: Option<[f64; 3]>,
    pub interp_rule: InterpRule,
    pub request_refused: bool,
    pub blend_point_pos: [f64; 3],
    pub master_is_b: bool,
    pub side1_is_free_curve: bool,
    pub surface_flow_available: bool,
}

impl Default for BlendConstraintState {
    fn default() -> Self {
        Self {
            curve_a: None,
            curve_b: None,
            parent_curve: None,
            parent_is_linear: false,
            attached: false,
            continuity: ContinuityOrder::G1Tangent,
            end_continuity: ContinuityOrder::G1Tangent,
            curvature_type: CurvatureMatchType::Geometric,
            curvature_control_greyed: false,
            direction_rule: DirectionRule::Free,
            fixed_tangent: None,
            interp_rule: InterpRule::Location,
            request_refused: false,
            blend_point_pos: [0.0; 3],
            master_is_b: false,
            side1_is_free_curve: false,
            surface_flow_available: true,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct CheckModelFinding {
    pub kind: String,
    pub surface_name: String,
    pub value_mm: f64,
    pub edge_location: [f64; 3],
}

#[derive(Clone, Debug, Default)]
pub(super) struct EvalDiagnosticsState {
    pub diagnostic_plugin_loaded: bool,
    pub surface_diag_colors: Vec<(String, [f32; 4])>,
    pub assigned_shaders: BTreeMap<String, usize>,
    pub unique_shaders: Vec<MaterialProperties>,
    pub check_model_short_edge_thresh_mm: f64,
    pub check_model_findings: Vec<CheckModelFinding>,
    pub selected_surface_name: Option<String>,
    pub marked_edge_location: Option<[f64; 3]>,
    pub contact_sphere_radius_mm: f64,
    pub contact_min_radius_mm: f64,
    pub contact_non_compliant_samples: usize,
    pub contact_reachable_red_samples: usize,
    pub dev_map_acceptable_mm: f64,
    pub dev_map_ramp_mm: f64,
    pub dev_map_acceptable_count: usize,
    pub dev_map_saturated_count: usize,
    pub dev_map_hatched_grey_count: usize,
    pub dev_map_legend_mm: Option<(f64, f64)>,
    pub dev_map_refused_invalid_ramp: bool,
    pub highlight_light_count: usize,
    pub highlight_cos_p1: Vec<CurveOnSurface2D>,
    pub highlight_cos_p2: Vec<CurveOnSurface2D>,
    pub highlight_kink_deg: f64,
    pub highlight_visual_on: bool,
    pub highlight_display_tolerance_enabled: bool,
}

#[derive(Clone, Debug)]
pub(super) struct ClassAStationGlyph {
    pub passed: bool,
    pub shape: &'static str,
    pub deviation_pct: f64,
}

#[derive(Clone, Debug, Default)]
pub(super) struct ClassAMiscState {
    pub free_curve_continuity_choices: Vec<&'static str>,
    pub surface_edge_continuity_choices: Vec<&'static str>,
    pub tool_supports_g3: bool,
    pub blend_result: Option<NurbsSurfacePatch>,
    pub explicit_control: bool,
    pub explicit_degree: u32,
    pub reported_cross_degree: u32,
    pub continuity_stations: Vec<ClassAStationGlyph>,
    pub history_enabled: bool,
    pub history_patch: Option<NurbsSurfacePatch>,
    pub history_last_valid: Option<NurbsSurfacePatch>,
    pub history_failed_status: Option<String>,
    pub history_failed_reason: Option<String>,
    pub history_drawn_dotted: bool,
    pub point_cloud: Option<PointCloud3D>,
    pub cloud_median_spacing_mm: f64,
    pub cloud_vertex_tol: f64,
    pub cloud_grouping_tol: f64,
    pub built_mesh: Option<TriangleMesh>,
    pub combined_curve: Option<NurbsCurve3D>,
    pub plan_curve: Option<NurbsCurve3D>,
    pub elev_curve: Option<NurbsCurve3D>,
    pub map_min_u: f64,
    pub map_max_u: f64,
    pub mapped_cos: Option<CurveOnSurface2D>,
    pub mapped_x_bounds: Option<(f64, f64)>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct StudioDeformState {
    pub dynamo_installed: bool,
    pub dynamo_send_enabled: bool,
    pub dynamo_status: String,
    pub script_pipeline: Option<SurfacingScriptPipeline>,
    pub script_expected_input_kind: Option<String>,
    pub script_pick_rejected: bool,
    pub surface_comments: BTreeMap<String, String>,
    pub comment_displayed: bool,
    pub source_curve: Option<NurbsCurve3D>,
    pub ref_curve: Option<NurbsCurve3D>,
    pub target_curve: Option<NurbsCurve3D>,
    pub deformed_curves: Vec<NurbsCurve3D>,
    pub source_patch: Option<NurbsSurfacePatch>,
    pub ref_patch: Option<NurbsSurfacePatch>,
    pub target_patches: Vec<NurbsSurfacePatch>,
    pub deformed_patches: Vec<NurbsSurfacePatch>,
    pub multiple_outputs: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct UnifiedClassAState {
    pub ref_len_param_id: Option<u64>,
    pub committed_feature_id: Option<FeatureId>,
    pub committed_def_snapshot: Option<SurfacingFeatureDefinition>,
    pub driving_sketch_id: Option<DocumentSketchId>,
    pub cv_sculpt_feature_id: Option<FeatureId>,
}
