// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state types for interactive 3D Sketch Line authoring.
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

/// Category of an entry in the 3D sketch selection/snap candidate list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSpatialCandidateKind {
    Point,
    CurvePoint,
    Curve,
    Constraint,
}

/// One clickable candidate in the 3D sketch overlap picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSpatialCandidate {
    pub label: String,
    pub kind: GuiSpatialCandidateKind,
}

/// Live UI state published by DesktopOwner for the active 3D Sketch Line tool.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSpatialLineState {
    pub active: bool,
    pub first_point: Option<[f64; 3]>,
    pub triad_origin: [f64; 3],
    pub plane_index: u8,
    pub ortho_guides: bool,
    pub dynamic_input_enabled: bool,
    pub dynamic_input_visible: bool,
    pub length_text: String,
    pub length_locked: bool,
    pub length_tooltip: Option<String>,
    pub second_text: String,
    pub second_active: bool,
    pub snap_object: bool,
    pub infer_constraints: bool,
    pub show_constraints: bool,
    pub coincident_error: bool,
    pub selected_line: Option<(DocumentSketchId, SketchEntityId)>,
    pub reposition_preview: bool,
    pub selected_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub pick_cue: Option<String>,
    pub candidates: Vec<GuiSpatialCandidate>,
    pub last_command_was_line: bool,
    pub status_prompt: Option<String>,
    pub hud_pixel: [i32; 2],
    pub length_annotations: Vec<([i32; 2], String)>,
}
