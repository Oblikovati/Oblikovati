// SPDX-License-Identifier: GPL-2.0-only
//! Domain-scoped BDD state containers owned by [`crate::world::BddWorld`].

use crate::{input::OsWindowInfo, steps::drawing::frame_probe::RgbaImage};
use std::{collections::BTreeMap, path::PathBuf};

/// Shell & OS window state tracked across black-box application lifecycle steps.
#[derive(Clone, Debug, Default)]
pub struct ShellBddState {
    pub active_document_id: Option<u64>,
    pub active_document_name: Option<String>,
    /// The file of the open document, to open it again after a save.
    pub active_document_path: Option<PathBuf>,
    pub staged_document_path: Option<PathBuf>,
    pub baseline_sketch_count: Option<usize>,
    pub open_documents: Vec<(String, u64)>,
    pub last_search_hits: Vec<String>,
    pub last_capture_path: Option<PathBuf>,
    pub os_window: Option<OsWindowInfo>,
    pub accessibility_bus_available: bool,
    pub body_properties_requested: bool,
    pub body_properties_open: bool,
    pub isolated_profile: bool,
    /// Object visibility captured right before a checklist toggle for "remains unchanged" checks.
    pub object_visibility_before_toggle: Option<oblikovati_api::wire::ObjectVisibilityView>,
    /// Live cameras captured right before each viewport navigation input, oldest first, so
    /// zoom/home/previous-view steps compare against the real pre-input view.
    pub cameras_before_navigation: Vec<oblikovati_api::wire::CameraView>,
    /// The interface settings file that the scenario exports or imports.
    pub settings_file: Option<PathBuf>,
    /// Places and sizes of windows and controls before the action that changes them, by name.
    pub places_before: BTreeMap<String, [i16; 4]>,
    /// The marks of the rows of a list before the action that must keep them, by name.
    pub marks_before: BTreeMap<String, bool>,
    /// The staged commands that the last step changed; "its" and "both" in a step mean them.
    pub rows_in_hand: Vec<String>,
    /// The height and the direction of the view before a command that moves it near the model.
    pub far_view: Option<(f64, [f64; 3])>,
    /// The number of the pointer shape before it goes to an edge of the window.
    pub pointer_before: Option<u32>,
    pub appearance: crate::steps::shell::appearance::AppearanceMemory,
}

/// 2D and 3D sketch authoring state tracked across sketch BDD steps.
#[derive(Clone, Debug, Default)]
pub struct SketchBddState {
    pub active_sketch_index: Option<i64>,
    pub entity_count: usize,
    pub last_dof: Option<i64>,
    pub active_sketch3d_id: Option<i64>,
    pub dof_indicators_visible: bool,
    pub active_dialog: Option<String>,
    pub selected_entities: Vec<String>,
    pub flags: BTreeMap<String, bool>,
    pub kv: BTreeMap<String, String>,
    pub counters: BTreeMap<String, usize>,
    pub last_spline_endpoint_id: Option<u64>,
}

/// Solid-modeling / part feature state tracked across solid-model BDD steps.
#[derive(Clone, Debug, Default)]
pub struct PartBddState {
    pub last_feature_id: Option<i64>,
    pub last_volume_cm3: Option<f64>,
    pub last_area_cm2: Option<f64>,
    /// The length of the edge that a chamfer or a fillet changes (cm).
    pub edge_length_cm: Option<f64>,
    /// The volume that a chamfer must remove (cm3).
    pub removed_cm3: Option<f64>,
    /// The lowest X of the body before a move (cm).
    pub last_place_cm: Option<f64>,
    /// The pixels and the borders of the preview that the last step saw.
    pub last_preview: Option<[usize; 5]>,
    /// The names of the presets that the scenario saved.
    pub presets: Vec<String>,
    pub last_feature_count: Option<usize>,
    /// The work plane, axis, or point that the picks of the scenario must give: a place on it (cm)
    /// and its direction.
    pub expected_datum: Option<[[f64; 3]; 2]>,
    pub active_dialog: Option<String>,
    pub last_face_count: Option<i64>,
    pub verified_planar_faces: usize,
    pub reference_key_count: usize,
    pub named_feature_kinds: BTreeMap<String, String>,
    /// Features that a Mirror scenario mirrors, and the volume change that they made together.
    pub mirror_sources: Vec<i64>,
    pub mirror_source_change_cm3: Option<f64>,
}

/// The components when a joint window opened.
#[derive(Clone, Debug, Default)]
pub struct JointView {
    /// The accepted placements, in the order of the components.
    pub poses: Vec<[f64; 16]>,
    /// The view; only for Drive, because its positions are only there.
    pub picture: Option<RgbaImage>,
}

/// Assembly occurrence, relationship, dialog, and BOM state tracked across assembly BDD steps.
#[derive(Clone, Debug, Default)]
pub struct AssemblyBddState {
    /// The pinned file of the assembly that the scenario opened.
    pub opened_fixture: Option<String>,
    pub occurrence_names: Vec<String>,
    pub grounded_occurrences: Vec<String>,
    pub relationship_names: Vec<String>,
    /// The joint whose browser menu the scenario used last; "the joint" in the next checks.
    pub menu_joint: Option<String>,
    pub selected_occurrence: Option<String>,
    pub active_dialog: Option<String>,
    pub last_error: Option<String>,
    /// What the view showed each time that a joint window opened, by the title of the window.
    pub joint_views: BTreeMap<String, Vec<JointView>>,
    /// The borders of the joint preview in the view before each change of its orientation.
    pub preview_marks: Vec<Option<[u32; 4]>>,
    /// Occurrence id and placement matrix captured before an action that must not move them.
    pub recorded_placements: Vec<(u64, [f64; 16])>,
}

/// Drawing sheet, view, dimension, table, and annotation state tracked across drawing BDD steps.
#[derive(Clone, Debug, Default)]
pub struct DrawingBddState {
    pub sheet_names: Vec<String>,
    pub active_sheet: Option<String>,
    pub view_names: Vec<String>,
    pub dimension_names: Vec<String>,
    pub annotation_names: Vec<String>,
    pub selected_view: Option<String>,
    pub selected_entity: Option<String>,
    pub model_reference: Option<String>,
}
