// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state types for interactive 3D Sketch Line authoring.
use crate::GuiOriginPlaneKind;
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

/// Active 3D Sketch Arc construction method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSpatialArcMode {
    ThreePoint,
    CenterPoint,
}

/// Last completed or started 3D sketch draw command for context-menu Repeat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialLastCommand {
    #[default]
    None,
    Line,
    ArcThreePoint,
    ArcCenterPoint,
    Bend,
    Point,
    Mirror,
}

/// Active selection target inside the 3D Sketch Mirror palette.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialMirrorPickMode {
    #[default]
    Select,
    MirrorPlane,
}

/// Live UI state for the floating 3D Sketch Mirror palette.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialMirrorState {
    pub active: bool,
    pub pick_mode: GuiSpatialMirrorPickMode,
    pub selected_source_count: usize,
    pub selected_plane: Option<GuiOriginPlaneKind>,
    pub can_apply: bool,
}

/// One placed 3D sketch dimension annotation projected to viewport screen pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSpatialDimensionAnnotation {
    pub id: SketchEntityId,
    pub label: String,
    pub driven: bool,
    pub selected: bool,
    pub screen_pixel: [i32; 2],
}

/// Live inline editor state for 3D Sketch Dimension (`Edit Dimension : d0` / `Driven Dimension : d0`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialDimensionEditorState {
    pub open: bool,
    pub title: String,
    pub value_text: String,
    pub driven: bool,
    pub screen_pixel: [i32; 2],
}

/// Live UI state for 3D Sketch Dimension tool and Driven Dimension mode.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialDimensionState {
    pub active: bool,
    pub driven_mode: bool,
    pub editor: GuiSpatialDimensionEditorState,
    pub annotations: Vec<GuiSpatialDimensionAnnotation>,
}

/// Live UI state for interactive 3D Sketch Point placement and Center Point mode.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSpatialPointState {
    pub active: bool,
    pub center_point_mode: bool,
    pub coords_visible: bool,
    pub coord_focus: u8,
    pub coord_text: [String; 3],
    pub coord_locked: [bool; 3],
    pub coord_values_mm: [f64; 3],
}

/// Live UI state published by DesktopOwner for active 3D Sketch Line/Arc tools.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSpatialLineState {
    pub active: bool,
    pub point: GuiSpatialPointState,
    pub arc_mode: Option<GuiSpatialArcMode>,
    pub arc_stage: u8,
    pub first_point: Option<[f64; 3]>,
    pub triad_origin: [f64; 3],
    pub plane_index: u8,
    pub ortho_guides: bool,
    pub dynamic_input_enabled: bool,
    pub dynamic_input_visible: bool,
    pub dynamic_dimension_visible: bool,
    pub dynamic_angle_visible: bool,
    pub dynamic_dimension_text: String,
    pub dynamic_angle_text: String,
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
    pub selected_line_construction: bool,
    pub selected_arc: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_spline: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_spline_construction: bool,
    pub selected_spline_curvature: bool,
    pub selected_spline_polygon_visible: bool,
    pub selected_point: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_point_is_center: bool,
    pub selected_point_spline_polygon_visible: Option<bool>,
    pub selected_arc_construction: bool,
    pub selected_arc_curvature: bool,
    pub hovered_arc: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_point: Option<(DocumentSketchId, SketchEntityId)>,
    pub context_overlap_available: bool,
    pub reposition_preview: bool,
    pub selected_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub pick_cue: Option<String>,
    pub candidates: Vec<GuiSpatialCandidate>,
    pub last_command_was_line: bool,
    pub last_command: GuiSpatialLastCommand,
    pub status_prompt: Option<String>,
    pub hud_pixel: [i32; 2],
    pub length_annotations: Vec<([i32; 2], String)>,
    pub bend_active: bool,
    pub bend_radius_text: String,
    pub bend_equal: bool,
    pub trim_active: bool,
    pub extend_active: bool,
    pub split_active: bool,
    pub mirror: GuiSpatialMirrorState,
    pub dimension: GuiSpatialDimensionState,
    pub coincident_active: bool,
    pub coincident_has_first: bool,
    pub colinear_active: bool,
    pub colinear_has_first: bool,
    pub equal_active: bool,
    pub equal_has_first: bool,
    pub fix_active: bool,
    pub parallel_active: bool,
    pub parallel_has_first: bool,
    pub perpendicular_active: bool,
    pub perpendicular_has_first: bool,
    pub tangent_active: bool,
    pub tangent_has_first: bool,
    pub show_constraints_pick: bool,
    pub selected_entity_fixed: bool,
    pub visible_fix_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_parallel_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_perpendicular_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_tangent_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub selected_bend_annotation: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_axis_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub bend_annotations: Vec<([i32; 2], String, bool)>,
}
