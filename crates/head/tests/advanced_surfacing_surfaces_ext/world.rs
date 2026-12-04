// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World and structured domain state for M49 Wave 10-C
//! Surfaces, Fillets, Blends, Flanges & Shells BDD scenarios (#4251-#4254, #4261).

use super::harness::{
    SilentFactory, SilentObserver, SurfacesExtDesktopOwner, TestExtrudeAccess, TestFiles,
    TestGuids, TestHost, default_policy, new_desktop_owner,
};
use oblikovati_automation::{FileHost, PartReplayService};
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::surfacing::{
    NurbsCurve3D, align_rebuild::SurfaceEdgeContinuityReport, locators::DeviationReport,
    primary_surfaces::NurbsSurfacePatch, subd::SubdCage, tool_contract::ContinuityOrder,
    trim_extend::CurveOnSurface2D,
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;

#[derive(Clone, Debug, Default)]
pub(super) struct OptionModalState {
    pub title: String,
    pub tool_name: String,
    pub settings: Vec<String>,
    pub controls_spec: Vec<String>,
    pub prompt: String,
}

#[derive(Clone, Debug, Default)]
pub(super) struct ShellBox {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub faces: Vec<NurbsSurfacePatch>,
    pub is_closed: bool,
    pub has_cavity: bool,
    pub free_edge_count: usize,
    pub trimmed_face_count: usize,
}

pub(super) struct SessionInner {
    pub owner: SurfacesExtDesktopOwner,
    pub mem_files: MemoryDocumentFiles,
    pub files: TestFiles,
    pub guids: TestGuids,
    pub replay: PartReplayService,
    pub extrude: TestExtrudeAccess,
    pub registry: TransientBrepRegistry,
    pub factory: SilentFactory,
}

impl Default for SessionInner {
    fn default() -> Self {
        let policy = default_policy();
        let mem_files = MemoryDocumentFiles::default();
        Self {
            owner: new_desktop_owner(),
            files: FileWorkspace::new(SilentObserver, mem_files.clone()),
            mem_files,
            guids: TestGuids(4000),
            replay: PartReplayService::with_policy(policy).unwrap(),
            extrude: TestExtrudeAccess(policy),
            registry: TransientBrepRegistry::new(),
            factory: SilentFactory,
        }
    }
}

impl SessionInner {
    pub fn host(&mut self) -> TestHost<'_> {
        FileHost::new(&mut self.files, &mut self.guids, "test")
            .with_observer_factory(&mut self.factory)
            .with_part_topology(&mut self.replay)
            .with_extrusion(&self.extrude)
            .with_transient_brep(&mut self.registry)
    }
}

#[derive(cucumber::World, Default)]
pub(super) struct SurfacesExtWorld {
    pub session: SessionInner,
    pub doc_id: Option<u64>,
    pub history_enabled: bool,
    pub pointer_idle: bool,
    pub selected_count: usize,
    pub active_tool: String,
    pub prompt: String,
    pub last_error: Option<String>,
    pub last_warning: Option<String>,
    pub dotted_valid_preview: bool,
    pub fixture_curves: Vec<NurbsCurve3D>,
    pub fixture_patches: Vec<NurbsSurfacePatch>,
    pub modal: Option<OptionModalState>,

    // Primary extended surfaces & sweeps
    pub source_patch: Option<NurbsSurfacePatch>,
    pub source_cos: Option<CurveOnSurface2D>,
    pub result_patch: Option<NurbsSurfacePatch>,
    pub result_patches: Vec<NurbsSurfacePatch>,
    pub result_curves: Vec<NurbsCurve3D>,
    pub result_body: Option<BrepBodyModel>,
    pub result_bodies: Vec<BrepBodyModel>,
    pub hidden_inputs: usize,
    pub grouped_results: bool,
    pub continuity_order: ContinuityOrder,
    pub continuity_report: Option<SurfaceEdgeContinuityReport>,
    pub explicit_degree: Option<usize>,
    pub grow_side_sign: f64,
    pub normal_distance_mm: f64,
    pub length_mm: f64,
    pub anim_frames: Vec<(usize, NurbsCurve3D)>,
    pub is_static_curve: bool,
    pub profile_curves: Vec<NurbsCurve3D>,
    pub path_curve: Option<NurbsCurve3D>,
    pub sweep_scale_enabled: bool,
    pub sweep_style_flat: bool,
    pub bevel_thickness_mm: f64,
    pub bevel_history_linked: bool,
    pub outline_corner_count: usize,

