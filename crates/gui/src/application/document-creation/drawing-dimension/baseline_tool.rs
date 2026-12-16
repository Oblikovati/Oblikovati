// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Baseline Dimension tool state machine and contextual marking/popup menu.
use super::baseline_geometry::{
    BASELINE_STEP_MM, BaselinePlacementState, build_additional_baseline_dimension,
    compute_baseline_dimensions,
};
use super::baseline_set_ops::build_member_for_placed_set;
use super::pick::PickedDrawingEdge;
use crate::declarative::view_models::drawing::{
    GuiDrawingDimensionDefinition as DrawingDimensionDefinition,
    GuiDrawingDocument as DrawingDocument,
};
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const BASELINE_CONTEXT_MENU: &str = "##drawing-baseline-dim-context-menu";

const PROMPT_SELECT_GEOMETRY: &str = "Select model or sketch geometry";
const PROMPT_SELECT_LOCATION: &str = "Select a dimension location";
const PROMPT_ADDITIONAL_GEOMETRY: &str = "Select additional model or sketch geometry";
const PROMPT_CLICK_LOCATION: &str = "Click on a location";

/// Whether Baseline creates independent dimensions or a grouped Baseline Dimension Set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum BaselineMode {
    #[default]
    Individual,
    Set,
}

/// Interactive stage of the Annotate > Baseline / Baseline Set workflow.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum BaselineDimensionStage {
    #[default]
    Idle,
    SelectGeometry,
    PickLocation,
    AddGeometry,
    AddMemberToSet {
        set_id: String,
        view_name: String,
    },
}

/// Owns the interactive state for the drawing Baseline and Baseline Set commands.
#[derive(Default)]
pub(crate) struct BaselineDimensionTool {
    pub(crate) mode: BaselineMode,
    pub(crate) stage: BaselineDimensionStage,
    pub(crate) document: Option<u64>,
    pub(crate) selected_edges: Vec<PickedDrawingEdge>,
    pub(crate) hover_sheet_mm: Option<[f64; 2]>,
    pub(crate) placement: Option<BaselinePlacementState>,
    pending_menu: bool,
    redraw_frames: u8,
}

impl BaselineDimensionTool {
    pub(crate) fn is_active(&self) -> bool {
        !matches!(self.stage, BaselineDimensionStage::Idle)
    }

    pub(crate) fn is_individual_active(&self) -> bool {
        self.is_active()
            && self.mode == BaselineMode::Individual
            && !matches!(self.stage, BaselineDimensionStage::AddMemberToSet { .. })
    }

