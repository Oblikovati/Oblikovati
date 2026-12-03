// SPDX-License-Identifier: GPL-2.0-only
//! Transient sketch command memory and constraint mark payloads.
use super::SketchContextTarget;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchConstraintId, SketchEntityId, SketchPlane},
};

/// What the running sketch commands remember between events.
pub(in crate::owner) struct SketchCommandMemory {
    /// New points are center points, unless a person turned that off.
    pub center_point: bool,
    pub repeat_command: Option<oblikovati_gui::GuiSketchRepeat>,
    pub move_optimize_single: bool,
    pub move_copy: bool,
    pub move_dim_policy: oblikovati_gui::GuiSketchMoveDimPolicy,
    pub move_geom_policy: oblikovati_gui::GuiSketchMoveGeomPolicy,
    pub copy_optimize_single: bool,
    pub rotate_optimize_single: bool,
    pub rotate_copy: bool,
    pub rotate_dim_policy: oblikovati_gui::GuiSketchRotateDimPolicy,
    pub rotate_geom_policy: oblikovati_gui::GuiSketchRotateGeomPolicy,
    pub rotate_recent_angles: Vec<String>,
    pub scale_optimize_single: bool,
    pub scale_dim_policy: oblikovati_gui::GuiSketchScaleDimPolicy,
    pub scale_geom_policy: oblikovati_gui::GuiSketchScaleGeomPolicy,
    pub scale_recent_factors: Vec<String>,
    pub scale_dim_prompt_mode: oblikovati_gui::GuiPromptMode,
    pub scale_dim_prompt_response: Option<bool>,
    pub scale_geom_prompt_mode: oblikovati_gui::GuiPromptMode,
    pub scale_geom_prompt_response: Option<bool>,
    pub stretch_optimize_single: bool,
    pub stretch_dim_policy: oblikovati_gui::GuiSketchStretchDimPolicy,
    pub stretch_geom_policy: oblikovati_gui::GuiSketchStretchGeomPolicy,
    pub stretch_dim_prompt_mode: oblikovati_gui::GuiPromptMode,
    pub stretch_dim_prompt_response: Option<bool>,
    pub stretch_geom_prompt_mode: oblikovati_gui::GuiPromptMode,
    pub stretch_geom_prompt_response: Option<bool>,
    pub offset_loop_select: bool,
    pub offset_constrain_offset: bool,
    pub clipboard: Option<crate::owner::sketch_interaction::sketch_copy::SketchClipboardPayload>,
    pub last_pointer: Option<[f64; 2]>,
    pub window_select:
        Option<crate::owner::sketch_interaction::sketch_window_select::SketchWindowSelectState>,
    pub point_drag: Option<crate::owner::sketch_interaction::sketch_drag::SketchPointDragState>,
    /// Where relative values are measured from; none means the sketch origin.
    pub triad: Option<[f64; 2]>,
    pub triad_pick: Option<TriadPick>,
    pub context: Option<SketchContextTarget>,
    pub context_serial: u64,
    pub curvature: crate::owner::sketch_curvature::CurvaturePresentation,
    pub spline_tension: Option<crate::owner::sketch_tools_gui::sketch_spline::SplineTensionDraft>,
    pub hidden_spline_polygons: Vec<(DocumentSketchId, SketchEntityId)>,
    pub close_loop_dialog: Option<(
        crate::HeadSketchEdit,
        SketchEntityId,
        oblikovati_gui::GuiCloseLoopMessagePref,
    )>,
    pub close_loop_pref: oblikovati_gui::GuiCloseLoopMessagePref,
    pub spline_autoproject: bool,
    pub spline_properties_open: bool,
    pub recent_constraints: Vec<(DocumentSketchId, SketchConstraintId)>,
    pub constraint_dialog: Option<oblikovati_gui::GuiConstraintDialogState>,
    pub driven_style_error: Option<String>,
    pub selection_priority: oblikovati_gui::GuiSketchSelectionPriority,
    pub selection_priority_menu: u64,
    pub chamfer: crate::owner::sketch_fillet::sketch_chamfer::SketchChamferSession,
    pub fillet: crate::owner::sketch_fillet::SketchFilletSession,
    pub polygon: crate::owner::sketch_tools_gui::sketch_polygon::SketchPolygonSession,
    pub projection_flyout_open: bool,
    pub cut_edges_diagnostic: Option<oblikovati_gui::GuiCutEdgesDiagnostic>,
    pub equation: crate::owner::sketch_tools_gui::equation_curve::SketchEquationCurveSession,
    pub block_autoproject: bool,
    pub block_definition_edit: Option<crate::owner::block_placement::BlockDefinitionEdit>,
    pub image: crate::owner::sketch_tools_gui::sketch_image::SketchImageSession,
}

