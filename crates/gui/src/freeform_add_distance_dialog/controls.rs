// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Add Distance dialog: Entity/Plane selectors, entity filters, and OK/Cancel (#3918).
use super::FreeformAddDistanceDialog;
use super::types::{
    GuiFreeformAddDistanceAction, GuiFreeformAddDistancePickTarget, GuiFreeformAddDistancePreview,
    GuiFreeformAddDistanceRequest, GuiFreeformEntityFilter,
};
use crate::widget_abi;
use crate::{GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;

impl FreeformAddDistanceDialog {
    pub(super) fn draw_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.draw_selectors(ui, actions);
        ui.spacing();
        self.draw_entity_filters(ui, actions);
        ui.spacing();
        self.draw_prompt_and_status(ui, state);
    }

    fn draw_selectors(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let half = ((avail - 4.0) * 0.5).floor().max(56.0);
        let entity_label = if self.entity_point_cm.is_some() {
            format!("Entity: {}##ff-add-dist-entity", self.entity_label)
        } else {
            "Entity##ff-add-dist-entity".to_string()
        };
        if selector_pill(
            ui,
            &entity_label,
            self.entity_point_cm.is_some(),
            self.pick_target == GuiFreeformAddDistancePickTarget::Entity,
            [half, 24.0],
        ) {
            self.pick_target = GuiFreeformAddDistancePickTarget::Entity;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
                GuiFreeformAddDistanceAction::SetPickTarget(
                    GuiFreeformAddDistancePickTarget::Entity,
                ),
            )));
        }
        ui.same_line_with_spacing(0.0, 4.0);
        let plane_label = if self.plane.is_some() {
            format!("Plane: {}##ff-add-dist-plane", self.plane_label)
        } else {
            "Plane##ff-add-dist-plane".to_string()
        };
        if selector_pill(
            ui,
            &plane_label,
            self.plane.is_some(),
            self.pick_target == GuiFreeformAddDistancePickTarget::Plane,
            [half, 24.0],
        ) {
            self.pick_target = GuiFreeformAddDistancePickTarget::Plane;
            widget_abi::release_keyboard_focus(ui);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
                GuiFreeformAddDistanceAction::SetPickTarget(
                    GuiFreeformAddDistancePickTarget::Plane,
                ),
            )));
        }
    }

    fn draw_entity_filters(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text(format!("Filter: {}", self.filter.label()));
        let avail = ui.content_region_avail()[0].max(150.0);
        let count = GuiFreeformEntityFilter::ALL.len() as f32;
        let spacing = 3.0;
        let btn_w = ((avail - spacing * (count - 1.0)) / count)
            .floor()
            .max(36.0);
        for (idx, filter) in GuiFreeformEntityFilter::ALL.into_iter().enumerate() {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, spacing);
            }
            let active = self.filter == filter;
            let color = if active {
                ui.style_color(imgui::StyleColor::ButtonActive)
            } else {
                ui.style_color(imgui::StyleColor::Button)
            };
            let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
            let label = format!("{}##ff-add-dist-filter-{}", filter.label(), idx);
            if widget_abi::button(ui, &label, [btn_w, 22.0]) {
                self.filter = filter;
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
                    GuiFreeformAddDistanceAction::SetFilter(filter),
                )));
            }
        }
    }

    fn draw_prompt_and_status(&self, ui: &Ui, state: &GuiCommandState) {
        let prompt = match self.pick_target {
            GuiFreeformAddDistancePickTarget::Entity => "Select a freeform entity",
            GuiFreeformAddDistancePickTarget::Plane => "Select a plane or planar face",
        };
        ui.text_disabled(prompt);
        if let Some(preview) = &state.freeform_add_distance_preview {
            match &preview.result {
                GuiFreeformAddDistancePreview::Ready { distance_cm } => {
                    ui.text(format!("Distance: {:.3} mm", distance_cm * 10.0));
                }
                GuiFreeformAddDistancePreview::Failed(msg) => {
                    ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
                }
                GuiFreeformAddDistancePreview::Incomplete => {}
            }
        }
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        request: Option<&GuiFreeformAddDistanceRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.separator();
        let ready = request.is_some_and(|req| {
            state
                .freeform_add_distance_preview
                .as_ref()
                .is_some_and(|preview| {
                    preview.request == *req
                        && matches!(preview.result, GuiFreeformAddDistancePreview::Ready { .. })
                })
        });
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
        {
            let _disabled = ui.begin_disabled(!ready);
            if widget_abi::button(ui, "OK", [btn_w, 24.0])
                && let Some(req) = request.cloned()
            {
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
                    GuiFreeformAddDistanceAction::Commit(Box::new(req)),
                )));
                self.reset_for_next_selection();
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if widget_abi::button(ui, "Cancel", [btn_w, 24.0]) {
            self.close(actions);
        }
    }
}

fn selector_pill(ui: &Ui, label: &str, populated: bool, active: bool, size: [f32; 2]) -> bool {
    let color = if active {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else if populated {
        [0.24, 0.44, 0.66, 0.9]
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}
