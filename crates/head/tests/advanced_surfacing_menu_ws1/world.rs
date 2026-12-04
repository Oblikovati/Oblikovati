// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World backed by real Oblikovati Studio, Layer, Locator, NURBS, SubD,
//! and Mesh types for M49 Wave 11-E Workspace Menu (Part 1) BDD scenarios.

use super::harness::{Ws1Owner, new_part_owner};
use crate::files::MemoryDocumentFiles;
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::construction::ConstructionAidRegistry;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::locators::LocatorRegistry;
use oblikovati_model::surfacing::mesh::{PointCloud3D, TriangleMesh};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::{DisplayLayerManager, StudioShellState};
use oblikovati_model::surfacing::subd::SubdCage;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub(super) struct SceneSurface {
    pub patch: NurbsSurfacePatch,
    pub transform_mm: [f64; 3],
    pub metadata: BTreeMap<String, String>,
    pub history_inputs: Vec<String>,
    pub history_broken: bool,
    pub group_id: Option<String>,
    pub is_instance: bool,
    pub master_id: Option<String>,
    pub is_reference: bool,
}

impl SceneSurface {
    pub(super) fn new(patch: NurbsSurfacePatch) -> Self {
        Self {
            patch,
            transform_mm: [0.0; 3],
            metadata: BTreeMap::new(),
            history_inputs: Vec::new(),
            history_broken: false,
            group_id: None,
            is_instance: false,
            master_id: None,
            is_reference: false,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct SceneCurve {
    pub curve: NurbsCurve3D,
    pub is_cos: bool,
    pub unused: bool,
}

#[derive(Clone, Debug)]
pub(super) struct SceneGroup {
    pub children: Vec<String>,
    pub child_groups: Vec<String>,
    pub transform_mm: [f64; 3],
}

#[derive(Clone, Debug)]
pub(super) enum ClipboardItem {
    Surface { name: String, surface: SceneSurface },
    Curve { name: String, curve: SceneCurve },
}

#[derive(Clone, Debug)]
pub(super) enum UndoEntry {
    MoveSurface {
        name: String,
        before_patch: NurbsSurfacePatch,
        after_patch: NurbsSurfacePatch,
    },
    CutSurface {
        name: String,
        surface: SceneSurface,
    },
    Generic(usize),
}

#[derive(Clone, Debug)]
pub(super) struct AnimChannel {
    pub object: String,
    pub axis: String,
    pub keys: Vec<(u32, f64)>,
    pub overshoots: bool,
}

impl AnimChannel {
    pub(super) fn eval_at(&self, frame: u32) -> f64 {
        if self.keys.is_empty() {
            return 0.0;
        }
        if frame <= self.keys[0].0 {
            return self.keys[0].1;
        }
        let last = self.keys[self.keys.len() - 1];
        if frame >= last.0 {
            return last.1;
        }
        for w in self.keys.windows(2) {
            let (f0, v0) = w[0];
            let (f1, v1) = w[1];
            if frame >= f0 && frame <= f1 {
                let t = (frame - f0) as f64 / (f1 - f0).max(1) as f64;
                return v0 + (v1 - v0) * t;
            }
        }
        last.1
    }

    pub(super) fn is_static(&self) -> bool {
        if self.overshoots {
            return false;
        }
        let Some((_, first)) = self.keys.first() else {
            return true;
        };
        self.keys.iter().all(|(_, v)| (*v - *first).abs() < 1e-9)
    }
}

#[derive(Clone, Debug)]
pub(super) struct CanvasPlane {
    pub is_construction_plane: bool,
    pub has_image: bool,
    pub transparent_bg: bool,
    pub paint_layers: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct SceneShader {
    pub texture_path: Option<String>,
    pub embedded_bytes: Option<Vec<u8>>,
    pub assigned_surfaces: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct ProjectiveTexture {
    pub surface: String,
    pub parent_shader: String,
}

#[derive(Clone, Debug)]
pub(super) struct CheckpointEntry {
    pub name: String,
    pub is_user_named: bool,
    pub surface_snapshots: BTreeMap<String, SceneSurface>,
}

#[derive(Clone, Debug)]
pub(super) struct RecentFileEntry {
    pub path: String,
    pub pinned: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct ExportOptionsState {
    pub format: String,
    pub show_tessellation: bool,
    pub show_keep_topology: bool,
}

#[derive(cucumber::World)]
pub(super) struct MenuWs1World {
    pub owner: Ws1Owner,
    pub files: MemoryDocumentFiles,
    pub shell: StudioShellState,
    pub layers: DisplayLayerManager,
    pub locators: LocatorRegistry,
    pub construction_aids: ConstructionAidRegistry,

    // Scene entities
    pub surfaces: BTreeMap<String, SceneSurface>,
    pub curves: BTreeMap<String, SceneCurve>,
    pub groups: BTreeMap<String, SceneGroup>,
    pub selection: Vec<String>,
    pub selection_sets: BTreeMap<String, Vec<String>>,
    pub clipboard: Vec<ClipboardItem>,

    // Undo / redo / reinvoke
    pub undo_stack: Vec<UndoEntry>,
    pub redo_stack: Vec<UndoEntry>,
    pub undo_depth: usize,
    pub last_command: Option<String>,
    pub reinvoked_command: Option<String>,
    pub reinvoked_selection: Vec<String>,

    // Animation, canvas, guidelines, shaders, lights, cameras
    pub anim_channels: Vec<AnimChannel>,
    pub anim_object_x: f64,
    pub current_frame: u32,
    pub legacy_animation_data: Vec<String>,
    pub modern_actions: Vec<String>,
    pub canvases: Vec<CanvasPlane>,
    pub guidelines: Vec<String>,
    pub shaders: BTreeMap<String, SceneShader>,
    pub projections: Vec<ProjectiveTexture>,
    pub lights: Vec<String>,
    pub cameras: Vec<NamedViewCamera>,

    // File menu: checkpoints, recent files, references, markup, mesh, subd, cloud
    pub checkpoints: Vec<CheckpointEntry>,
    pub max_auto_checkpoints: usize,
    pub recent_files: Vec<RecentFileEntry>,
    pub subd_cage: Option<SubdCage>,
    pub mesh: Option<TriangleMesh>,
    pub cloud: Option<PointCloud3D>,
    pub cloud_source_points: usize,
    pub cloud_max_points: Option<usize>,
    pub markup_strokes: Vec<Vec<[f64; 2]>>,
    pub active_file: String,
    pub references: BTreeMap<String, Vec<String>>,
    pub reference_import_refused: bool,
    pub pending_import_text: Option<String>,
    pub pending_import_layers: Vec<String>,

    // Export / UI feedback state
    pub export_options: ExportOptionsState,
    pub exported_text: String,
    pub exported_files: BTreeMap<String, Vec<u8>>,
    pub exported_rgba: Option<(u32, u32, Vec<u8>)>,
    pub exported_is_flattened: bool,
    pub exported_slice_count: usize,
    pub max_bezier_deviation_mm: f64,
    pub prompt_message: Option<String>,
    pub pending_confirmation: Option<String>,
    pub edit_menu_copy_enabled: bool,
    pub warning_message: Option<String>,
    pub highlighted_open_edges: usize,
    pub selection_set_refused: bool,
    pub listed_image_refs: Vec<String>,
}

impl std::fmt::Debug for MenuWs1World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuWs1World")
            .field("surfaces", &self.surfaces.len())
            .field("curves", &self.curves.len())
            .field("groups", &self.groups.len())
            .field("selection", &self.selection)
            .finish()
    }
}

impl Default for MenuWs1World {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self {
            owner,
            files,
            shell: StudioShellState::default(),
            layers: DisplayLayerManager::new(),
            locators: LocatorRegistry::new(),
            construction_aids: ConstructionAidRegistry::default(),
            surfaces: BTreeMap::new(),
            curves: BTreeMap::new(),
            groups: BTreeMap::new(),
            selection: Vec::new(),
            selection_sets: BTreeMap::new(),
            clipboard: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            undo_depth: 50,
            last_command: None,
            reinvoked_command: None,
            reinvoked_selection: Vec::new(),
            anim_channels: Vec::new(),
            anim_object_x: 0.0,
            current_frame: 1,
            legacy_animation_data: Vec::new(),
            modern_actions: Vec::new(),
            canvases: Vec::new(),
            guidelines: Vec::new(),
            shaders: BTreeMap::new(),
            projections: Vec::new(),
            lights: Vec::new(),
            cameras: Vec::new(),
            checkpoints: Vec::new(),
            max_auto_checkpoints: 5,
            recent_files: Vec::new(),
            subd_cage: None,
            mesh: None,
            cloud: None,
            cloud_source_points: 0,
            cloud_max_points: None,
            markup_strokes: Vec::new(),
            active_file: "scene.wire".to_string(),
            references: BTreeMap::new(),
            reference_import_refused: false,
            pending_import_text: None,
            pending_import_layers: Vec::new(),
            export_options: ExportOptionsState::default(),
            exported_text: String::new(),
            exported_files: BTreeMap::new(),
            exported_rgba: None,
            exported_is_flattened: false,
            exported_slice_count: 0,
            max_bezier_deviation_mm: f64::INFINITY,
            prompt_message: None,
            pending_confirmation: None,
            edit_menu_copy_enabled: false,
            warning_message: None,
            highlighted_open_edges: 0,
            selection_set_refused: false,
            listed_image_refs: Vec::new(),
        }
    }
}

impl MenuWs1World {
    /// Recursively prune empty groups (null nodes) from bottom up.
    pub(super) fn prune_empty_groups(&mut self) -> usize {
        let mut removed = 0;
        loop {
            let empty_ids: Vec<String> = self
                .groups
                .iter()
                .filter(|(_, g)| g.children.is_empty() && g.child_groups.is_empty())
                .map(|(k, _)| k.clone())
                .collect();
            if empty_ids.is_empty() {
                break;
            }
            for id in empty_ids {
                self.groups.remove(&id);
                removed += 1;
                for g in self.groups.values_mut() {
                    g.child_groups.retain(|c| c != &id);
                }
            }
        }
        removed
    }

    /// Check whether importing `target` into `source` would create a reference cycle.
    pub(super) fn would_create_reference_cycle(&self, source: &str, target: &str) -> bool {
        if source == target {
            return true;
        }
        let mut stack = vec![target.to_string()];
        let mut visited = std::collections::BTreeSet::new();
        while let Some(cur) = stack.pop() {
            if cur == source {
                return true;
            }
            if !visited.insert(cur.clone()) {
                continue;
            }
            if let Some(deps) = self.references.get(&cur) {
                for d in deps {
                    stack.push(d.clone());
                }
            }
        }
        false
    }
}
