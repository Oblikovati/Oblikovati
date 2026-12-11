// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Part Surface Sculpt dialog (#3918).
use super::SculptDialog;
use super::types::{GuiSculptAction, GuiSculptPickMode, side_label};
use crate::declarative::view_models::feature::{SculptOperation, SculptSurfaceSide};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

impl SculptDialog {
    pub(super) fn draw_operation_row(&mut self, ui: &Ui) {
        ui.text("Operation");
        for (idx, (op, label)) in [
            (SculptOperation::Fill, "Fill##sculpt-op-fill"),
            (SculptOperation::Remove, "Remove##sculpt-op-remove"),
            (SculptOperation::NewSolid, "New Solid##sculpt-op-new-solid"),
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 6.0);
            }
            let active = self.operation == op;
            let highlight = active.then(|| {
                ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive))
            });
            if ui.button_with_size(label, [84.0, 24.0]) {
                self.operation = op;
            }
            drop(highlight);
        }
    }

    pub(super) fn draw_selectors(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let surf_active = self.pick_mode == GuiSculptPickMode::Surfaces;
        let surf_label = match self.surfaces.len() {
            0 => "Surfaces (0)##sculpt-surfaces".to_string(),
            1 => format!(
                "Surfaces: {}##sculpt-surfaces",
                self.surface_names.first().map_or("1", String::as_str)
            ),
            n => format!("Surfaces ({n})##sculpt-surfaces"),
        };
        let surf_tint = surf_active.then(|| {
            ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive))
        });
        if ui.button_with_size(&surf_label, [220.0, 24.0]) {
            self.set_pick_mode(GuiSculptPickMode::Surfaces, actions);
        }
        drop(surf_tint);
        if !self.surfaces.is_empty() {
            ui.same_line_with_spacing(0.0, 6.0);
            if ui.small_button("X##sculpt-clear-surfaces") {
                self.surfaces.clear();
                self.surface_names.clear();
                self.set_pick_mode(GuiSculptPickMode::Surfaces, actions);
            }
        }

        let solid_enabled = self.operation.requires_solid();
        let solid_active = solid_enabled && self.pick_mode == GuiSculptPickMode::Solid;
        let solid_label = match &self.target_solid_name {
            Some(name) if solid_enabled => format!("Solid: {name}##sculpt-solid"),
            _ => "Solid##sculpt-solid".to_string(),
        };
        let disabled = ui.begin_disabled(!solid_enabled);
        let solid_tint = solid_active.then(|| {
            ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive))
        });
        if ui.button_with_size(&solid_label, [220.0, 24.0]) {
            self.set_pick_mode(GuiSculptPickMode::Solid, actions);
        }
        drop(solid_tint);
        drop(disabled);
    }

    pub(super) fn draw_preview_and_expand_row(&mut self, ui: &Ui) {
        ui.checkbox("Preview##sculpt-preview", &mut self.preview_enabled);
        ui.same_line_with_spacing(0.0, 12.0);
        let chevron = if self.expanded {
            "<< Side Selection##sculpt-expand"
        } else {
            ">> Side Selection##sculpt-expand"
        };
        if ui.button(chevron) {
            self.expanded = !self.expanded;
        }
    }

    pub(super) fn draw_side_selection(&mut self, ui: &Ui) {
        ui.text("Side Selection");
        if self.surfaces.is_empty() {
            ui.text_disabled("No surfaces selected");
            return;
        }
        for idx in 0..self.surfaces.len() {
            let name = self
                .surface_names
                .get(idx)
                .map_or("Surface", String::as_str);
            ui.text(name);
            ui.same_line_with_spacing(0.0, 10.0);
            let current = self.surfaces[idx].side;
            let btn_label = format!("{}##sculpt-side-btn-{idx}", side_label(current));
            let popup_id = format!("sculpt-side-popup-{idx}");
            if ui.button(&btn_label) {
                ui.open_popup(&popup_id);
            }
            ui.popup(&popup_id, || {
                for choice in SculptSurfaceSide::ALL {
                    let choice_label = format!(
                        "{}##sculpt-side-choice-{idx}-{choice:?}",
                        side_label(choice)
                    );
                    if ui
                        .selectable_config(&choice_label)
                        .selected(current == choice)
                        .build()
                    {
                        self.surfaces[idx].side = choice;
                    }
                }
            });
        }
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let request = self.request(state);
        let can_commit = request.as_ref().is_some_and(|req| {
            GuiShellAction::Sculpt(GuiSculptAction::Commit(Box::new(req.clone()))).enabled(state)
        });
        let ok_disabled = ui.begin_disabled(!can_commit);
        if ui.button_with_size("OK##sculpt-ok", [72.0, 24.0])
            && let Some(req) = request
        {
            self.submitted = Some(req.clone());
            actions.push(GuiShellAction::Sculpt(GuiSculptAction::Commit(Box::new(
                req,
            ))));
        }
        drop(ok_disabled);
        ui.same_line_with_spacing(0.0, 8.0);
        ui.button_with_size("Cancel##sculpt-cancel", [72.0, 24.0])
    }
}
