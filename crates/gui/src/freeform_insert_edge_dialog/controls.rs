// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Insert Edge dialog: Edges selector, Location, Side, Mode, and OK/Cancel (#3918).
use super::FreeformInsertEdgeDialog;
use super::types::{
    GuiFreeformInsertEdgeAction, GuiFreeformInsertEdgeMode, GuiFreeformInsertEdgePreview,
    GuiFreeformInsertEdgeRequest, GuiFreeformInsertEdgeSide,
};
use crate::widget_abi;
use crate::{GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;

impl FreeformInsertEdgeDialog {
    pub(super) fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState) {
        self.draw_edge_selector(ui);
        ui.spacing();
        self.draw_location_field(ui);
        ui.spacing();
        self.draw_side_options(ui);
        ui.spacing();
        self.draw_mode_options(ui);
        ui.spacing();
        self.draw_status(ui, state);
    }

    fn draw_edge_selector(&mut self, ui: &Ui) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let populated = self.selected_edge.is_some();
        let label = match &self.selected_edge {
            Some(edge) => format!("Edges: {}##ff-insert-edge-sel", edge.label),
            None => "Edges##ff-insert-edge-sel".to_string(),
        };
        let color = if populated {
            [0.24, 0.44, 0.66, 0.9]
        } else {
            ui.style_color(imgui::StyleColor::ButtonActive)
        };
        let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
        if widget_abi::button(ui, &label, [avail, 24.0]) {
            widget_abi::release_keyboard_focus(ui);
        }
        if !populated {
            ui.text_disabled("Select edges");
        }
    }

    fn draw_location_field(&mut self, ui: &Ui) {
        let valid = self.parsed_location().is_some();
        ui.align_text_to_frame_padding();
        ui.text("Location");
        ui.same_line_with_spacing(0.0, 12.0);
        let _border = (!valid).then(|| {
            widget_abi::push_style_color(ui, imgui::StyleColor::FrameBg, [0.42, 0.16, 0.16, 0.9])
        });
        ui.set_next_item_width(ui.content_region_avail()[0].max(80.0));
        ui.input_text("##ff-insert-edge-location", &mut self.location_text)
            .build();
    }

    fn draw_side_options(&mut self, ui: &Ui) {
        ui.text(format!("Side: {}", self.side.label()));
        let avail = ui.content_region_avail()[0].max(120.0);
        let half = ((avail - 4.0) * 0.5).floor().max(56.0);
        for (idx, side) in GuiFreeformInsertEdgeSide::ALL.into_iter().enumerate() {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let active = self.side == side;
            let color = if active {
                ui.style_color(imgui::StyleColor::ButtonActive)
            } else {
                ui.style_color(imgui::StyleColor::Button)
            };
            let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
            let label = format!("{}##ff-insert-edge-side-{}", side.label(), idx);
            if widget_abi::button(ui, &label, [half, 22.0]) {
                self.side = side;
                widget_abi::release_keyboard_focus(ui);
            }
        }
    }

    fn draw_mode_options(&mut self, ui: &Ui) {
        ui.text(format!("Mode: {}", self.mode.label()));
        let avail = ui.content_region_avail()[0].max(120.0);
        let half = ((avail - 4.0) * 0.5).floor().max(56.0);
        for (idx, mode) in GuiFreeformInsertEdgeMode::ALL.into_iter().enumerate() {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let active = self.mode == mode;
            let color = if active {
                ui.style_color(imgui::StyleColor::ButtonActive)
            } else {
                ui.style_color(imgui::StyleColor::Button)
            };
            let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
            let label = format!("{}##ff-insert-edge-mode-{}", mode.label(), idx);
            if widget_abi::button(ui, &label, [half, 22.0]) {
                self.mode = mode;
                widget_abi::release_keyboard_focus(ui);
            }
        }
    }

    fn draw_status(&self, ui: &Ui, state: &GuiCommandState) {
        if let Some(preview) = &state.freeform_insert_edge_preview
            && let GuiFreeformInsertEdgePreview::Failed(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        request: Option<&GuiFreeformInsertEdgeRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state
                .freeform_insert_edge_preview
                .as_ref()
                .is_some_and(|preview| {
                    preview.request == *req
                        && matches!(preview.result, GuiFreeformInsertEdgePreview::Ready { .. })
                })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
                    GuiFreeformInsertEdgeAction::Commit(Box::new(req)),
                )));
                self.close_after_commit();
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if widget_abi::button(ui, "Cancel", [btn_w, 24.0]) {
            self.close(actions);
        }
    }
}
