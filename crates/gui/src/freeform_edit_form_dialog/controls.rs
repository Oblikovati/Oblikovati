// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Edit Form dialog (#3918).
use super::{
    EditFormDisplay, EditFormFilter, EditFormSpace, EditFormTransformMode, FreeformEditFormDialog,
    SoftModFalloff, SoftModType,
};
use crate::widget_abi;
use imgui::{StyleColor, Ui};

impl FreeformEditFormDialog {
    pub(super) fn draw_body(&mut self, ui: &Ui) {
        self.draw_entity_row(ui);
        self.draw_filter_row(ui);
        self.draw_transform_mode_row(ui);
        self.draw_space_row(ui);
        self.draw_loop_and_display_rows(ui);
        self.draw_modification_section(ui);
        self.draw_locate_and_extrude_rows(ui);
    }

    pub(super) fn draw_footer(&self, ui: &Ui) -> bool {
        let can_accept = self.selected_entities > 0;
        let disabled = ui.begin_disabled(!can_accept);
        let _ok = widget_abi::button(ui, "OK##ff-edit-ok", [88.0, 24.0]);
        drop(disabled);
        ui.same_line_with_spacing(0.0, 8.0);
        widget_abi::button(ui, "Cancel##ff-edit-cancel", [88.0, 24.0])
    }

    fn draw_entity_row(&self, ui: &Ui) {
        ui.text("Entity");
        ui.same_line_with_spacing(0.0, 8.0);
        let prompt = if self.selected_entities == 0 {
            format!("Select {}##ff-edit-entity", self.filter.label())
        } else {
            format!("{} selected##ff-edit-entity", self.selected_entities)
        };
        let avail = ui.content_region_avail()[0].max(96.0);
        let _ = pill_button(ui, &prompt, self.selected_entities > 0, [avail, 22.0]);
    }

    fn draw_filter_row(&mut self, ui: &Ui) {
        ui.text("Filter");
        for (index, item) in EditFormFilter::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##ff-filter-{}", item.label(), item.label());
            if pill_button(ui, &label, self.filter == item, [62.0, 22.0]) {
                self.filter = item;
            }
        }
    }

    fn draw_transform_mode_row(&mut self, ui: &Ui) {
        ui.text("Transform Mode");
        for (index, mode) in EditFormTransformMode::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let width = match mode {
                EditFormTransformMode::All => 36.0,
                EditFormTransformMode::Translation => 88.0,
                EditFormTransformMode::Rotation => 72.0,
                EditFormTransformMode::Scale => 56.0,
            };
            let label = format!("{}##ff-mode-{}", mode.label(), mode.label());
            if pill_button(ui, &label, self.transform_mode == mode, [width, 22.0]) {
                self.transform_mode = mode;
            }
        }
    }

    fn draw_space_row(&mut self, ui: &Ui) {
        ui.text("Space");
        for (index, space) in EditFormSpace::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##ff-space-{}", space.label(), space.label());
            if pill_button(ui, &label, self.space == space, [84.0, 22.0]) {
                self.space = space;
            }
        }
    }

    fn draw_loop_and_display_rows(&mut self, ui: &Ui) {
        ui.checkbox("Loop##ff-edit-loop", &mut self.select_loop);
        ui.same_line_with_spacing(0.0, 12.0);
        ui.text("Display");
        for mode in EditFormDisplay::ALL {
            ui.same_line_with_spacing(0.0, 4.0);
            let label = format!("{}##ff-display-{}", mode.label(), mode.label());
            if pill_button(ui, &label, self.display == mode, [64.0, 22.0]) {
                self.display = mode;
            }
        }
    }

    fn draw_modification_section(&mut self, ui: &Ui) {
        ui.checkbox(
            "Soft Modification##ff-edit-soft",
            &mut self.soft_modification,
        );
        if !self.soft_modification {
            return;
        }
        for (index, kind) in SoftModType::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##ff-soft-type-{}", kind.label(), kind.label());
            if pill_button(ui, &label, self.soft_type == kind, [84.0, 22.0]) {
                self.soft_type = kind;
            }
        }
        for (index, falloff) in SoftModFalloff::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##ff-soft-falloff-{}", falloff.label(), falloff.label());
            if pill_button(ui, &label, self.soft_falloff == falloff, [84.0, 22.0]) {
                self.soft_falloff = falloff;
            }
        }
    }

    fn draw_locate_and_extrude_rows(&mut self, ui: &Ui) {
        if pill_button(
            ui,
            "Locate##ff-edit-locate",
            self.locate_active,
            [96.0, 22.0],
        ) {
            self.locate_active = !self.locate_active;
        }
        ui.same_line_with_spacing(0.0, 8.0);
        ui.checkbox("Extrude##ff-edit-extrude", &mut self.extrude_enabled);
    }
}

fn pill_button(ui: &Ui, label: &str, active: bool, size: [f32; 2]) -> bool {
    let color = active
        .then(|| ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive)));
    let clicked = widget_abi::button(ui, label, size);
    drop(color);
    clicked
}
