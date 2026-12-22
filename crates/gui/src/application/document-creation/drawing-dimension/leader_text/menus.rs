// SPDX-License-Identifier: GPL-2.0-only
//! Right-click placement and placed-leader context menus for Drawing Leader Text.
use super::tool::{LeaderTextStage, LeaderTextTool, PLACED_LEADER_MENU, PLACEMENT_LEADER_MENU};
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

impl LeaderTextTool {
    pub(super) fn draw_menus(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if std::mem::take(&mut self.pending_placement_menu) {
            ui.open_popup(PLACEMENT_LEADER_MENU);
        }
        if let Some(name) = self.pending_placed_menu.take() {
            self.selected_leader = Some(name);
            ui.open_popup(PLACED_LEADER_MENU);
        }
        self.draw_placement_menu(ui, state);
        self.draw_placed_menu(ui, state, actions);
    }

    fn draw_placement_menu(&mut self, ui: &Ui, state: &GuiCommandState) {
        let Some(_popup) = ui.begin_popup(PLACEMENT_LEADER_MENU) else {
            return;
        };
        ui.text_disabled("Marking Menu");
        let can_continue = matches!(
            &self.stage,
            LeaderTextStage::PickingPoints { points_mm, .. } if points_mm.len() >= 2
        );
        let disabled = ui.begin_disabled(!can_continue);
        if crate::accessibility::button(ui, "Continue", [110.0, 0.0], can_continue) {
            self.begin_format_text_for_new(state);
            ui.close_current_popup();
        }
        drop(disabled);
        ui.same_line();
        if crate::accessibility::button(ui, "Cancel", [110.0, 0.0], true) {
            self.cancel();
            ui.close_current_popup();
        }
        ui.separator();
        let can_back = matches!(
            &self.stage,
            LeaderTextStage::PickingPoints { points_mm, .. } if points_mm.len() >= 2
        );
        if crate::accessibility::menu_item_enabled(ui, "Back", can_back)
            && let LeaderTextStage::PickingPoints { points_mm, .. } = &mut self.stage
            && points_mm.len() > 1
        {
            points_mm.pop();
        }
        // Single-segment Leader is shown disabled once an edge and leader point have been picked.
        crate::accessibility::menu_item_enabled(ui, "Single-segment Leader", false);
        ui.separator();
        crate::accessibility::menu_item(ui, "Zoom Window");
        crate::accessibility::menu_item(ui, "Zoom All");
        crate::accessibility::menu_item(ui, "Pan");
    }

    fn draw_placed_menu(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_popup) = ui.begin_popup(PLACED_LEADER_MENU) else {
            return;
        };
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(name) = self.selected_leader.clone() else {
            return;
        };
        let leader = state.drawing_documents.get(&doc_id).and_then(|doc| {
            doc.leader_texts_on_sheet(doc.active_sheet())
                .into_iter()
                .find(|l| l.name == name)
                .cloned()
        });
        let Some(leader) = leader else {
            return;
        };

        if crate::accessibility::menu_item(ui, "Edit Leader Text") {
            self.open_edit_existing(doc_id, leader.clone());
        }
        if crate::accessibility::menu_item(ui, "Edit Unit Attributes") {
            let std_name = state
                .drawing_documents
                .get(&doc_id)
                .map(|d| format!("Default Standard ({})", d.standard_style().wire_name))
                .unwrap_or_else(|| "Default Standard (ISO)".into());
            self.unit_attributes_dialog
                .open_for(doc_id, &std_name, leader.clone());
        }
        if crate::accessibility::menu_item(ui, "Edit Arrowhead") {
            self.arrowhead_palette.open_for(doc_id, leader.clone());
        }
        ui.separator();
        if crate::accessibility::menu_item(ui, "Add Vertex / Leader") {
            self.document = Some(doc_id);
            self.stage = LeaderTextStage::AddVertex {
                leader_name: leader.name.clone(),
            };
        }
        if crate::accessibility::menu_item(ui, "Delete Leader") {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::DeleteLeaderText {
                    drawing: doc_id,
                    name: leader.name.clone(),
                },
            ));
            self.selected_leader = None;
        }
        crate::accessibility::menu_item(ui, "Pattern Symbols/Blocks");
        if crate::accessibility::menu_item_selected(
            ui,
            "Attach Text to Leader",
            leader.attached_to_leader,
        ) {
            let mut updated = leader.clone();
            updated.attached_to_leader = !updated.attached_to_leader;
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateLeaderText {
                    drawing: doc_id,
                    leader_text: Box::new(updated),
                },
            ));
        }
        ui.separator();
        crate::accessibility::menu_item(ui, "Copy");
        if crate::accessibility::menu_item(ui, "Delete") {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::DeleteLeaderText {
                    drawing: doc_id,
                    name: leader.name.clone(),
                },
            ));
            self.selected_leader = None;
        }
        ui.separator();
        crate::accessibility::menu_item(ui, "Edit Dimension Style");
        crate::accessibility::menu_item(ui, "New Dimension Style");
    }
}
