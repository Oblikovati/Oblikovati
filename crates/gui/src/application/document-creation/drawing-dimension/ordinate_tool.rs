// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Ordinate Dimension tool state machine and active/placed context menus.
use super::ordinate_geometry::{
    OrdinatePlacementState, build_additional_ordinate_dimension, compute_ordinate_dimensions,
};
use super::ordinate_set_ops::compute_ordinate_set_dimensions;
use super::pick::PickedDrawingEdge;
use super::style_editor::DimensionStyleEditorDialog;
use crate::declarative::view_models::drawing::{
    GuiDrawingDocument as DrawingDocument, GuiDrawingOrdinateDimension as DrawingOrdinateDimension,
    GuiDrawingOrdinateOrigin as DrawingOrdinateOrigin,
    GuiDrawingOrdinateSetOptions as DrawingOrdinateSetOptions,
};
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const ORDINATE_ACTIVE_MENU: &str = "##drawing-ordinate-dim-context-menu";
pub(crate) const ORDINATE_PLACED_MENU: &str = "##drawing-placed-ordinate-context-menu";

const PROMPT_SELECT_VIEW: &str = "Select a view";
const PROMPT_SELECT_ORIGIN: &str = "Select origin location";
const PROMPT_SELECT_ORIGIN_POINT: &str = "Select origin point";
const PROMPT_SELECT_GEOMETRY: &str = "Select model or sketch geometry";
const PROMPT_SELECT_LOCATION: &str = "Select a dimension location";
const PROMPT_ADDITIONAL_OR_OK: &str = "Select additional geometry or right-click and choose OK";
const PROMPT_ADDITIONAL_SET: &str = "Select additional model or sketch geometry";

pub(super) const PRECISION_MENU_LABELS: [&str; 9] = [
    "0",
    "0.1",
    "0.12",
    "0.123",
    "0.1234",
    "0.12345",
    "0.123456",
    "0.1234567",
    "0.12345678",
];

/// Interactive stage of the Annotate > Ordinate workflow.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum OrdinateDimensionStage {
    #[default]
    Idle,
    SelectView,
    SelectOrigin {
        view_name: String,
    },
    SelectGeometry {
        view_name: String,
        origin_mm: [f64; 2],
    },
    PickLocation {
        view_name: String,
        origin_mm: [f64; 2],
    },
    AddGeometry {
        placement: OrdinatePlacementState,
    },
}

/// Owns the interactive state for the drawing Ordinate Dimension / Ordinate Set commands and menus.
#[derive(Default)]
pub(crate) struct OrdinateDimensionTool {
    pub(crate) stage: OrdinateDimensionStage,
    pub(crate) document: Option<u64>,
    pub(crate) set_mode: bool,
    pub(crate) active_origin_name: Option<String>,
    pub(crate) creation_options: DrawingOrdinateSetOptions,
    pub(crate) selected_edges: Vec<PickedDrawingEdge>,
    pub(crate) selected_ordinate: Option<String>,
    pub(crate) hovered_ordinate: Option<String>,
    pub(crate) hover_sheet_mm: Option<[f64; 2]>,
    pending_active_menu: bool,
    pending_placed_menu: Option<String>,
    redraw_frames: u8,
}

impl OrdinateDimensionTool {
    pub(crate) fn is_active(&self) -> bool {
        !matches!(self.stage, OrdinateDimensionStage::Idle)
    }

    pub(crate) fn is_individual_active(&self) -> bool {
        self.is_active() && !self.set_mode
    }

