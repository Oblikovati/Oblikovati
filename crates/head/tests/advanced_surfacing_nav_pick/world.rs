// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World backed by real Oblikovati types for M49 Wave 10-A
//! Navigation, Picking & Construction BDD scenarios (#4248, #4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{
    GuiAdvancedSurfacingAction, GuiSurfacePickFilter, SurfacingOptionWindowSpec,
};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::{
    ConstructionAidRegistry, NurbsCurve3D,
    locators::LocatorRegistry,
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    studio::{BookmarkManager, CameraBookmark, StudioShellState},
    subd::SubdCage,
    trim_extend::CurveOnSurface2D,
};
use oblikovati_session::files::FileWorkspace;
use oblikovati_session::selection::SurfacePickFilter;
use std::collections::{BTreeMap, BTreeSet};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SceneObjKind {
    Surface,
    Curve,
    Light,
    Subd,
    PointCloud,
    Locator,
    HighlightCurve,
}

#[derive(Clone, Debug)]
pub(super) struct SceneObj {
    pub id: String,
    pub kind: SceneObjKind,
    pub layer: String,
    pub shader: Option<String>,
    pub group: Option<String>,
    pub templated: bool,
    pub referenced: bool,
    pub visible: bool,
    pub depth: f64,
    pub bounds_min: [f64; 3],
    pub bounds_max: [f64; 3],
    pub patch: Option<NurbsSurfacePatch>,
    pub curve: Option<NurbsCurve3D>,
    pub subd: Option<SubdCage>,
    pub cloud_points: Vec<[f64; 3]>,
}

