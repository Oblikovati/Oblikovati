// SPDX-License-Identifier: GPL-2.0-only
//! Interactive drawing Crop tool: rectangular two-corner crop and preselected view-sketch crop.
use crate::declarative::view_models::drawing::{
    GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition,
    GuiDrawingCropBoundary as DrawingCropBoundary,
};
use crate::{GuiCommandState, GuiDrawingCropAction, GuiDrawingCropCreateRequest, GuiShellAction};
use imgui::Ui;

const NOTICE_TITLE: &str = "Crop";
const NO_CLOSED_PROFILE_MESSAGE: &str = "The view does not contain a sketch with a closed profile.";

/// Interactive stage of the Place Views > Crop command.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum CropStage {
    #[default]
    Idle,
    SelectTarget,
    PickFirstCorner {
        view_name: String,
    },
    PickSecondCorner {
        view_name: String,
        first_corner_mm: [f64; 2],
    },
}

/// Live preview of the crop rectangle while picking the second corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CropRectPreview {
    pub first_corner_mm: [f64; 2],
    pub second_corner_mm: [f64; 2],
}

/// Owns the interactive state for the drawing Crop command.
#[derive(Default)]
pub(crate) struct CropViewTool {
    pub(super) stage: CropStage,
    hover_mm: Option<[f64; 2]>,
    document: Option<u64>,
    notice_open: bool,
    notice_opening: bool,
}

impl CropViewTool {
    pub(super) fn is_active(&self) -> bool {
        !matches!(self.stage, CropStage::Idle)
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_active() || self.notice_open || self.notice_opening
    }

    pub(crate) fn cancel(&mut self) {
        self.stage = CropStage::Idle;
        self.hover_mm = None;
        self.document = None;
    }

    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.is_active() && self.document != state.document {
            self.cancel();
        }
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            CropStage::Idle => None,
            CropStage::SelectTarget => Some("Select a view or view sketch"),
            CropStage::PickFirstCorner { .. } => Some("Select first rectangle corner"),
            CropStage::PickSecondCorner { .. } => Some("Select second rectangle corner"),
        }
    }

    pub(super) fn preview_rect(&self) -> Option<CropRectPreview> {
        let CropStage::PickSecondCorner {
            first_corner_mm, ..
        } = self.stage
        else {
            return None;
        };
        let second_corner_mm = self.hover_mm.unwrap_or(first_corner_mm);
        Some(CropRectPreview {
            first_corner_mm,
            second_corner_mm,
        })
    }

    pub(super) fn update_hover(&mut self, sheet_mm: [f64; 2]) {
        if matches!(self.stage, CropStage::PickSecondCorner { .. }) {
            self.hover_mm = Some(sheet_mm);
        }
    }

    /// Start Crop from Place Views or Repeat Crop. If a view-owned sketch is preselected,
    /// validate it immediately and either crop at once or display the informational notice.
    pub(super) fn start(
        &mut self,
        state: &GuiCommandState,
        selected_sketch: Option<(&str, &str)>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.document = Some(doc_id);
        self.hover_mm = None;
        if let Some((view_name, sketch_name)) = selected_sketch {
            let boundary = find_view(state, view_name)
                .and_then(|v| v.sketches.iter().find(|s| s.name == sketch_name))
                .and_then(|s| s.closed_crop_boundary());
            if let Some(boundary) = boundary {
                actions.push(GuiShellAction::DrawingCrop(GuiDrawingCropAction::Create(
                    GuiDrawingCropCreateRequest {
                        drawing: doc_id,
                        view_name: view_name.to_owned(),
                        boundary,
                        source_sketch: Some(sketch_name.to_owned()),
                        display_cut_lines: true,
                    },
                )));
                // Stay active prompting for another view or view sketch.
                self.stage = CropStage::SelectTarget;
            } else {
                self.stage = CropStage::Idle;
                self.notice_open = true;
                self.notice_opening = true;
            }
            return;
        }
        self.stage = CropStage::SelectTarget;
    }

    /// Restart Crop in view-selection mode (used by Repeat Crop in the browser context menu).
    pub(crate) fn repeat(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.document = Some(doc_id);
        self.hover_mm = None;
        self.stage = CropStage::SelectTarget;
    }

    /// Choose a placed view on the sheet to define a rectangular crop boundary.
    pub(super) fn select_view(&mut self, view_name: &str) {
        if matches!(self.stage, CropStage::SelectTarget) {
            self.stage = CropStage::PickFirstCorner {
                view_name: view_name.to_owned(),
            };
            self.hover_mm = None;
        }
    }

    /// Handle a left-click on the drawing sheet during corner picking.
    pub(super) fn handle_sheet_click(
        &mut self,
        sheet_mm: [f64; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.stage.clone() {
            CropStage::PickFirstCorner { view_name } => {
                self.hover_mm = Some(sheet_mm);
                self.stage = CropStage::PickSecondCorner {
                    view_name,
                    first_corner_mm: sheet_mm,
                };
            }
            CropStage::PickSecondCorner {
                view_name,
                first_corner_mm,
            } => {
                let Some(doc_id) = state.document else {
                    return;
                };
                let Some(view) = find_view(state, &view_name) else {
                    self.cancel();
                    return;
                };
                let c0 = [
                    first_corner_mm[0] - view.center_x_mm,
                    first_corner_mm[1] - view.center_y_mm,
                ];
                let c1 = [
                    sheet_mm[0] - view.center_x_mm,
                    sheet_mm[1] - view.center_y_mm,
                ];
                let boundary = DrawingCropBoundary::Rectangular {
                    min_mm: [c0[0].min(c1[0]), c0[1].min(c1[1])],
                    max_mm: [c0[0].max(c1[0]), c0[1].max(c1[1])],
                };
                if boundary.validate().is_ok() {
                    actions.push(GuiShellAction::DrawingCrop(GuiDrawingCropAction::Create(
                        GuiDrawingCropCreateRequest {
                            drawing: doc_id,
                            view_name,
                            boundary,
                            source_sketch: None,
                            display_cut_lines: true,
                        },
                    )));
                    self.cancel();
                }
            }
            CropStage::Idle | CropStage::SelectTarget => {}
        }
    }

    /// Render any transient validation notice modal and handle Escape cancellation.
    pub(super) fn panel(&mut self, ui: &Ui) {
        if self.is_active() && ui.is_key_pressed(imgui::Key::Escape) {
            self.cancel();
        }
        if std::mem::take(&mut self.notice_opening) {
            ui.open_popup(NOTICE_TITLE);
        }
        if !self.notice_open {
            return;
        }
        let mut open = self.notice_open;
        if let Some(_modal) = ui
            .modal_popup_config(NOTICE_TITLE)
            .always_auto_resize(true)
            .opened(&mut open)
            .begin_popup()
        {
            crate::accessibility::record_dialog(ui, NOTICE_TITLE);
            ui.text(NO_CLOSED_PROFILE_MESSAGE);
            ui.spacing();
            if crate::accessibility::button(ui, "OK", [88., 0.], true) {
                self.notice_open = false;
                ui.close_current_popup();
            }
        }
        self.notice_open &= open;
    }
}