    pub(crate) fn is_set_active(&self) -> bool {
        self.is_active() && self.set_mode
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.is_active() || self.redraw_frames > 0
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            OrdinateDimensionStage::Idle => None,
            OrdinateDimensionStage::SelectView => Some(PROMPT_SELECT_VIEW),
            OrdinateDimensionStage::SelectOrigin { .. } => Some(if self.set_mode {
                PROMPT_SELECT_ORIGIN_POINT
            } else {
                PROMPT_SELECT_ORIGIN
            }),
            OrdinateDimensionStage::SelectGeometry { .. } => Some(PROMPT_SELECT_GEOMETRY),
            OrdinateDimensionStage::PickLocation { .. } => Some(PROMPT_SELECT_LOCATION),
            OrdinateDimensionStage::AddGeometry { .. } => Some(if self.set_mode {
                PROMPT_ADDITIONAL_SET
            } else {
                PROMPT_ADDITIONAL_OR_OK
            }),
        }
    }

    pub(crate) fn start(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.document = Some(doc_id);
        self.set_mode = false;
        self.active_origin_name = None;
        self.stage = OrdinateDimensionStage::SelectView;
        self.selected_edges.clear();
        self.selected_ordinate = None;
        self.hover_sheet_mm = None;
        self.pending_active_menu = false;
        self.pending_placed_menu = None;
        self.redraw_frames = 3;
    }

    pub(crate) fn start_set(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.document = Some(doc_id);
        self.set_mode = true;
        self.active_origin_name = None;
        self.creation_options = DrawingOrdinateSetOptions::default();
        self.stage = OrdinateDimensionStage::SelectOrigin {
            view_name: String::new(),
        };
        self.selected_edges.clear();
        self.selected_ordinate = None;
        self.hover_sheet_mm = None;
        self.pending_active_menu = false;
        self.pending_placed_menu = None;
        self.redraw_frames = 3;
    }

    pub(crate) fn enter_add_member_stage(
        &mut self,
        doc_id: u64,
        placement: OrdinatePlacementState,
    ) {
        self.document = Some(doc_id);
        self.set_mode = placement.ordinate_set_id.is_some();
        self.active_origin_name = Some(placement.origin_name.clone());
        self.stage = OrdinateDimensionStage::AddGeometry { placement };
        self.selected_edges.clear();
        self.redraw_frames = 3;
    }

    pub(crate) fn mark_redraw(&mut self) {
        self.redraw_frames = 3;
    }

    pub(crate) fn cancel(&mut self) {
        if self.is_active() {
            self.redraw_frames = 2;
        }
        self.stage = OrdinateDimensionStage::Idle;
        self.set_mode = false;
        self.active_origin_name = None;
        self.selected_edges.clear();
        self.hover_sheet_mm = None;
        self.pending_active_menu = false;
        self.pending_placed_menu = None;
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        self.redraw_frames = self.redraw_frames.saturating_sub(1);
        if self.document.is_some() && self.document != state.document {
            self.cancel();
            self.selected_ordinate = None;
        }
    }

    pub(crate) fn request_active_menu(&mut self) {
        self.pending_active_menu = true;
        self.redraw_frames = 2;
    }

    pub(crate) fn request_placed_menu(&mut self, ordinate_name: String) {
        self.selected_ordinate = Some(ordinate_name.clone());
        self.pending_placed_menu = Some(ordinate_name);
        self.redraw_frames = 2;
    }

    pub(crate) fn handle_view_pick(&mut self, view_name: String) {
        if matches!(self.stage, OrdinateDimensionStage::SelectView) {
            self.stage = OrdinateDimensionStage::SelectOrigin { view_name };
            self.redraw_frames = 3;
        }
    }

    pub(crate) fn handle_origin_pick(&mut self, origin_mm: [f64; 2]) {
        if let OrdinateDimensionStage::SelectOrigin { view_name } = self.stage.clone() {
            self.stage = OrdinateDimensionStage::SelectGeometry {
                view_name,
                origin_mm,
            };
            self.selected_edges.clear();
            self.redraw_frames = 3;
        }
    }

    pub(crate) fn handle_existing_origin_pick(&mut self, origin: &DrawingOrdinateOrigin) {
        if matches!(self.stage, OrdinateDimensionStage::SelectOrigin { .. }) {
            self.active_origin_name = Some(origin.name.clone());
            self.stage = OrdinateDimensionStage::SelectGeometry {
                view_name: origin.view_name.clone(),
                origin_mm: origin.origin_mm,
            };
            self.selected_edges.clear();
            self.redraw_frames = 3;
        }
    }

    pub(crate) fn handle_edge_pick(
        &mut self,
        state: &GuiCommandState,
        edge: PickedDrawingEdge,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.stage.clone() {
            OrdinateDimensionStage::SelectGeometry { view_name, .. } => {
                if edge.view_name != view_name {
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
            OrdinateDimensionStage::AddGeometry { mut placement } => {
                let Some(doc_id) = state.document else {
                    return;
                };
                let Some(drawing) = state.drawing_documents.get(&doc_id) else {
                    return;
                };
                if edge.view_name != placement.view_name {
                    return;
                }
                let active = drawing.active_sheet();
                let scale = view_scale(drawing, &placement.view_name);
                let name = drawing.next_ordinate_dimension_name(active);
                if let Some(dim) =
                    build_additional_ordinate_dimension(&placement, &edge, name, scale)
                {
                    let coord = match placement.axis {
                        crate::declarative::view_models::drawing::GuiDrawingOrdinateAxis::Vertical => {
                            dim.target_mm[1]
                        }
                        crate::declarative::view_models::drawing::GuiDrawingOrdinateAxis::Horizontal => {
                            dim.target_mm[0]
                        }
                    };
                    placement.placed_coords.push(coord);
                    self.stage = OrdinateDimensionStage::AddGeometry { placement };
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::CreateOrdinate {
                            drawing: doc_id,
                            dimension: Box::new(dim),
                        },
                    ));
                    self.redraw_frames = 3;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn continue_to_location(&mut self) {
        if let OrdinateDimensionStage::SelectGeometry {
            view_name,
            origin_mm,
        } = self.stage.clone()
            && !self.selected_edges.is_empty()
        {
            self.stage = OrdinateDimensionStage::PickLocation {
                view_name,
                origin_mm,
            };
            self.redraw_frames = 3;
        }
    }

    pub(crate) fn place_initial_at(
        &mut self,
        state: &GuiCommandState,
        click_mm: [f64; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let OrdinateDimensionStage::PickLocation {
            view_name,
            origin_mm,
        } = self.stage.clone()
        else {
            return;
        };
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&doc_id) else {
            return;
        };
        let active = drawing.active_sheet();
        let scale = view_scale(drawing, &view_name);
        if self.set_mode {
            let existing_origin = self.active_origin_name.clone();
            let origin_name = existing_origin
                .clone()
                .unwrap_or_else(|| drawing.next_ordinate_origin_name(active));
            let set_id = drawing.next_ordinate_set_id(active);
            let Some((placement, dims)) = compute_ordinate_set_dimensions(
                &view_name,
                &origin_name,
                &set_id,
                origin_mm,
                &self.selected_edges,
                click_mm,
                scale,
                self.creation_options,
            ) else {
                return;
            };
            let new_origin = if existing_origin.is_some() {
                None
            } else {
                Some(Box::new(DrawingOrdinateOrigin::new(
                    origin_name,
                    view_name,
                    origin_mm,
                )))
            };
            self.stage = OrdinateDimensionStage::AddGeometry { placement };
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::CreateOrdinateSet {
                    drawing: doc_id,
                    origin: new_origin,
                    dimensions: dims,
                },
            ));
            self.redraw_frames = 3;
            return;
        }
        let origin_name = drawing.next_ordinate_origin_name(active);
        let Some((placement, dims)) = compute_ordinate_dimensions(
            &view_name,
            &origin_name,
            origin_mm,
            &self.selected_edges,
            click_mm,
            scale,
        ) else {
            return;
        };
        let origin = DrawingOrdinateOrigin::new(origin_name, view_name, origin_mm);
        self.stage = OrdinateDimensionStage::AddGeometry { placement };
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::CreateOrdinateBatch {
                drawing: doc_id,
                origin: Box::new(origin),
                dimensions: dims,
            },
        ));
        self.redraw_frames = 3;
    }

    pub(crate) fn preview_dimensions(
        &self,
        drawing: &DrawingDocument,
    ) -> Vec<DrawingOrdinateDimension> {
        let OrdinateDimensionStage::PickLocation {
            ref view_name,
            origin_mm,
        } = self.stage
        else {
            return Vec::new();
        };
        let hover = self
            .hover_sheet_mm
            .unwrap_or_else(|| default_preview_point(origin_mm, &self.selected_edges));
        let scale = view_scale(drawing, view_name);
        if self.set_mode {
            return compute_ordinate_set_dimensions(
                view_name,
                "OrdOriginPreview",
                "OrdSetPreview",
                origin_mm,
                &self.selected_edges,
                hover,
                scale,
                self.creation_options,
            )
            .map_or_else(Vec::new, |(_, dims)| dims);
        }
        compute_ordinate_dimensions(
            view_name,
            "OrdOriginPreview",
            origin_mm,
            &self.selected_edges,
            hover,
            scale,
        )
        .map_or_else(Vec::new, |(_, dims)| dims)
    }

    pub(crate) fn draw_context_menus(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        style_editor: &mut DimensionStyleEditorDialog,
        actions: &mut Vec<GuiShellAction>,
    ) {
        super::ordinate_menus::draw_context_menus(self, ui, state, style_editor, actions);
    }

    pub(super) fn take_pending_active_menu(&mut self) -> bool {
        std::mem::take(&mut self.pending_active_menu)
    }

    pub(super) fn take_pending_placed_menu(&mut self) -> Option<String> {
        self.pending_placed_menu.take()
    }
}

fn view_scale(drawing: &DrawingDocument, view_name: &str) -> f64 {
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .find(|v| v.name == view_name)
        .map_or(1.0, |v| v.scale)
}

fn default_preview_point(origin_mm: [f64; 2], edges: &[PickedDrawingEdge]) -> [f64; 2] {
    let mut max_x = origin_mm[0];
    let mut sum_y = origin_mm[1];
    let mut count = 1usize;
    for edge in edges {
        for &[x, y] in &edge.points_mm {
            max_x = max_x.max(x);
            sum_y += y;
            count += 1;
        }
    }
    [max_x + 22.0, sum_y / count as f64]
}
