// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state types for interactive 3D Sketch Line authoring.
use super::types::GuiSpatialConstraintFilter;
use crate::GuiOriginPlaneKind;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId as SketchEntityId};

/// Enabled constraint-type filter checkboxes in the 3D Sketch Constraint Visibility dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiConstraintVisibilityFilters {
    pub perpendicular: bool,
    pub tangent: bool,
    pub coincident: bool,
    pub collinear: bool,
    pub parallel: bool,
    pub smooth_g2: bool,
    pub equal: bool,
    pub symmetric: bool,
    pub fix: bool,
    pub reference: bool,
}

impl Default for GuiConstraintVisibilityFilters {
    fn default() -> Self {
        Self::all_selected()
    }
}

impl GuiConstraintVisibilityFilters {
    pub const fn all_selected() -> Self {
        Self {
            perpendicular: true,
            tangent: true,
            coincident: true,
            collinear: true,
            parallel: true,
            smooth_g2: true,
            equal: true,
            symmetric: true,
            fix: true,
            reference: true,
        }
    }

    pub const fn all_cleared() -> Self {
        Self {
            perpendicular: false,
            tangent: false,
            coincident: false,
            collinear: false,
            parallel: false,
            smooth_g2: false,
            equal: false,
            symmetric: false,
            fix: false,
            reference: false,
        }
    }

    pub const fn is_checked(self, filter: GuiSpatialConstraintFilter) -> bool {
        match filter {
            GuiSpatialConstraintFilter::Perpendicular => self.perpendicular,
            GuiSpatialConstraintFilter::Tangent => self.tangent,
            GuiSpatialConstraintFilter::Coincident => self.coincident,
            GuiSpatialConstraintFilter::Collinear => self.collinear,
            GuiSpatialConstraintFilter::Parallel => self.parallel,
            GuiSpatialConstraintFilter::SmoothG2 => self.smooth_g2,
            GuiSpatialConstraintFilter::Equal => self.equal,
            GuiSpatialConstraintFilter::Symmetric => self.symmetric,
            GuiSpatialConstraintFilter::Fix => self.fix,
            GuiSpatialConstraintFilter::Reference => self.reference,
        }
    }

    pub fn toggle(&mut self, filter: GuiSpatialConstraintFilter) {
        let slot = match filter {
            GuiSpatialConstraintFilter::Perpendicular => &mut self.perpendicular,
            GuiSpatialConstraintFilter::Tangent => &mut self.tangent,
            GuiSpatialConstraintFilter::Coincident => &mut self.coincident,
            GuiSpatialConstraintFilter::Collinear => &mut self.collinear,
            GuiSpatialConstraintFilter::Parallel => &mut self.parallel,
            GuiSpatialConstraintFilter::SmoothG2 => &mut self.smooth_g2,
            GuiSpatialConstraintFilter::Equal => &mut self.equal,
            GuiSpatialConstraintFilter::Symmetric => &mut self.symmetric,
            GuiSpatialConstraintFilter::Fix => &mut self.fix,
            GuiSpatialConstraintFilter::Reference => &mut self.reference,
        };
        *slot = !*slot;
    }
}

/// Modal state for the 3D Sketch Constraint Visibility filter dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GuiConstraintVisibilityState {
    pub open: bool,
    pub draft: GuiConstraintVisibilityFilters,
    pub applied: GuiConstraintVisibilityFilters,
}

impl GuiConstraintVisibilityState {
    pub fn apply_enabled(self) -> bool {
        self.draft != self.applied
    }
}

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
    Transform,
    IncludeGeometry,
    ControlVertexSpline,
    InterpolationSpline,
}

/// Kind of visible planar 2D sketch entity selected while editing a 3D sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSpatialPlanarSelectionKind {
    Line,
    Point,
    Circle,
    CircleCenter,
    Ellipse,
    EllipseCenter,
    Dimension,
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

/// Live UI state for interactive 3D Sketch Curve On Face placement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialCurveOnFaceState {
    pub active: bool,
    pub face_highlighted: bool,
    pub point_count: usize,
    pub preview_active: bool,
    pub duplicate_error: bool,
    pub selected_curve: Option<(DocumentSketchId, SketchEntityId)>,
}

