// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Insert Edge dialog: Edges selector, Location, Side, Mode, and OK/Cancel (#3918).
use super::FreeformInsertEdgeDialog;
use super::types::{
    GuiFreeformInsertEdgeMode, GuiFreeformInsertEdgePreview, GuiFreeformInsertEdgeSide,
};
use crate::GuiCommandState;
use crate::feature_properties::freeform::{
    draw_failed_preview, draw_two_way_toggle, selector_pill,
};
use crate::widget_abi;
use imgui::Ui;

impl FreeformInsertEdgeDialog {
    pub(super) fn draw_controls(&mut self, ui: &Ui, state: &GuiCommandState) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let populated = self.selected_edge.is_some();
        let label = match &self.selected_edge {
            Some(edge) => format!("Edges: {}##ff-insert-edge-sel", edge.label),
            None => "Edges##ff-insert-edge-sel".to_string(),
        };
        if selector_pill(ui, &label, populated, !populated, [avail, 24.0]) {
            widget_abi::release_keyboard_focus(ui);
        }
        if !populated {
            ui.text_disabled("Select edges");
        }
        ui.spacing();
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
        ui.spacing();
        ui.text(format!("Side: {}", self.side.label()));
        let (s0, s1) = draw_two_way_toggle(
            ui,
            (
                &format!(
                    "{}##ff-insert-edge-side-0",
                    GuiFreeformInsertEdgeSide::Single.label()
                ),
                self.side == GuiFreeformInsertEdgeSide::Single,
            ),
            (
                &format!(
                    "{}##ff-insert-edge-side-1",
                    GuiFreeformInsertEdgeSide::Both.label()
                ),
                self.side == GuiFreeformInsertEdgeSide::Both,
            ),
        );
        if s0 {
            self.side = GuiFreeformInsertEdgeSide::Single;
            widget_abi::release_keyboard_focus(ui);
        }
        if s1 {
            self.side = GuiFreeformInsertEdgeSide::Both;
            widget_abi::release_keyboard_focus(ui);
        }
        ui.spacing();
        ui.text(format!("Mode: {}", self.mode.label()));
        let (m0, m1) = draw_two_way_toggle(
            ui,
            (
                &format!(
                    "{}##ff-insert-edge-mode-0",
                    GuiFreeformInsertEdgeMode::Simple.label()
                ),
                self.mode == GuiFreeformInsertEdgeMode::Simple,
            ),
            (
                &format!(
                    "{}##ff-insert-edge-mode-1",
                    GuiFreeformInsertEdgeMode::Exact.label()
                ),
                self.mode == GuiFreeformInsertEdgeMode::Exact,
            ),
        );
        if m0 {
            self.mode = GuiFreeformInsertEdgeMode::Simple;
            widget_abi::release_keyboard_focus(ui);
        }
        if m1 {
            self.mode = GuiFreeformInsertEdgeMode::Exact;
            widget_abi::release_keyboard_focus(ui);
        }
        ui.spacing();
        let failed = state
            .freeform_insert_edge_preview
            .as_ref()
            .and_then(|p| match &p.result {
                GuiFreeformInsertEdgePreview::Failed(msg) => Some(msg.as_str()),
                _ => None,
            });
        draw_failed_preview(ui, failed);
    }
}