impl Default for SketchCommandMemory {
    fn default() -> Self {
        Self {
            center_point: true,
            repeat_command: None,
            move_optimize_single: true,
            move_copy: false,
            move_dim_policy: Default::default(),
            move_geom_policy: Default::default(),
            copy_optimize_single: false,
            rotate_optimize_single: false,
            rotate_copy: false,
            rotate_dim_policy: Default::default(),
            rotate_geom_policy: Default::default(),
            rotate_recent_angles: Vec::new(),
            scale_optimize_single: false,
            scale_dim_policy: Default::default(),
            scale_geom_policy: Default::default(),
            scale_recent_factors: Vec::new(),
            scale_dim_prompt_mode: Default::default(),
            scale_dim_prompt_response: None,
            scale_geom_prompt_mode: Default::default(),
            scale_geom_prompt_response: None,
            stretch_optimize_single: false,
            stretch_dim_policy: Default::default(),
            stretch_geom_policy: Default::default(),
            stretch_dim_prompt_mode: Default::default(),
            stretch_dim_prompt_response: None,
            stretch_geom_prompt_mode: Default::default(),
            stretch_geom_prompt_response: None,
            offset_loop_select: true,
            offset_constrain_offset: true,
            clipboard: None,
            last_pointer: None,
            window_select: None,
            point_drag: None,
            triad: None,
            triad_pick: None,
            context: None,
            context_serial: 0,
            curvature: Default::default(),
            spline_tension: None,
            hidden_spline_polygons: Vec::new(),
            close_loop_dialog: None,
            close_loop_pref: oblikovati_gui::GuiCloseLoopMessagePref::AlwaysShow,
            spline_autoproject: true,
            spline_properties_open: false,
            recent_constraints: Vec::new(),
            constraint_dialog: None,
            driven_style_error: None,
            selection_priority: oblikovati_gui::GuiSketchSelectionPriority::Sketch,
            selection_priority_menu: 0,
            chamfer: Default::default(),
            fillet: Default::default(),
            polygon: Default::default(),
            projection_flyout_open: false,
            cut_edges_diagnostic: None,
            equation: Default::default(),
            block_autoproject: true,
            block_definition_edit: None,
            image: Default::default(),
        }
    }
}

/// The two picks that move the triad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::owner) enum TriadPick {
    Source,
    Target,
}

/// One relation's mark as a sketch point on its plane, ready for a window to project.
#[derive(Clone, Debug, PartialEq)]
pub struct HeadConstraintMark {
    pub sketch: DocumentSketchId,
    pub constraint: SketchConstraintId,
    pub plane: SketchPlane,
    pub at: [f64; 2],
    pub text: String,
    pub related: Vec<SketchEntityId>,
    pub selected: bool,
}

pub(in crate::owner) fn selected_constraint_ids(
    picks: &[oblikovati_session::selection::SketchPick],
) -> std::collections::BTreeSet<SketchConstraintId> {
    picks
        .iter()
        .filter_map(|pick| match pick.target() {
            oblikovati_session::selection::SketchPickTarget::GeometricConstraint(id) => Some(id),
            _ => None,
        })
        .collect()
}

pub(in crate::owner) fn build_constraint_marks(
    edit: crate::HeadSketchEdit,
    sketch: &oblikovati_model::document_sketch::PlacedSketch,
    picks: &[oblikovati_session::selection::SketchPick],
    show_for_selected: bool,
    recent: &[(DocumentSketchId, SketchConstraintId)],
    suppressed: &[SketchConstraintId],
) -> Vec<HeadConstraintMark> {
    let selected = selected_constraint_entities(picks, show_for_selected);
    let selected_constraints = selected_constraint_ids(picks);
    let show_all = sketch.constraints_shown();
    let mut marks: Vec<_> = super::relation_marks(sketch.geometry())
        .into_iter()
        .filter(|m| {
            !sketch.hidden_constraint_glyphs().contains(&m.id)
                && !suppressed.contains(&m.id)
                && (show_all
                    || recent.contains(&(edit.sketch, m.id))
                    || m.related.iter().any(|id| selected.contains(id))
                    || super::relation_marks::is_fix_constraint(sketch.geometry(), m.id))
        })
        .collect();
    if show_all {
        marks.extend(super::relation_marks::origin_projection_marks(sketch));
    }
    marks
        .into_iter()
        .map(|m| HeadConstraintMark {
            sketch: edit.sketch,
            constraint: m.id,
            plane: edit.plane,
            at: m.at,
            text: m.text,
            related: m.related,
            selected: selected_constraints.contains(&m.id),
        })
        .collect()
}

/// Entity IDs whose constraints should show when "Show constraints for selected objects" is active.
pub(in crate::owner) fn selected_constraint_entities(
    picks: &[oblikovati_session::selection::SketchPick],
    enabled: bool,
) -> Vec<SketchEntityId> {
    if !enabled {
        return Vec::new();
    }
    picks
        .iter()
        .filter_map(|pick| match pick.target() {
            oblikovati_session::selection::SketchPickTarget::Entity(id) => Some(id),
            _ => None,
        })
        .collect()
}
