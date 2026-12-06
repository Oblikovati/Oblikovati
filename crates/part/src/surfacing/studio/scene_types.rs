// SPDX-License-Identifier: GPL-2.0-only
//! Core data types for the Studio scene workspace (`StudioSceneState` and entity records) (#4260).

use super::scene_export::StudioExportDialogOptions;
use crate::named_view::NamedViewCamera;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::mesh::{PointCloud3D, TriangleMesh};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::subd::SubdCage;
use std::collections::BTreeMap;

/// A NURBS surface entity managed in the Studio scene workspace.
#[derive(Clone, Debug)]
pub struct StudioSurfaceRecord {
    pub patch: NurbsSurfacePatch,
    pub transform_mm: [f64; 3],
    pub metadata: BTreeMap<String, String>,
    pub history_inputs: Vec<String>,
    pub history_broken: bool,
    pub group_id: Option<String>,
    pub is_instance: bool,
    pub master_id: Option<String>,
    pub is_reference: bool,
    pub shader_name: String,
}

impl StudioSurfaceRecord {
    pub fn new(patch: NurbsSurfacePatch) -> Self {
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
            shader_name: "GlossyPaint".to_string(),
        }
    }
}

/// A NURBS curve entity managed in the Studio scene workspace.
#[derive(Clone, Debug)]
pub struct StudioCurveRecord {
    pub curve: NurbsCurve3D,
    pub is_cos: bool,
    pub unused: bool,
}

/// Hierarchical group node in the Studio scene workspace.
#[derive(Clone, Debug, Default)]
pub struct StudioGroupNode {
    pub children: Vec<String>,
    pub child_groups: Vec<String>,
    pub transform_mm: [f64; 3],
}

/// Typed item stored on the Studio clipboard.
#[derive(Clone, Debug)]
pub enum StudioClipboardItem {
    Surface {
        name: String,
        surface: StudioSurfaceRecord,
    },
    Curve {
        name: String,
        curve: StudioCurveRecord,
    },
}

/// Keyframed animation channel on a Studio scene object.
#[derive(Clone, Debug)]
pub struct StudioAnimChannel {
    pub object: String,
    pub axis: String,
    pub keys: Vec<(u32, f64)>,
    pub overshoots: bool,
}

impl StudioAnimChannel {
    /// Evaluate channel value at `frame` via clamped piecewise-linear interpolation.
    pub fn eval_at(&self, frame: u32) -> f64 {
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

    /// Returns `true` when all keys share the same value and the curve does not overshoot.
    pub fn is_static(&self) -> bool {
        if self.overshoots {
            return false;
        }
        let Some((_, first)) = self.keys.first() else {
            return true;
        };
        self.keys
            .iter()
            .all(|(_, v)| (*v - *first).abs() < crate::tolerances::DIRECTION_TOL)
    }
}

/// Sketch canvas plane optionally attached to a construction plane.
#[derive(Clone, Debug)]
pub struct StudioCanvasPlane {
    pub is_construction_plane: bool,
    pub has_image: bool,
    pub transparent_bg: bool,
    pub paint_layers: Vec<String>,
}

/// Scene shader asset with optional texture path and embedded bytes.
#[derive(Clone, Debug, Default)]
pub struct StudioShaderAsset {
    pub texture_path: Option<String>,
    pub embedded_bytes: Option<Vec<u8>>,
    pub assigned_surfaces: Vec<String>,
}

/// Projective texture binding a surface to its parent shader.
#[derive(Clone, Debug)]
pub struct StudioProjectiveTexture {
    pub surface: String,
    pub parent_shader: String,
}

/// Saved scene checkpoint snapshot.
#[derive(Clone, Debug)]
pub struct StudioCheckpoint {
    pub name: String,
    pub is_user_named: bool,
    pub surfaces: BTreeMap<String, StudioSurfaceRecord>,
}

/// Live Studio scene workspace owned by `DesktopOwner` for Edit, Delete, Hierarchy,
/// Clipboard, Cleanup, Checkpoints, References, and Export operations (#4260).
#[derive(Clone, Debug)]
pub struct StudioSceneState {
    pub surfaces: BTreeMap<String, StudioSurfaceRecord>,
    pub curves: BTreeMap<String, StudioCurveRecord>,
    pub groups: BTreeMap<String, StudioGroupNode>,
    pub selection: Vec<String>,
    pub selection_sets: BTreeMap<String, Vec<String>>,
    pub clipboard: Vec<StudioClipboardItem>,
    pub undo_depth: usize,
    pub undo_entries: Vec<usize>,
    pub last_command: Option<String>,
    pub reinvoked_command: Option<String>,
    pub reinvoked_selection: Vec<String>,
    pub anim_channels: Vec<StudioAnimChannel>,
    pub anim_object_x: f64,
    pub current_frame: u32,
    pub legacy_animation_data: Vec<String>,
    pub modern_actions: Vec<String>,
    pub canvases: Vec<StudioCanvasPlane>,
    pub guidelines: Vec<String>,
    pub shaders: BTreeMap<String, StudioShaderAsset>,
    pub projections: Vec<StudioProjectiveTexture>,
    pub lights: Vec<String>,
    pub cameras: Vec<NamedViewCamera>,
    pub checkpoints: Vec<StudioCheckpoint>,
    pub max_auto_checkpoints: usize,
    pub subd_cage: Option<SubdCage>,
    pub mesh: Option<TriangleMesh>,
    pub cloud: Option<PointCloud3D>,
    pub cloud_source_points: usize,
    pub cloud_max_points: Option<usize>,
    pub markup_strokes: Vec<Vec<[f64; 2]>>,
    pub active_file: String,
    pub references: BTreeMap<String, Vec<String>>,
    pub pending_import_text: Option<String>,
    pub pending_import_layers: Vec<String>,
    pub export_options: StudioExportDialogOptions,
    pub exported_text: String,
    pub exported_files: BTreeMap<String, Vec<u8>>,
    pub exported_rgba: Option<(u32, u32, Vec<u8>)>,
    pub exported_is_flattened: bool,
    pub exported_slice_count: usize,
    pub max_bezier_deviation_mm: f64,
    pub prompt_message: Option<String>,
    pub pending_confirmation: Option<String>,
    pub warning_message: Option<String>,
    pub highlighted_open_edges: usize,
}

impl Default for StudioSceneState {
    fn default() -> Self {
        Self {
            surfaces: BTreeMap::new(),
            curves: BTreeMap::new(),
            groups: BTreeMap::new(),
            selection: Vec::new(),
            selection_sets: BTreeMap::new(),
            clipboard: Vec::new(),
            undo_depth: 50,
            undo_entries: Vec::new(),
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
            subd_cage: None,
            mesh: None,
            cloud: None,
            cloud_source_points: 0,
            cloud_max_points: None,
            markup_strokes: Vec::new(),
            active_file: "scene.wire".to_string(),
            references: BTreeMap::new(),
            pending_import_text: None,
            pending_import_layers: Vec::new(),
            export_options: StudioExportDialogOptions::default(),
            exported_text: String::new(),
            exported_files: BTreeMap::new(),
            exported_rgba: None,
            exported_is_flattened: false,
            exported_slice_count: 0,
            max_bezier_deviation_mm: f64::INFINITY,
            prompt_message: None,
            pending_confirmation: None,
            warning_message: None,
            highlighted_open_edges: 0,
        }
    }
}
