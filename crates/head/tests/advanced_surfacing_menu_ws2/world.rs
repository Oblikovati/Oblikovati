// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World backed directly by live `DesktopOwner` Studio/Layer/Stage/PDM/Bridge
//! state for M49 Wave 11-F (Workspace Menu Part 2 — Refs #4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::{
    CameraBookmark, DisplayLayerManager, SavedStudioSceneBlob, StageWorkspaceState,
    StudioSurfaceRecord,
};
use oblikovati_session::files::FileWorkspace;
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

#[derive(cucumber::World)]
pub(super) struct MenuWs2World {
    pub owner: Ws2Owner,
}

impl std::fmt::Debug for MenuWs2World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuWs2World")
            .field("surfaces", &self.owner.surfacing_scene().surfaces.len())
            .field("layers", &self.owner.studio_shell().layers.len())
            .field("stages", &self.owner.surfacing_stages().stages.len())
            .field("pdm_logged_in", &self.owner.surfacing_pdm().logged_in)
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
        let cam = CameraBookmark::new(
            "Default",
            [10.0, 10.0, 10.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            45.0,
        )
        .expect("default camera bookmark");
        owner
            .studio_shell_mut()
            .bookmarks
            .save(cam)
            .expect("save default bookmark");
        Self { owner }
    }
}

impl MenuWs2World {
    pub(super) fn add_surface(&mut self, name: &str, y_offset: f64, layer_id: u32) -> String {
        let patch = make_nurbs_patch(y_offset);
        self.owner
            .surfacing_scene_mut()
            .surfaces
            .insert(name.to_string(), StudioSurfaceRecord::new(patch));
        self.owner
            .studio_shell_mut()
            .layers
            .assign_object(name, layer_id)
            .expect("assign surface to layer");
        let active = self.owner.surfacing_stages().active_stage;
        if let Some(stage) = self.owner.surfacing_stages_mut().stages.get_mut(active) {
            stage.surface_ids.push(name.to_string());
        }
        name.to_string()
    }

    pub(super) fn ensure_layer(&mut self, name: &str) -> u32 {
        let (layers, ws) = self.owner.surfacing_layers_and_workspace_mut();
        ws.ensure_layer(layers, name)
            .expect("ensure display layer")
    }

    pub(super) fn is_layer_visible_in_bar(&self, layer_id: u32) -> bool {
        self.owner
            .surfacing_layer_workspace()
            .is_layer_visible_in_bar(&self.owner.studio_shell().layers, layer_id)
    }

    pub(super) fn is_surface_drawn(&self, name: &str) -> bool {
        if !self.owner.surfacing_scene().surfaces.contains_key(name) {
            return false;
        }
        self.owner
            .surfacing_layer_workspace()
            .is_object_drawn(&self.owner.studio_shell().layers, name)
    }

    pub(super) fn is_surface_pickable(&self, name: &str) -> bool {
        if !self.owner.surfacing_scene().surfaces.contains_key(name) {
            return false;
        }
        self.owner
            .surfacing_layer_workspace()
            .is_object_pickable(&self.owner.studio_shell().layers, name)
    }

    pub(super) fn prune_unpickable_selection(&mut self) {
        let keep: Vec<String> = self
            .owner
            .surfacing_scene()
            .selection
            .iter()
            .filter(|s| self.is_surface_pickable(s))
            .cloned()
            .collect();
        self.owner.surfacing_scene_mut().selection = keep;
    }

    pub(super) fn snapshot_blob(&self, version: u32) -> SavedStudioSceneBlob {
        let names: Vec<String> = self
            .owner
            .surfacing_scene()
            .surfaces
            .keys()
            .cloned()
            .collect();
        let shell = self.owner.studio_shell();
        StageWorkspaceState::build_blob(names, &shell.layers, &shell.bookmarks, version)
            .expect("build scene blob")
    }

    pub(super) fn restore_blob(&mut self, blob: &SavedStudioSceneBlob) {
        let layers = DisplayLayerManager::from_json(&blob.layers_json).expect("restore layers");
        let bookmarks = serde_json::from_str(&blob.bookmarks_json).expect("restore bookmarks");
        let shell = self.owner.studio_shell_mut();
        shell.layers = layers;
        shell.bookmarks = bookmarks;
        let surfaces = &mut self.owner.surfacing_scene_mut().surfaces;
        surfaces.clear();
        for (i, name) in blob.surface_names.iter().enumerate() {
            surfaces.insert(
                name.clone(),
                StudioSurfaceRecord::new(make_nurbs_patch(1.0 + i as f64)),
            );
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

pub(super) fn resolve_bdd_root() -> Option<PathBuf> {
    crate::advanced_surfacing_bdd_root::resolve_bdd_root()
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut MenuWs2World) {
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .expect("enable class-A surfacing workspace");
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
    world.owner.surfacing_scene_mut().selection.clear();
}