    // Fillets & Blends
    pub fillet_patches: Vec<NurbsSurfacePatch>,
    pub corner_patch: Option<NurbsSurfacePatch>,
    pub corner_trimmed_hole_only: bool,
    pub non_meeting_pair: Option<String>,
    pub bridge_curve: Option<NurbsCurve3D>,
    pub bridge_templated: bool,
    pub bridge_radius_offered: bool,
    pub bridge_bezier_v: bool,
    pub freeform_form_factor: f64,
    pub freeform_side1_shape: f64,
    pub freeform_side2_shape: f64,
    pub freeform_side1_param: f64,
    pub freeform_side1_free_curve: bool,
    pub freeform_side1_picked: bool,
    pub freeform_side1_locked: bool,
    pub freeform_param_enabled: bool,
    pub multi_edge_seam_pos: f64,
    pub profile_boundary_labels: Vec<String>,
    pub profile_end_highlighted: bool,
    pub round_radii_mm: Vec<f64>,
    pub round_trimmed_faces: usize,
    pub round_red_edge: bool,

    // Flanges & Offsets
    pub flange_patch: Option<NurbsSurfacePatch>,
    pub flange_patches: Vec<NurbsSurfacePatch>,
    pub flange_angles_deg: Vec<f64>,
    pub flange_length_mm: f64,
    pub flange_projected_mode: bool,
    pub panel_gap_mm: f64,
    pub panel_closeout_patch: Option<NurbsSurfacePatch>,
    pub seam_recess_patch: Option<NurbsSurfacePatch>,
    pub stitch_curves: Vec<NurbsCurve3D>,
    pub offset_patch: Option<NurbsSurfacePatch>,
    pub offset_mode_original: bool,
    pub offset_tol_mm: f64,
    pub offset_corner_dists: [f64; 4],
    pub tube_patch: Option<NurbsSurfacePatch>,
    pub tube_create_flange: bool,
    pub tubular_gap_mm: f64,
    pub tubular_flipped: bool,
    pub tubular_normal_offset_mm: f64,
    pub value_refused: bool,

    // Shells, Intersect, Trim Convert, Surface Edit
    pub shells: Vec<ShellBox>,
    pub result_shell: Option<ShellBox>,
    pub intersect_patches: Vec<NurbsSurfacePatch>,
    pub intersect_cos: Vec<CurveOnSurface2D>,
    pub trim_convert_has_hole: bool,
    pub trimmed_body: Option<BrepBodyModel>,
    pub isoparm_before_spans: usize,
    pub isoparm_previewed: bool,
    pub isoparm_max_dev_mm: f64,
    pub planarize_row_idx: usize,
    pub planarize_before_patch: Option<NurbsSurfacePatch>,

    // Orientation, Align, Refit, Continuity, SubD, Deviation
    pub align_lock_pos: bool,
    pub align_lock_tan: bool,
    pub refit_before_dist: f64,
    pub refit_after_dist: f64,
    pub refit_min_degree: usize,
    pub camera_dir: [f64; 3],
    pub visual_front_flags: Vec<bool>,
    pub uv_before_swap: Option<([f64; 3], [f64; 3])>,
    pub continuity_locator_active: bool,
    pub continuity_locator_angle_deg: f64,
    pub continuity_locator_g2: bool,
    pub subd_cage: Option<SubdCage>,
    pub subd_name: String,
    pub subd_shader: String,
    pub subd_kept: bool,
    pub deviation_report: Option<DeviationReport>,
}

impl std::fmt::Debug for SurfacesExtWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SurfacesExtWorld")
            .field("doc_id", &self.doc_id)
            .field("active_tool", &self.active_tool)
            .field("fixture_curves", &self.fixture_curves.len())
            .field("fixture_patches", &self.fixture_patches.len())
            .finish()
    }
}
