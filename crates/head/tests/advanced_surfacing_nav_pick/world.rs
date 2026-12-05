// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World backed by real `DesktopOwner` and `oblikovati_model::surfacing`
//! types for M49 Wave 10-A Navigation, Picking & Construction BDD scenarios (#4248, #4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{
    GuiAdvancedSurfacingAction, GuiSurfacePickFilter, SurfacingOptionWindowSpec,
};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::{
    NurbsCurve3D,
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    studio::{CameraBookmark, StudioCameraController},
    trim_extend::CurveOnSurface2D,
};
use oblikovati_session::files::FileWorkspace;
use std::collections::BTreeSet;

#[derive(Clone)]
pub(super) struct TestWake;

impl DispatchWakeup for TestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type TestDesktopOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    TestWake,
>;

#[derive(cucumber::World)]
pub(super) struct NavPickWorld {
    pub owner: TestDesktopOwner,
    pub original_camera: NamedViewCamera,
    pub viewing_options_open: bool,
    pub mouse_actions_verified: [bool; 3],
    pub active_tool_before_view: Option<String>,
    pub created_cameras: Vec<CameraBookmark>,
    pub picked_cvs: BTreeSet<(usize, usize)>,
    pub cv_grid_dims: (usize, usize),
    pub patch_periodic_u: bool,
    pub blend_points: Vec<[f64; 3]>,
    pub picked_blend_points: BTreeSet<usize>,
    pub edit_points: Vec<[f64; 3]>,
    pub picked_edit_point: Option<usize>,
    pub cos_segments: Vec<CurveOnSurface2D>,
    pub picked_cos_indices: BTreeSet<usize>,
    pub chain_curves: Vec<NurbsCurve3D>,
    pub chain_gap_mm: f64,
    pub chain_max_gap_mm: f64,
    pub picked_chain: BTreeSet<usize>,
    pub picked_subd_faces: BTreeSet<usize>,
    pub picked_subd_edges: BTreeSet<(usize, usize)>,
    pub subd_has_pentagon: bool,
    pub subd_has_5_valence: bool,
    pub active_modal: Option<&'static SurfacingOptionWindowSpec>,
    pub active_tool: Option<String>,
    pub prompt_line: String,
    pub control_panel_report: String,
    pub chooser_options: Vec<String>,
    pub go_enabled: bool,
    pub edit_refused: bool,
    pub attached_point_curve: Option<NurbsCurve3D>,
    pub attached_point_pos: Option<[f64; 3]>,
    pub attached_point_free: bool,
    pub locator_id: Option<String>,
}

impl std::fmt::Debug for NavPickWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NavPickWorld")
            .field("active_tool", &self.active_tool)
            .field("prompt_line", &self.prompt_line)
            .field("picked_objects", &self.owner.surfacing_pick_engine().picked_objects)
            .field("picked_cvs", &self.picked_cvs)
            .finish()
    }
}

impl Default for NavPickWorld {
    fn default() -> Self {
        let observations = DesktopObservations::default();
        let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
        let owner = DesktopOwner::new(
            workspace,
            OwnerThreadGuids::default(),
            observations,
            "test".into(),
            TestWake,
            DesktopDispatchOptions::default(),
        );
        Self {
            original_camera: StudioCameraController::default_iso_camera(),
            owner,
            viewing_options_open: false,
            mouse_actions_verified: [false; 3],
            active_tool_before_view: None,
            created_cameras: Vec::new(),
            picked_cvs: BTreeSet::new(),
            cv_grid_dims: (5, 5),
            patch_periodic_u: false,
            blend_points: Vec::new(),
            picked_blend_points: BTreeSet::new(),
            edit_points: Vec::new(),
            picked_edit_point: None,
            cos_segments: Vec::new(),
            picked_cos_indices: BTreeSet::new(),
            chain_curves: Vec::new(),
            chain_gap_mm: 0.0,
            chain_max_gap_mm: 0.01,
            picked_chain: BTreeSet::new(),
            picked_subd_faces: BTreeSet::new(),
            picked_subd_edges: BTreeSet::new(),
            subd_has_pentagon: false,
            subd_has_5_valence: false,
            active_modal: None,
            active_tool: None,
            prompt_line: String::new(),
            control_panel_report: String::new(),
            chooser_options: Vec::new(),
            go_enabled: true,
            edit_refused: false,
            attached_point_curve: None,
            attached_point_pos: None,
            attached_point_free: false,
            locator_id: None,
        }
    }
}

impl NavPickWorld {
    pub(super) fn snapshot_camera(&mut self) {
        self.original_camera = self.owner.studio_camera().camera;
    }

    pub(super) fn default_patch() -> NurbsSurfacePatch {
        primitive_plane(
            [-5.0, -5.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            10.0,
            10.0,
        )
        .expect("plane patch")
    }

    pub(super) fn default_curve() -> NurbsCurve3D {
        NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 0.0, 0.0],
                [3.0, 1.0, 0.0],
                [7.0, 1.0, 0.0],
                [10.0, 0.0, 0.0],
            ],
            None,
        )
        .expect("valid cubic curve")
    }

    pub(super) fn ensure_layer(&mut self, name: &str) -> u32 {
        if let Some(layer) = self.owner.studio_shell().layers.layer_by_name(name) {
            return layer.id;
        }
        self.owner
            .studio_shell_mut()
            .layers
            .create_layer(name, [0.5, 0.6, 0.7, 1.0])
            .expect("create layer")
    }

    pub(super) fn set_pick_filter(&mut self, filter: GuiSurfacePickFilter) {
        self.owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(filter))
            .expect("set pick filter");
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_part_in_class_a_workspace(world: &mut NavPickWorld) {
    world.owner.create_part_document().expect("create part");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .expect("enable class-A surfacing workspace");
    let state = world.owner.gui_command_state().expect("gui state");
    assert!(state.advanced_surfacing.workspace_enabled);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut NavPickWorld) {
    let doc_id = world
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active part document");
    let _session = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active part session has construction history");
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut NavPickWorld) {
    assert!(world.owner.active_surfacing_tool().is_none());
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut NavPickWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
    world.picked_cvs.clear();
    world.picked_blend_points.clear();
    world.picked_edit_point = None;
    world.picked_cos_indices.clear();
    world.picked_chain.clear();
    world.picked_subd_faces.clear();
    world.picked_subd_edges.clear();
}
