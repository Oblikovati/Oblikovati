// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Ordinate Dimension tool state machine and active/placed context menus.
use super::ordinate_geometry::{
    OrdinatePlacementState, arrange_ordinate_dimensions, build_additional_ordinate_dimension,
    compute_ordinate_dimensions,
};
use super::pick::PickedDrawingEdge;
use super::style_editor::{DimensionStyleEditorDialog, StyleEditorTab};
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;
use oblikovati_model::drawing::{DrawingDocument, DrawingOrdinateDimension, DrawingOrdinateOrigin};

pub(crate) const ORDINATE_ACTIVE_MENU: &str = "##drawing-ordinate-dim-context-menu";
pub(crate) const ORDINATE_PLACED_MENU: &str = "##drawing-placed-ordinate-context-menu";

const PROMPT_SELECT_VIEW: &str = "Select a view";
const PROMPT_SELECT_ORIGIN: &str = "Select origin location";
const PROMPT_SELECT_GEOMETRY: &str = "Select model or sketch geometry";
const PROMPT_SELECT_LOCATION: &str = "Select a dimension location";
const PROMPT_ADDITIONAL_OR_OK: &str = "Select additional geometry or right-click and choose OK";

const PRECISION_MENU_LABELS: [&str; 9] = [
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

/// Owns the interactive state for the drawing Ordinate Dimension command and placed-ordinate menu.
#[derive(Default)]
pub(crate) struct OrdinateDimensionTool {
    pub(crate) stage: OrdinateDimensionStage,
    pub(crate) document: Option<u64>,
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

    pub(crate) fn needs_frame(&self) -> bool {
        self.is_active() || self.redraw_frames > 0
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            OrdinateDimensionStage::Idle => None,
            OrdinateDimensionStage::SelectView => Some(PROMPT_SELECT_VIEW),
            OrdinateDimensionStage::SelectOrigin { .. } => Some(PROMPT_SELECT_ORIGIN),
            OrdinateDimensionStage::SelectGeometry { .. } => Some(PROMPT_SELECT_GEOMETRY),
            OrdinateDimensionStage::PickLocation { .. } => Some(PROMPT_SELECT_LOCATION),
            OrdinateDimensionStage::AddGeometry { .. } => Some(PROMPT_ADDITIONAL_OR_OK),
        }
    }

    pub(crate) fn start(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.document = Some(doc_id);
        self.stage = OrdinateDimensionStage::SelectView;
        self.selected_edges.clear();
        self.selected_ordinate = None;
        self.hover_sheet_mm = None;
        self.pending_active_menu = false;
        self.pending_placed_menu = None;
        self.redraw_frames = 3;
    }

    pub(crate) fn cancel(&mut self) {
        if self.is_active() {
            self.redraw_frames = 2;
        }
        self.stage = OrdinateDimensionStage::Idle;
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
                        oblikovati_model::drawing::DrawingOrdinateAxis::Vertical => {
                            dim.target_mm[1]
                        }
                        oblikovati_model::drawing::DrawingOrdinateAxis::Horizontal => {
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
        let origin_name = drawing.next_ordinate_origin_name(active);
        let scale = view_scale(drawing, &view_name);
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
        if self.is_active()
            && !ui.io().want_capture_keyboard
            && ui.is_key_pressed(imgui::Key::Escape)
        {
            self.cancel();
            return;
        }
        self.draw_active_menu(ui);
        self.draw_placed_menu(ui, state, style_editor, actions);
    }

    fn draw_active_menu(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.pending_active_menu) {
            ui.open_popup(ORDINATE_ACTIVE_MENU);
        }
        let Some(_popup) = ui.begin_popup(ORDINATE_ACTIVE_MENU) else {
            return;
        };
        match self.stage {
            OrdinateDimensionStage::SelectGeometry { .. } => {
                if ui
                    .menu_item_config("Continue")
                    .enabled(!self.selected_edges.is_empty())
                    .build()
                {
                    self.continue_to_location();
                }
                if ui.menu_item("Cancel") {
                    self.cancel();
                }
            }
            OrdinateDimensionStage::AddGeometry { .. } => {
                if ui.menu_item("OK") || ui.menu_item("Cancel") {
                    self.cancel();
                }
            }
            OrdinateDimensionStage::SelectView
            | OrdinateDimensionStage::SelectOrigin { .. }
            | OrdinateDimensionStage::PickLocation { .. } => {
                if ui.menu_item("Cancel") {
                    self.cancel();
                }
            }
            OrdinateDimensionStage::Idle => {}
        }
        ui.separator();
        for item in ["Zoom", "Pan", "Previous View", "How To"] {
            let _ = ui.menu_item(item);
        }
    }

    fn draw_placed_menu(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        style_editor: &mut DimensionStyleEditorDialog,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.pending_placed_menu.take().is_some() {
            ui.open_popup(ORDINATE_PLACED_MENU);
        }
        let Some(_popup) = ui.begin_popup(ORDINATE_PLACED_MENU) else {
            return;
        };
        let Some(ord_name) = self.selected_ordinate.clone() else {
            return;
        };
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&doc_id) else {
            return;
        };
        let active = drawing.active_sheet();
        let Some(ord) = drawing
            .ordinate_dimensions_on_sheet(active)
            .into_iter()
            .find(|d| d.name == ord_name)
            .cloned()
        else {
            return;
        };
        let origin_hidden = drawing
            .ordinate_origins_on_sheet(active)
            .into_iter()
            .find(|o| o.name == ord.origin_name)
            .is_some_and(|o| !o.indicator_visible);

        if ui.menu_item("Repeat Ordinate") {
            self.start(state);
        }
        let _ = ui.menu_item("Select Other");
        if ui.menu_item("Delete") {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::DeleteOrdinate {
                    drawing: doc_id,
                    name: ord_name.clone(),
                },
            ));
            self.selected_ordinate = None;
        }
        ui.separator();
        if ui
            .menu_item_config("Hide Origin Indicator")
            .selected(origin_hidden)
            .build()
        {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::SetOrdinateOriginVisibility {
                    drawing: doc_id,
                    origin_name: ord.origin_name.clone(),
                    visible: origin_hidden,
                },
            ));
            self.redraw_frames = 3;
        }
        if let Some(_prec) = ui.begin_menu("Precision") {
            let style = drawing.resolve_dimension_style(ord.style_name.as_deref());
            let cur = ord.effective_precision(&style);
            for (idx, label) in PRECISION_MENU_LABELS.iter().enumerate() {
                if ui.menu_item_config(label).selected(cur == idx).build() {
                    let mut updated = ord.clone();
                    updated.precision = Some(idx as u8);
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::UpdateOrdinate {
                            drawing: doc_id,
                            dimension: Box::new(updated),
                        },
                    ));
                }
            }
        }
        let _ = ui.menu_item("Edit");
        let _ = ui.menu_item("Text");
        if ui.menu_item("Arrange Dimensions") {
            let group: Vec<DrawingOrdinateDimension> = drawing
                .ordinate_dimensions_on_sheet(active)
                .into_iter()
                .filter(|d| d.origin_name == ord.origin_name)
                .cloned()
                .collect();
            let arranged = arrange_ordinate_dimensions(&group);
            if !arranged.is_empty() {
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::UpdateOrdinateBatch {
                        drawing: doc_id,
                        label: "Arrange Ordinate Dimensions".into(),
                        dimensions: arranged,
                    },
                ));
            }
        }
        if ui.menu_item("Edit Dimension Style") {
            let style = drawing.resolve_dimension_style(ord.style_name.as_deref());
            style_editor.open_for(doc_id, style, StyleEditorTab::Units);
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