impl SceneObj {
    pub(super) fn surface(id: impl Into<String>, patch: NurbsSurfacePatch) -> Self {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for row in &patch.cv_grid {
            for pt in row {
                for k in 0..3 {
                    min[k] = min[k].min(pt[k]);
                    max[k] = max[k].max(pt[k]);
                }
            }
        }
        Self {
            id: id.into(),
            kind: SceneObjKind::Surface,
            layer: "Default Layer".into(),
            shader: None,
            group: None,
            templated: false,
            referenced: false,
            visible: true,
            depth: 0.0,
            bounds_min: min,
            bounds_max: max,
            patch: Some(patch),
            curve: None,
            subd: None,
            cloud_points: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct GridPresetState {
    pub spacing_mm: f64,
    pub subdivisions: u32,
}

impl Default for GridPresetState {
    fn default() -> Self {
        Self {
            spacing_mm: 100.0,
            subdivisions: 4,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct ViewDisplayState {
    pub is_ortho_top: bool,
    pub near_clip_mm: f64,
    pub far_clip_mm: f64,
    pub distant_clipped: bool,
    pub view_both_on: bool,
    pub view_flip_on: bool,
    pub mirror_axis: &'static str,
    pub non_prop_scale: Option<(f64, f64)>,
    pub non_prop_active: bool,
    pub calibrated_displays: BTreeMap<String, f64>,
    pub active_display: String,
    pub true_scale_active: bool,
    pub ortho_height_mm: f64,
    pub saved_ortho_height_mm: f64,
    pub active_tool_before_view: Option<String>,
    pub viewing_options_open: bool,
    pub mouse_actions_verified: [bool; 3],
    pub original_eye: [f64; 3],
    pub original_target: [f64; 3],
    pub original_up: [f64; 3],
    pub original_fov_deg: f64,
    pub look_at_camera: Option<NamedViewCamera>,
    pub look_around_point: Option<[f64; 3]>,
}

impl Default for ViewDisplayState {
    fn default() -> Self {
        let cam = NavPickWorld::default_iso_camera();
        Self {
            is_ortho_top: false,
            near_clip_mm: 1.0,
            far_clip_mm: 500.0,
            distant_clipped: false,
            view_both_on: false,
            view_flip_on: false,
            mirror_axis: "XZ",
            non_prop_scale: None,
            non_prop_active: false,
            calibrated_displays: BTreeMap::new(),
            active_display: "A".into(),
            true_scale_active: false,
            ortho_height_mm: 500.0,
            saved_ortho_height_mm: 500.0,
            active_tool_before_view: None,
            viewing_options_open: false,
            mouse_actions_verified: [false; 3],
            original_eye: cam.eye,
            original_target: cam.target,
            original_up: cam.up,
            original_fov_deg: cam.fov.to_degrees(),
            look_at_camera: None,
            look_around_point: None,
        }
    }
}

#[derive(cucumber::World)]
pub(super) struct NavPickWorld {
    pub owner: TestDesktopOwner,
    pub studio: StudioShellState,
    pub construction_aids: ConstructionAidRegistry,
    pub locators: LocatorRegistry,
    pub camera: NamedViewCamera,
    pub camera_history: Vec<NamedViewCamera>,
    pub bookmarks: BookmarkManager,
    pub created_cameras: Vec<CameraBookmark>,
    pub grid: GridPresetState,
    pub view: ViewDisplayState,
    pub scene: Vec<SceneObj>,
    pub selection_sets: BTreeMap<String, Vec<String>>,
    pub group_shaders: BTreeMap<String, String>,
    pub picked_objects: BTreeSet<String>,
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
    pub active_filter: GuiSurfacePickFilter,
    pub session_filter: SurfacePickFilter,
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
    pub active_cplane_deleted: bool,
}

impl std::fmt::Debug for NavPickWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NavPickWorld")
            .field("active_tool", &self.active_tool)
            .field("prompt_line", &self.prompt_line)
            .field("picked_objects", &self.picked_objects)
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
            owner,
            studio: StudioShellState::default(),
            construction_aids: ConstructionAidRegistry::default(),
            locators: LocatorRegistry::new(),
            camera: Self::default_iso_camera(),
            camera_history: Vec::new(),
            bookmarks: BookmarkManager::new(),
            created_cameras: Vec::new(),
            grid: GridPresetState::default(),
            view: ViewDisplayState::default(),
            scene: Vec::new(),
            selection_sets: BTreeMap::new(),
            group_shaders: BTreeMap::new(),
            picked_objects: BTreeSet::new(),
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
            active_filter: GuiSurfacePickFilter::All,
            session_filter: SurfacePickFilter::All,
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
            active_cplane_deleted: false,
        }
    }
}

impl NavPickWorld {
    pub(super) fn default_iso_camera() -> NamedViewCamera {
        let az = 45.0_f64.to_radians();
        let el = 30.0_f64.to_radians();
        let r = 380.0;
        let eye = [
            r * el.cos() * az.sin(),
            -r * el.cos() * az.cos(),
            r * el.sin(),
        ];
        NamedViewCamera {
            eye,
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            fov: 44.0_f64.to_radians(),
            projection: PERSPECTIVE_PROJECTION,
        }
    }

    pub(super) fn set_camera_from_angles(&mut self, az_deg: f64, el_deg: f64, dist: f64) {
        let az = az_deg.to_radians();
        let el = el_deg.to_radians();
        let t = self.camera.target;
        self.camera.eye = [
            t[0] + dist * el.cos() * az.sin(),
            t[1] - dist * el.cos() * az.cos(),
            t[2] + dist * el.sin(),
        ];
        self.camera.up = [0.0, 0.0, 1.0];
        self.camera.validate().expect("valid camera");
    }

    pub(super) fn set_ortho_camera(&mut self) {
        self.camera.projection = ORTHOGRAPHIC_PROJECTION;
        self.camera.eye = [0.0, -300.0, 0.0];
        self.camera.target = [0.0, 0.0, 0.0];
        self.camera.up = [0.0, 0.0, 1.0];
    }

    pub(super) fn snapshot_camera(&mut self) {
        self.view.original_eye = self.camera.eye;
        self.view.original_target = self.camera.target;
        self.view.original_up = self.camera.up;
        self.view.original_fov_deg = self.camera.fov.to_degrees();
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
        if let Some(layer) = self.studio.layers.layer_by_name(name) {
            return layer.id;
        }
        self.studio
            .layers
            .create_layer(name, [0.5, 0.6, 0.7, 1.0])
            .expect("create layer")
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
    world.picked_objects.clear();
    world.picked_cvs.clear();
    world.picked_blend_points.clear();
    world.picked_edit_point = None;
    world.picked_cos_indices.clear();
    world.picked_chain.clear();
    world.picked_subd_faces.clear();
    world.picked_subd_edges.clear();
}