    pub(crate) fn is_set_active(&self) -> bool {
        self.is_active()
            && (self.mode == BaselineMode::Set
                || matches!(self.stage, BaselineDimensionStage::AddMemberToSet { .. }))
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.is_active() || self.redraw_frames > 0
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            BaselineDimensionStage::Idle => None,
            BaselineDimensionStage::SelectGeometry => Some(PROMPT_SELECT_GEOMETRY),
            BaselineDimensionStage::PickLocation => Some(PROMPT_SELECT_LOCATION),
            BaselineDimensionStage::AddGeometry => Some(PROMPT_ADDITIONAL_GEOMETRY),
            BaselineDimensionStage::AddMemberToSet { .. } => Some(PROMPT_CLICK_LOCATION),
        }
    }

    pub(crate) fn start(&mut self, state: &GuiCommandState) {
        self.start_with_mode(state, BaselineMode::Individual);
    }

    pub(crate) fn start_set(&mut self, state: &GuiCommandState) {
        self.start_with_mode(state, BaselineMode::Set);
    }

    fn start_with_mode(&mut self, state: &GuiCommandState, mode: BaselineMode) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.mode = mode;
        self.document = Some(doc_id);
        self.stage = BaselineDimensionStage::SelectGeometry;
        self.selected_edges.clear();
        self.hover_sheet_mm = None;
        self.placement = None;
        self.pending_menu = false;
        self.redraw_frames = 3;
    }

    pub(crate) fn start_add_member(
        &mut self,
        state: &GuiCommandState,
        set_id: String,
        view_name: String,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.mode = BaselineMode::Set;
        self.document = Some(doc_id);
        self.stage = BaselineDimensionStage::AddMemberToSet { set_id, view_name };
        self.selected_edges.clear();
        self.hover_sheet_mm = None;
        self.placement = None;
        self.pending_menu = false;
        self.redraw_frames = 3;
    }

    pub(crate) fn cancel(&mut self) {
        if self.is_active() {
            self.redraw_frames = 2;
        }
        self.stage = BaselineDimensionStage::Idle;
        self.selected_edges.clear();
        self.hover_sheet_mm = None;
        self.placement = None;
        self.pending_menu = false;
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        self.redraw_frames = self.redraw_frames.saturating_sub(1);
        if self.document.is_some() && self.document != state.document {
            self.cancel();
        }
    }

    pub(crate) fn request_context_menu(&mut self) {
        self.pending_menu = true;
        self.redraw_frames = 2;
    }

    pub(crate) fn continue_to_location(&mut self) {
        if matches!(self.stage, BaselineDimensionStage::SelectGeometry)
            && self.selected_edges.len() >= 2
        {
            self.stage = BaselineDimensionStage::PickLocation;
            self.redraw_frames = 3;
        }
    }

    pub(crate) fn handle_edge_pick(
        &mut self,
        state: &GuiCommandState,
        edge: PickedDrawingEdge,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.stage {
            BaselineDimensionStage::SelectGeometry => {
                if let Some(first) = self.selected_edges.first()
                    && first.view_name != edge.view_name
                {
                    return;
                }
                if !self
                    .selected_edges
                    .iter()
                    .any(|e| e.line_index == edge.line_index)
                {
                    self.selected_edges.push(edge);
                    self.redraw_frames = 2;
                }
            }
            BaselineDimensionStage::AddGeometry => {
                let Some(doc_id) = state.document else {
                    return;
                };
                let Some(drawing) = state.drawing_documents.get(&doc_id) else {
                    return;
                };
                let Some(placement) = self.placement.as_mut() else {
                    return;
                };
                if edge.view_name != placement.view_name
                    || self
                        .selected_edges
                        .iter()
                        .any(|e| e.line_index == edge.line_index)
                {
                    return;
                }
                let name = drawing.next_dimension_name(drawing.active_sheet());
                if let Some(dim) = build_additional_baseline_dimension(placement, &edge, name) {
                    placement.placed_count += 1;
                    self.selected_edges.push(edge);
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::Create {
                            drawing: doc_id,
                            dimension: Box::new(dim),
                        },
                    ));
                    self.redraw_frames = 3;
                }
            }
            BaselineDimensionStage::Idle
            | BaselineDimensionStage::PickLocation
            | BaselineDimensionStage::AddMemberToSet { .. } => {}
        }
    }

    pub(crate) fn handle_add_member_pick(
        &mut self,
        state: &GuiCommandState,
        edge: Option<&PickedDrawingEdge>,
        click_mm: [f64; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let BaselineDimensionStage::AddMemberToSet { set_id, view_name } = &self.stage else {
            return;
        };
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&doc_id) else {
            return;
        };
        let active = drawing.active_sheet();
        let members: Vec<DrawingDimensionDefinition> = drawing
            .dimensions_on_sheet(active)
            .into_iter()
            .filter(|d| d.baseline_set_id.as_deref() == Some(set_id.as_str()))
            .cloned()
            .collect();
        let scale = view_scale(drawing, view_name);
        let name = drawing.next_dimension_name(active);
        if let Some(dim) = build_member_for_placed_set(&members, edge, click_mm, scale, name) {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::Create {
                    drawing: doc_id,
                    dimension: Box::new(dim),
                },
            ));
            self.redraw_frames = 3;
        }
    }

    pub(crate) fn place_initial_at(
        &mut self,
        state: &GuiCommandState,
        click_mm: [f64; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !matches!(self.stage, BaselineDimensionStage::PickLocation) {
            return;
        }
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&doc_id) else {
            return;
        };
        let Some(first) = self.selected_edges.first() else {
            return;
        };
        let scale = view_scale(drawing, &first.view_name);
        let Some((mut placement, mut dims)) =
            compute_baseline_dimensions(&self.selected_edges, click_mm, scale, BASELINE_STEP_MM)
        else {
            return;
        };
        if self.mode == BaselineMode::Set {
            let set_id = drawing.next_baseline_set_id(drawing.active_sheet());
            for dim in &mut dims {
                dim.baseline_set_id = Some(set_id.clone());
            }
            placement.baseline_set_id = Some(set_id);
        }
        self.placement = Some(placement);
        self.stage = BaselineDimensionStage::AddGeometry;
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::CreateBatch {
                drawing: doc_id,
                dimensions: dims,
            },
        ));
        self.redraw_frames = 3;
    }

    pub(crate) fn preview_dimensions(
        &self,
        drawing: &DrawingDocument,
    ) -> Vec<DrawingDimensionDefinition> {
        if !matches!(self.stage, BaselineDimensionStage::PickLocation) {
            return Vec::new();
        }
        let Some(first) = self.selected_edges.first() else {
            return Vec::new();
        };
        let anchor_x = self
            .hover_sheet_mm
            .unwrap_or_else(|| default_preview_point(&self.selected_edges));
        let scale = view_scale(drawing, &first.view_name);
        compute_baseline_dimensions(&self.selected_edges, anchor_x, scale, BASELINE_STEP_MM)
            .map_or_else(Vec::new, |(_, dims)| dims)
    }

    pub(crate) fn draw_context_menu(&mut self, ui: &Ui) {
        if self.is_active()
            && !ui.io().want_capture_keyboard
            && ui.is_key_pressed(imgui::Key::Escape)
        {
            self.cancel();
            return;
        }
        if std::mem::take(&mut self.pending_menu) {
            ui.open_popup(BASELINE_CONTEXT_MENU);
        }
        let Some(_popup) = ui.begin_popup(BASELINE_CONTEXT_MENU) else {
            return;
        };
        match self.stage {
            BaselineDimensionStage::SelectGeometry => {
                let can_continue = self.selected_edges.len() >= 2;
                if crate::accessibility::menu_item_enabled(ui, "Continue", can_continue) {
                    self.continue_to_location();
                }
                if crate::accessibility::menu_item(ui, "Cancel") {
                    self.cancel();
                }
            }
            BaselineDimensionStage::PickLocation => {
                if crate::accessibility::menu_item(ui, "Cancel") {
                    self.cancel();
                }
            }
            BaselineDimensionStage::AddGeometry | BaselineDimensionStage::AddMemberToSet { .. } => {
                let done = crate::accessibility::menu_item(ui, "Done");
                let cancel = crate::accessibility::menu_item(ui, "Cancel");
                if done || cancel {
                    self.cancel();
                }
            }
            BaselineDimensionStage::Idle => {}
        }
        ui.separator();
        for item in ["Zoom", "Pan", "Previous View", "How To"] {
            let _ = crate::accessibility::menu_item(ui, item);
        }
    }
}

fn view_scale(drawing: &DrawingDocument, view_name: &str) -> f64 {
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .find(|v| v.name == view_name)
        .map_or(1.0, |v| v.scale)
}

fn default_preview_point(edges: &[PickedDrawingEdge]) -> [f64; 2] {
    let mut max_x = f64::NEG_INFINITY;
    let mut sum_y = 0.0;
    let mut count = 0usize;
    for edge in edges {
        for &[x, y] in &edge.points_mm {
            max_x = max_x.max(x);
            sum_y += y;
            count += 1;
        }
    }
    if count == 0 {
        return [160.0, 120.0];
    }
    [max_x + 20.0, sum_y / count as f64]
}