fn find_view<'a>(
    state: &'a GuiCommandState,
    view_name: &str,
) -> Option<&'a DrawingBaseViewDefinition> {
    let doc_id = state.document?;
    let drawing = state.drawing_documents.get(&doc_id)?;
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .find(|v| v.name == view_name)
}

/// Bundled drawing Crop, Break Out, Slice, Overlay, and view-sketch tools owned by `DocumentWorkspaces`.
#[derive(Default)]
pub(crate) struct DrawingCropTools {
    pub(crate) crop_view: CropViewTool,
    pub(crate) break_out: super::break_out_dialog::BreakOutDialog,
    pub(crate) slice_view: super::slice_view_dialog::SliceViewDialog,
    pub(crate) overlay_view: super::overlay_view_dialog::OverlayViewDialog,
    pub(crate) drawing_sketch: super::drawing_sketch_tool::DrawingSketchTool,
    pub(crate) general_dimension: super::drawing_dimension::GeneralDimensionTool,
    pub(crate) sheet_dialogs: super::drawing_sheets::DrawingSheetDialogs,
    pub(crate) highlighted_crop: Option<String>,
    pub(crate) selected_sketch: Option<(String, String)>,
}

impl DrawingCropTools {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.drawing_sketch.register_dockable(registry)?;
        self.break_out.register_dockable(registry)?;
        self.slice_view.register_dockable(registry)?;
        self.overlay_view.register_dockable(registry)?;
        self.general_dimension.register_dockable(registry)
    }
    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        self.crop_view.sync_before_docking(state);
        self.break_out.sync_before_docking(state);
        self.slice_view.sync_before_docking(state);
        self.overlay_view.sync_before_docking(state);
        self.drawing_sketch.sync_before_docking(state);
        self.general_dimension.sync_before_docking(state);
    }
    pub(super) fn cancel_all(&mut self) {
        self.crop_view.cancel();
        self.break_out.cancel();
        self.slice_view.cancel();
        self.overlay_view.cancel();
        self.drawing_sketch.cancel();
        self.general_dimension.cancel();
    }
    pub(super) fn needs_frame(&self) -> bool {
        self.crop_view.needs_frame()
            || self.break_out.needs_frame()
            || self.slice_view.needs_frame()
            || self.overlay_view.needs_frame()
            || self.drawing_sketch.needs_frame()
            || self.general_dimension.needs_frame()
            || self.sheet_dialogs.needs_frame()
    }
    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        self.crop_view
            .status_prompt()
            .or_else(|| self.break_out.status_prompt())
            .or_else(|| self.slice_view.status_prompt())
            .or_else(|| self.overlay_view.status_prompt())
            .or_else(|| self.drawing_sketch.status_prompt())
            .or_else(|| self.general_dimension.status_prompt())
    }
    pub(crate) fn sync_browser_requests(
        &mut self,
        view: &mut crate::application::workspace_layout::browser_view::BrowserView,
        state: &GuiCommandState,
    ) {
        self.selected_sketch = view.selected_drawing_sketch.clone();
        self.highlighted_crop = view.highlighted_drawing_crop.clone();
        if let Some((view_name, sketch_name)) = view.edit_drawing_sketch.take() {
            self.cancel_all();
            self.drawing_sketch
                .open_edit(state, &view_name, &sketch_name);
        }
        if std::mem::take(&mut view.repeat_drawing_crop) {
            self.cancel_all();
            self.crop_view.repeat(state);
        }
        if let Some((view_name, break_out_name)) = view.edit_drawing_break_out.take() {
            self.cancel_all();
            self.break_out.open_edit(state, &view_name, &break_out_name);
        }
        if std::mem::take(&mut view.repeat_drawing_break_out) {
            self.cancel_all();
            self.break_out.repeat(state);
        }
        if let Some((view_name, slice_name)) = view.edit_drawing_slice.take() {
            self.cancel_all();
            self.slice_view.open_edit(state, &view_name, &slice_name);
        }
        if std::mem::take(&mut view.repeat_drawing_slice) {
            self.cancel_all();
            self.slice_view.repeat(state);
        }
        if let Some((parent_view, overlay_name)) = view.edit_drawing_overlay.take() {
            self.cancel_all();
            self.overlay_view
                .open_edit(state, &parent_view, &overlay_name);
        }
        if std::mem::take(&mut view.repeat_drawing_overlay) {
            self.cancel_all();
            self.overlay_view.start(state);
        }
        self.general_dimension.general_table.highlighted_table =
            view.highlighted_drawing_table.take();
        if let Some(selected) = view.selected_drawing_table.clone() {
            self.general_dimension.general_table.selected_table = Some(selected);
        }
        if let Some(table_name) = view.edit_drawing_table.take() {
            self.general_dimension
                .general_table
                .open_editor_for(state, &table_name);
        }
        if let Some(sheet_index) = view.open_edit_sheet.take() {
            self.sheet_dialogs.open_edit(state, sheet_index);
        }
        if let Some(sheet_index) = view.open_create_sheet_format.take() {
            self.sheet_dialogs.open_create_format(state, sheet_index);
        }
    }
    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.crop_view.panel(ui);
        if let Some(outcome) = self.drawing_sketch.panel(ui, state, actions) {
            match outcome {
                super::drawing_sketch_tool::DrawingSketchOutcome::Finished {
                    view_name,
                    sketch_name,
                    entities,
                } => {
                    self.break_out.on_view_sketch_finished(
                        state,
                        &view_name,
                        sketch_name,
                        &entities,
                    );
                }
                super::drawing_sketch_tool::DrawingSketchOutcome::Cancelled => {
                    self.break_out.on_view_sketch_cancelled();
                }
            }
        }
        self.break_out.panel(ui, state, actions);
        self.slice_view.panel(ui, state, actions);
        self.overlay_view.panel(ui, state, actions);
        self.general_dimension.draw_dialogs(ui, state, actions);
        self.sheet_dialogs.panel(ui, state, actions);
    }
}
