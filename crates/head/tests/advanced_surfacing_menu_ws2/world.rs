// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World, real Oblikovati Studio/Layer/Document state, and Background steps
//! for M49 Wave 11-F (Workspace Menu Part 2 — File I/O, PDM, Bridges & Layer Manager).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::{
    BookmarkManager, CameraBookmark, DEFAULT_LAYER_ID, DisplayLayerManager, StudioShellState,
};
use oblikovati_model::surfacing::{SymmetryLayerState, SymmetryPlane};
use oblikovati_session::files::FileWorkspace;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Clone)]
pub(super) struct Ws2Wake;

impl DispatchWakeup for Ws2Wake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type Ws2Owner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    Ws2Wake,
>;

#[derive(Clone, Debug)]
pub(super) struct StageTab {
    pub path: Option<String>,
    pub dirty: bool,
    pub surface_ids: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct StageSetManifest {
    pub members: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct LayerFolder {
    pub name: String,
    pub parent: Option<String>,
    pub layer_ids: BTreeSet<u32>,
}

#[derive(Clone, Debug)]
pub(super) struct SavedSceneBlob {
    pub surface_names: Vec<String>,
    pub layers_json: String,
    pub bookmarks_json: String,
    pub version: u32,
}

#[derive(Clone, Debug, Default)]
pub(super) struct FileStageState {
    pub stages: Vec<StageTab>,
    pub active_stage: usize,
    pub saved_blobs: BTreeMap<String, SavedSceneBlob>,
    pub stage_sets: BTreeMap<String, StageSetManifest>,
    pub pending_import_surfaces: Vec<String>,
    pub pending_import_layer: Option<String>,
    pub last_import_batch: Vec<String>,
    pub pending_stage_set_path: Option<String>,
    pub missing_stage_members: Vec<String>,
    pub prompt_kind: Option<String>,
    pub file_browser_prompted: bool,
    pub option_window_settings: Vec<String>,
    pub variant_sets: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct PdmVaultState {
    pub client_installed: bool,
    pub login_dialog_open: bool,
    pub auth_mode: String,
    pub username_enabled: bool,
    pub password_enabled: bool,
    pub logged_in: bool,
    pub vault_client_opened: bool,
    pub active_doc_vault_folder: String,
    pub vault_browser_folder: String,
    pub checked_out_file: Option<String>,
    pub checked_out_by: Option<String>,
    pub opened_read_only: bool,
    pub displayed_lock_owner: Option<String>,
    pub local_edits_present: bool,
    pub local_snapshot_version: u32,
    pub vault_latest_version: u32,
    pub server_drop_on_checkin: bool,
    pub options_window_open: bool,
    pub include_referenced_files: bool,
    pub keychain_has_credentials: bool,
    pub profile_file_contents: String,
    pub confirm_discard_prompt: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct BridgePrintViewerState {
    pub printer_configured: bool,
    pub print_preview_shown: bool,
    pub print_confirmed_sent: bool,
    pub print_destination: String,
    pub animation_app_installed: bool,
    pub animation_transferred_surfaces: Vec<(String, String, String)>,
    pub bridge_error_notice: Option<String>,
    pub viz_app_installed: bool,
    pub viz_scene_opened: bool,
    pub viz_transferred_variants: Vec<String>,
    pub signed_in_account: bool,
    pub share_connector_configured: bool,
    pub shared_view_confirm_required: bool,
    pub shared_view_url: Option<String>,
    pub image_path: Option<String>,
    pub image_has_alpha: bool,
    pub image_viewer_open: bool,
    pub image_checkerboard_visible: bool,
}

#[derive(Clone, Debug)]
pub(super) struct AssignUndoRecord {
    pub moves: Vec<(String, u32)>,
}

#[derive(cucumber::World)]
pub(super) struct MenuWs2World {
    pub owner: Ws2Owner,
    pub studio: StudioShellState,
    pub symmetry: SymmetryLayerState,
    pub surfaces: BTreeMap<String, NurbsSurfacePatch>,
    pub curves: BTreeMap<String, NurbsCurve3D>,
    pub surface_shaders: BTreeMap<String, String>,
    pub groups: BTreeMap<String, Vec<String>>,
    pub picked_surfaces: BTreeSet<String>,
    pub picked_group: Option<String>,
    pub selected_layer_ids: BTreeSet<u32>,
    pub individually_hidden: BTreeSet<String>,
    pub colored_layer_ids: BTreeSet<u32>,
    pub folders: BTreeMap<String, LayerFolder>,
    pub target_folder: Option<String>,
    pub hide_unused_layers: bool,
    pub undo_assign_stack: Vec<AssignUndoRecord>,
    pub continuity_evaluated_across_plane: bool,
    pub realized_mirrored_surfaces: Vec<String>,
    pub file_state: FileStageState,
    pub pdm: PdmVaultState,
    pub bridge: BridgePrintViewerState,
}

impl std::fmt::Debug for MenuWs2World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuWs2World")
            .field("surfaces", &self.surfaces.len())
            .field("layers", &self.studio.layers.len())
            .field("stages", &self.file_state.stages.len())
            .field("pdm_logged_in", &self.pdm.logged_in)
            .finish()
    }
}

impl Default for MenuWs2World {
    fn default() -> Self {
        let observations = DesktopObservations::default();
        let files = MemoryDocumentFiles::default();
        let workspace = FileWorkspace::new(observations.clone(), files.clone());
        let mut owner = DesktopOwner::new(
            workspace,
            OwnerThreadGuids::default(),
            observations,
            "test".into(),
            Ws2Wake,
            DesktopDispatchOptions::default(),
        );
        owner
            .create_part_document()
            .expect("create active part document");
        let mut bookmarks = BookmarkManager::new();
        let cam = CameraBookmark::new(
            "Default",
            [10.0, 10.0, 10.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            45.0,
        )
        .expect("default camera bookmark");
        bookmarks.save(cam).expect("save default bookmark");
        let studio = StudioShellState {
            bookmarks,
            ..Default::default()
        };

        let mut file_state = FileStageState::default();
        file_state.stages.push(StageTab {
            path: None,
            dirty: false,
            surface_ids: Vec::new(),
        });

        Self {
            owner,
            studio,
            symmetry: SymmetryLayerState::new("Default Layer", SymmetryPlane::world_xz()),
            surfaces: BTreeMap::new(),
            curves: BTreeMap::new(),
            surface_shaders: BTreeMap::new(),
            groups: BTreeMap::new(),
            picked_surfaces: BTreeSet::new(),
            picked_group: None,
            selected_layer_ids: BTreeSet::new(),
            individually_hidden: BTreeSet::new(),
            colored_layer_ids: BTreeSet::new(),
            folders: BTreeMap::new(),
            target_folder: None,
            hide_unused_layers: false,
            undo_assign_stack: Vec::new(),
            continuity_evaluated_across_plane: false,
            realized_mirrored_surfaces: Vec::new(),
            file_state,
            pdm: PdmVaultState {
                username_enabled: true,
                password_enabled: true,
                vault_latest_version: 1,
                local_snapshot_version: 1,
                ..Default::default()
            },
            bridge: BridgePrintViewerState::default(),
        }
    }
}

impl MenuWs2World {
    pub(super) fn add_surface(&mut self, name: &str, y_offset: f64, layer_id: u32) -> String {
        let patch = make_nurbs_patch(y_offset);
        self.surfaces.insert(name.to_string(), patch);
        self.surface_shaders
            .entry(name.to_string())
            .or_insert_with(|| "GlossyPaint".to_string());
        self.studio
            .layers
            .assign_object(name, layer_id)
            .expect("assign surface to layer");
        if let Some(stage) = self.file_state.stages.get_mut(self.file_state.active_stage) {
            stage.surface_ids.push(name.to_string());
        }
        name.to_string()
    }

    pub(super) fn ensure_layer(&mut self, name: &str) -> u32 {
        if let Some(layer) = self.studio.layers.layer_by_name(name) {
            return layer.id;
        }
        self.studio
            .layers
            .create_layer(name, [0.5, 0.5, 0.5, 1.0])
            .expect("create display layer")
    }

    pub(super) fn is_layer_visible_in_bar(&self, layer_id: u32) -> bool {
        let Some(layer) = self.studio.layers.layer(layer_id) else {
            return false;
        };
        if !self.hide_unused_layers || layer_id == DEFAULT_LAYER_ID {
            return true;
        }
        !layer.members.is_empty()
    }

    pub(super) fn is_surface_drawn(&self, name: &str) -> bool {
        if !self.surfaces.contains_key(name) || self.individually_hidden.contains(name) {
            return false;
        }
        self.studio.layers.is_object_visible(name)
    }

    pub(super) fn is_surface_pickable(&self, name: &str) -> bool {
        self.is_surface_drawn(name) && self.studio.layers.is_object_pickable(name)
    }

    pub(super) fn prune_unpickable_selection(&mut self) {
        let keep: BTreeSet<String> = self
            .picked_surfaces
            .iter()
            .filter(|s| self.is_surface_pickable(s))
            .cloned()
            .collect();
        self.picked_surfaces = keep;
    }

    pub(super) fn snapshot_blob(&self, version: u32) -> SavedSceneBlob {
        SavedSceneBlob {
            surface_names: self.surfaces.keys().cloned().collect(),
            layers_json: self.studio.layers.to_json().expect("serialize layers"),
            bookmarks_json: serde_json::to_string(&self.studio.bookmarks)
                .expect("serialize bookmarks"),
            version,
        }
    }

    pub(super) fn restore_blob(&mut self, blob: &SavedSceneBlob) {
        self.studio.layers =
            DisplayLayerManager::from_json(&blob.layers_json).expect("restore layers");
        self.studio.bookmarks =
            serde_json::from_str(&blob.bookmarks_json).expect("restore bookmarks");
        self.surfaces.clear();
        for (i, name) in blob.surface_names.iter().enumerate() {
            self.surfaces
                .insert(name.clone(), make_nurbs_patch(1.0 + i as f64));
        }
    }
}

pub(super) fn make_nurbs_patch(y_offset: f64) -> NurbsSurfacePatch {
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let x = (iu as f64) * 3.0;
            let y = y_offset + (iv as f64) * 2.5;
            let z = if (1..=2).contains(&iu) && (1..=2).contains(&iv) {
                0.6
            } else {
                0.0
            };
            row.push([x, y, z]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid bicubic patch")
}

pub(super) fn make_nurbs_curve(z_offset: f64) -> NurbsCurve3D {
    NurbsCurve3D::from_explicit(
        3,
        vec![
            [0.0, 0.0, z_offset],
            [3.0, 2.0, z_offset],
            [6.0, -1.0, z_offset],
            [9.0, 0.0, z_offset],
        ],
        Some(vec![1.0, 1.0, 1.0, 1.0]),
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
    )
    .expect("valid cubic curve")
}

pub(super) fn mirror_patch_across_plane(
    patch: &NurbsSurfacePatch,
    plane: &SymmetryPlane,
) -> NurbsSurfacePatch {
    let mut mirrored = Vec::with_capacity(patch.cv_grid.len());
    for row in &patch.cv_grid {
        let mut mrow = Vec::with_capacity(row.len());
        for pt in row {
            mrow.push(plane.mirror_point(*pt));
        }
        mirrored.push(mrow);
    }
    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        mirrored,
        patch.weights.clone(),
    )
    .expect("valid mirrored NURBS patch")
}

pub(super) fn resolve_bdd_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let p = PathBuf::from(root);
        assert!(p.is_dir(), "OBK_BDD_ROOT does not exist: {}", p.display());
        return Some(p);
    }
    let fallback = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios");
    fallback.is_dir().then_some(fallback)
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut MenuWs2World) {
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(
                true
            ))
            .expect("enable class-A surfacing workspace")
    );
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(state.advanced_surfacing.workspace_enabled);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut MenuWs2World) {
    let doc_id = world
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active part document");
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active part session");
    let _len = session.snapshot().work_geometry.features().len();
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut MenuWs2World) {
    assert_eq!(world.owner.active_surfacing_tool(), None);
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut MenuWs2World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
    world.picked_surfaces.clear();
}