/// Live UI state for interactive 3D Sketch Include Geometry selection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialIncludeGeometryState {
    pub active: bool,
    pub plus_marker: bool,
    pub edge_highlighted: bool,
    pub selected_curve: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_curve_construction: bool,
    pub selected_curve_link_broken: bool,
}

/// Active geometry selector inside the 3D Intersection Curve dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialIntersectionSelector {
    #[default]
    First,
    Second,
}

/// Live UI state for the 3D Intersection Curve dialog and failure modal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialIntersectionState {
    pub active: bool,
    pub active_selector: GuiSpatialIntersectionSelector,
    pub first_selected: bool,
    pub second_plane: Option<GuiOriginPlaneKind>,
    pub can_ok: bool,
    pub error_open: bool,
}

/// Active selection target inside the `Project Curve to Surface` dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialProjectPickMode {
    #[default]
    Faces,
    Curves,
    Direction,
}

/// Output icon choice inside the `Project Curve to Surface` dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialProjectOutputMode {
    #[default]
    AlongVector,
    ClosestPoint,
    WrapToSurface,
}

/// Live UI state for the floating `Project Curve to Surface` dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialProjectToSurfaceState {
    pub active: bool,
    pub editing: Option<SketchEntityId>,
    pub pick_mode: GuiSpatialProjectPickMode,
    pub output_mode: GuiSpatialProjectOutputMode,
    pub face_selected: bool,
    pub curve_selected: bool,
    pub direction: Option<crate::declarative::view_models::GuiSpatialProjectDirection>,
    pub direction_enabled: bool,
    pub can_ok: bool,
    pub can_apply: bool,
}

/// Live UI state for interactive 3D Sketch Spline authoring and handle/polygon selection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialSplineState {
    pub active: bool,
    pub interpolation: bool,
    pub point_count: usize,
    pub can_complete: bool,
    pub dynamic_dimension_visible: bool,
    pub dynamic_dimension_text: String,
    pub selected_spline_is_interpolation: bool,
    pub selected_polygon_segment: Option<(DocumentSketchId, SketchEntityId, usize)>,
    pub selected_handle: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_handle_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_spline: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_axis_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_handle_constraint: Option<(DocumentSketchId, SketchEntityId)>,
}

/// Live UI state published by DesktopOwner for active 3D Sketch Line/Arc tools.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSpatialLineState {
    pub active: bool,
    pub point: GuiSpatialPointState,
    pub spline: GuiSpatialSplineState,
    pub curve_on_face: GuiSpatialCurveOnFaceState,
    pub include_geometry: GuiSpatialIncludeGeometryState,
    pub intersection_curve: GuiSpatialIntersectionState,
    pub project_to_surface: GuiSpatialProjectToSurfaceState,
    pub equation_curve: super::equation_curve_ui::GuiSpatialEquationCurveState,
    pub helix: super::helix_ui::GuiSpatialHelixState,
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
    pub hovered_line: Option<(DocumentSketchId, SketchEntityId)>,
    pub hovered_axis_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub planar_selection: Option<(DocumentSketchId, u64, GuiSpatialPlanarSelectionKind)>,
    pub hovered_planar: Option<(DocumentSketchId, u64, GuiSpatialPlanarSelectionKind)>,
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
    pub transform: super::transform_types::GuiSpatialTransformState,
    pub mirror: GuiSpatialMirrorState,
    pub silhouette: super::silhouette_types::GuiSpatialSilhouetteState,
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
    pub parallel_axis: Option<crate::declarative::view_models::GuiSpatialAxis>,
    pub parallel_highlighted_plane: Option<crate::GuiOriginPlaneKind>,
    pub perpendicular_active: bool,
    pub perpendicular_has_first: bool,
    pub tangent_active: bool,
    pub tangent_has_first: bool,
    pub smooth_active: bool,
    pub smooth_has_first: bool,
    pub on_face_active: bool,
    pub on_face_has_source: bool,
    pub show_constraints_pick: bool,
    pub selected_entity_fixed: bool,
    pub visible_fix_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_parallel_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_perpendicular_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_tangent_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_smooth_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_coincident_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_axis_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub visible_on_face_glyphs: Vec<(DocumentSketchId, SketchEntityId)>,
    pub constraint_visibility: GuiConstraintVisibilityState,
    pub selected_bend_annotation: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_axis_constraint: Option<(DocumentSketchId, SketchEntityId)>,
    pub bend_annotations: Vec<([i32; 2], String, bool)>,
}
