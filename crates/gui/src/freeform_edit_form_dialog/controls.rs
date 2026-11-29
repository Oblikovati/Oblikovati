// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the dockable Freeform Edit Form dialog (#3918).
use super::{
    EditFormDisplay, FreeformEditFormDialog, GuiFreeformEditFormAction, GuiFreeformEditFormFilter,
    GuiFreeformEditFormSoftFalloff, GuiFreeformEditFormSoftType, GuiFreeformEditFormSpace,
    GuiFreeformEditFormTransformMode,
};
use crate::widget_abi;
use crate::{GuiFreeformAction, GuiShellAction};
use imgui::{StyleColor, Ui};

impl FreeformEditFormDialog {
    pub(super) fn draw_body(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        self.draw_entity_row(ui);
        self.draw_filter_row(ui, actions);
        self.draw_transform_mode_row(ui, actions);
        self.draw_space_row(ui, actions);
        self.draw_loop_and_display_rows(ui);
        self.draw_modification_section(ui);
        self.draw_locate_and_extrude_rows(ui);
    }

    pub(super) fn draw_footer(&self, ui: &Ui) -> (bool, bool) {
        let can_accept = self.selected_entities > 0;
        let disabled = ui.begin_disabled(!can_accept);
        let ok = widget_abi::button(ui, "OK##ff-edit-ok", [88.0, 24.0]);
        drop(disabled);
        ui.same_line_with_spacing(0.0, 8.0);
        let cancel = widget_abi::button(ui, "Cancel##ff-edit-cancel", [88.0, 24.0]);
        (ok && can_accept, cancel)
    }

    fn draw_entity_row(&self, ui: &Ui) {
        ui.text("Entity");
        ui.same_line_with_spacing(0.0, 8.0);
        let prompt = if self.selected_entities == 0 {
            format!("{}##ff-edit-entity", self.filter.prompt())
        } else {
            format!("{} selected##ff-edit-entity", self.selected_entities)
        };
        let avail = ui.content_region_avail()[0].max(96.0);
        let _ = pill_button(ui, &prompt, self.selected_entities > 0, [avail, 22.0]);
    }

    fn draw_filter_row(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text(format!("Filter: {}", self.filter.label()));
        for (index, item) in GuiFreeformEditFormFilter::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##ff-filter-{}", item.label(), item.label());
            if pill_button(ui, &label, self.filter == item, [62.0, 22.0]) {
                self.filter = item;
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::EditForm(
                    GuiFreeformEditFormAction::SetFilter(item),
                )));
            }
        }
    }

    fn draw_transform_mode_row(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text(format!("Transform Mode: {}", self.transform_mode.label()));
        for (index, mode) in GuiFreeformEditFormTransformMode::ALL
            .into_iter()
            .enumerate()
        {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let width = match mode {
                GuiFreeformEditFormTransformMode::All => 36.0,
                GuiFreeformEditFormTransformMode::Translation => 88.0,
                GuiFreeformEditFormTransformMode::Rotation => 72.0,
                GuiFreeformEditFormTransformMode::Scale => 56.0,
            };
            let label = format!("{}##ff-mode-{}", mode.label(), mode.label());
            if pill_button(ui, &label, self.transform_mode == mode, [width, 22.0]) {
                self.transform_mode = mode;
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::EditForm(
                    GuiFreeformEditFormAction::SetTransformMode(mode),
                )));
            }
        }
    }

    fn draw_space_row(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text(format!("Space: {}", self.space.label()));
        for (index, space) in GuiFreeformEditFormSpace::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##ff-space-{}", space.label(), space.label());
            if pill_button(ui, &label, self.space == space, [84.0, 22.0]) {
                self.space = space;
                actions.push(GuiShellAction::Freeform(GuiFreeformAction::EditForm(
                    GuiFreeformEditFormAction::SetSpace(space),
                )));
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
        ui.text(format!("Type: {}", self.soft_type.label()));
        for (index, kind) in GuiFreeformEditFormSoftType::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##ff-soft-type-{}", kind.label(), kind.label());
            if pill_button(ui, &label, self.soft_type == kind, [84.0, 22.0]) {
                self.soft_type = kind;
            }
        }
        self.draw_soft_type_parameters(ui);
        ui.text(format!("Falloff: {}", self.soft_falloff.label()));
        for (index, falloff) in GuiFreeformEditFormSoftFalloff::ALL.into_iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##ff-soft-falloff-{}", falloff.label(), falloff.label());
            if pill_button(ui, &label, self.soft_falloff == falloff, [84.0, 22.0]) {
                self.soft_falloff = falloff;
            }
        }
        ui.text("Gradient");
        ui.same_line_with_spacing(0.0, 8.0);
        let width = ui.push_item_width(140.0);
        ui.slider(
            "##ff-soft-gradient",
            0.0_f32,
            1.0_f32,
            &mut self.soft_gradient,
        );
        width.end();
    }

    fn draw_soft_type_parameters(&mut self, ui: &Ui) {
        match self.soft_type {
            GuiFreeformEditFormSoftType::Circular => {
                ui.text("Radius");
                ui.same_line_with_spacing(0.0, 8.0);
                let width = ui.push_item_width(112.0);
                let _ = ui
                    .input_text("##ff-soft-radius", &mut self.soft_radius_text)
                    .build();
                width.end();
            }
            GuiFreeformEditFormSoftType::Rectangle => {
                draw_count_row(ui, "Length Count", "len", &mut self.soft_length_count);
                draw_count_row(ui, "Width Count", "wid", &mut self.soft_width_count);
            }
            GuiFreeformEditFormSoftType::Grow => {
                draw_count_row(ui, "Count", "grow", &mut self.soft_grow_count);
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

fn draw_count_row(ui: &Ui, label: &str, id: &str, value: &mut u32) {
    ui.text(label);
    ui.same_line_with_spacing(0.0, 8.0);
    let dec = format!("-##ff-soft-{id}-dec");
    if widget_abi::button(ui, &dec, [22.0, 20.0]) && *value > 1 {
        *value -= 1;
    }
    ui.same_line_with_spacing(0.0, 6.0);
    ui.text(value.to_string());
    ui.same_line_with_spacing(0.0, 6.0);
    let inc = format!("+##ff-soft-{id}-inc");
    if widget_abi::button(ui, &inc, [22.0, 20.0]) && *value < 32 {
        *value += 1;
    }
}

fn pill_button(ui: &Ui, label: &str, active: bool, size: [f32; 2]) -> bool {
    let color = active
        .then(|| ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive)));
    let clicked = widget_abi::button(ui, label, size);
    drop(color);
    clicked
}
