// SPDX-License-Identifier: GPL-2.0-only
//! ImGui controls for the Part Author Create/Edit iMate dialog (#3918).
use super::{
    GuiIMateAction, GuiIMateAssemblyType, GuiIMateCategory, GuiIMateMotionType, GuiIMatePreview,
    GuiIMateSolution, IMateDialog,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

const PICK_TEAL: [f32; 4] = [0.18, 0.56, 0.62, 1.0];
const INACTIVE_PILL: [f32; 4] = [0.24, 0.27, 0.32, 1.0];
const ACTIVE_BTN_BG: [f32; 4] = [0.24, 0.34, 0.72, 1.0];

/// Format an authored offset expression (e.g. `"2 mm"`) as a 3-decimal limit string (`"2.000 mm"`).
pub(super) fn format_limit_from_offset(offset: &str) -> String {
    let trimmed = offset.trim();
    if trimmed.is_empty() {
        return "0.000 mm".to_owned();
    }
    let mut parts = trimmed.split_whitespace();
    let Some(first) = parts.next() else {
        return "0.000 mm".to_owned();
    };
    let unit = parts.next().unwrap_or("mm");
    if let Ok(value) = first.parse::<f64>()
        && value.is_finite()
    {
        return format!("{value:.3} {unit}");
    }
    trimmed.to_owned()
}

fn toggle_button(ui: &Ui, label: &str, active: bool) -> bool {
    let _color = active.then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BTN_BG));
    ui.button(label)
}

impl IMateDialog {
    pub(super) fn draw_category_tabs(&mut self, ui: &Ui) {
        if toggle_button(
            ui,
            "Assembly##imate-tab-assembly",
            self.category == GuiIMateCategory::Assembly,
        ) {
            self.category = GuiIMateCategory::Assembly;
            self.solution = GuiIMateSolution::default_for_assembly(self.assembly_type);
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if toggle_button(
            ui,
            "Motion##imate-tab-motion",
            self.category == GuiIMateCategory::Motion,
        ) {
            self.category = GuiIMateCategory::Motion;
            self.solution = GuiIMateSolution::default_for_motion();
        }
    }

    pub(super) fn draw_type_and_selection(&mut self, ui: &Ui) {
        ui.text("Type");
        ui.same_line_with_spacing(0.0, 8.0);
        match self.category {
            GuiIMateCategory::Assembly => {
                for (idx, kind) in GuiIMateAssemblyType::ALL.into_iter().enumerate() {
                    if idx > 0 {
                        ui.same_line_with_spacing(0.0, 4.0);
                    }
                    let label = format!("{}##imate-asm-type-{idx}", kind.label());
                    if toggle_button(ui, &label, self.assembly_type == kind) {
                        self.select_assembly_type(kind);
                    }
                }
            }
            GuiIMateCategory::Motion => {
                for (idx, kind) in GuiIMateMotionType::ALL.into_iter().enumerate() {
                    if idx > 0 {
                        ui.same_line_with_spacing(0.0, 4.0);
                    }
                    let label = format!("{}##imate-motion-type-{idx}", kind.label());
                    if toggle_button(ui, &label, self.motion_type == kind) {
                        self.motion_type = kind;
                        self.solution = GuiIMateSolution::default_for_motion();
                    }
                }
            }
        }
        ui.text("Selections");
        ui.same_line_with_spacing(0.0, 8.0);
        let has_entity = self.entity.is_some();
        let pill = if has_entity {
            "1 Entity"
        } else {
            "Select Geometry"
        };
        let bg = if !has_entity || self.selection_requested {
            PICK_TEAL
        } else {
            INACTIVE_PILL
        };
        let _color = ui.push_style_color(StyleColor::Button, bg);
        if ui.button(format!("{pill}##imate-selection")) {
            self.selection_requested = true;
        }
        drop(_color);
        if has_entity {
            ui.same_line_with_spacing(0.0, 6.0);
            if ui.button("x##imate-selection-clear") {
                self.entity = None;
                self.body = None;
                self.selection_requested = true;
            }
        }
        if self.selection_requested && !has_entity {
            ui.text_disabled("Select a valid geometry reference.");
        }
    }

    fn select_assembly_type(&mut self, kind: GuiIMateAssemblyType) {
        if self.assembly_type == kind {
            return;
        }
        self.assembly_type = kind;
        self.solution = GuiIMateSolution::default_for_assembly(kind);
        if kind.requires_reselection() {
            self.entity = None;
            self.body = None;
            self.selection_requested = true;
        }
    }

    pub(super) fn draw_value_and_solution(&mut self, ui: &Ui) {
        match self.category {
            GuiIMateCategory::Assembly => match self.assembly_type {
                GuiIMateAssemblyType::Angle => {
                    ui.text("Angle");
                    ui.same_line_with_spacing(0.0, 8.0);
                    ui.set_next_item_width(-1.0);
                    let _ = ui.input_text("##imate-angle", &mut self.angle).build();
                }
                GuiIMateAssemblyType::Mate
                | GuiIMateAssemblyType::Tangent
                | GuiIMateAssemblyType::Insert => {
                    ui.text("Offset");
                    ui.same_line_with_spacing(0.0, 8.0);
                    ui.set_next_item_width(-1.0);
                    let _ = ui.input_text("##imate-offset", &mut self.offset).build();
                }
            },
            GuiIMateCategory::Motion => {
                ui.text("Ratio");
                ui.same_line_with_spacing(0.0, 8.0);
                ui.set_next_item_width(-1.0);
                let _ = ui.input_text("##imate-ratio", &mut self.ratio).build();
            }
        }

        ui.text("Solution");
        ui.same_line_with_spacing(0.0, 8.0);
        let solutions = match self.category {
            GuiIMateCategory::Assembly => GuiIMateSolution::for_assembly(self.assembly_type),
            GuiIMateCategory::Motion => GuiIMateSolution::for_motion(),
        };
        for (idx, choice) in solutions.iter().copied().enumerate() {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##imate-solution-{idx}", choice.label());
            if toggle_button(ui, &label, self.solution == choice) {
                self.solution = choice;
            }
        }

        ui.checkbox("Suppress##imate-suppress", &mut self.suppressed);
    }

    pub(super) fn draw_extended_options(&mut self, ui: &Ui) {
        let expand_label = if self.expanded {
            "<< Less##imate-expand"
        } else {
            ">> More##imate-expand"
        };
        if ui.button(expand_label) {
            self.expanded = !self.expanded;
        }
        if !self.expanded {
            return;
        }
        ui.separator();
        ui.text("Name");
        ui.same_line_with_spacing(0.0, 8.0);
        ui.set_next_item_width(-1.0);
        let _ = ui.input_text("##imate-name", &mut self.name).build();

        ui.separator();
        crate::theme::property_label(ui, "Limits");
        let prev_max = self.max_limit_enabled;
        ui.checkbox("Maximum##imate-max-check", &mut self.max_limit_enabled);
        if self.max_limit_enabled && !prev_max {
            self.max_limit = format_limit_from_offset(&self.offset);
        }
        ui.same_line_with_spacing(0.0, 8.0);
        {
            let _disabled = ui.begin_disabled(!self.max_limit_enabled);
            ui.set_next_item_width(-1.0);
            let _ = ui
                .input_text("##imate-max-value", &mut self.max_limit)
                .build();
        }
        let prev_min = self.min_limit_enabled;
        ui.checkbox("Minimum##imate-min-check", &mut self.min_limit_enabled);
        if self.min_limit_enabled && !prev_min {
            self.min_limit = format_limit_from_offset(&self.offset);
        }
        ui.same_line_with_spacing(0.0, 8.0);
        {
            let _disabled = ui.begin_disabled(!self.min_limit_enabled);
            ui.set_next_item_width(-1.0);
            let _ = ui
                .input_text("##imate-min-value", &mut self.min_limit)
                .build();
        }

        ui.separator();
        self.draw_matching_list(ui);
    }

    fn draw_matching_list(&mut self, ui: &Ui) {
        let header = if self.matching_list_open {
            "v Matching List##imate-match-toggle"
        } else {
            "> Matching List##imate-match-toggle"
        };
        if toggle_button(ui, header, self.matching_list_open) {
            self.matching_list_open = !self.matching_list_open;
        }
        if !self.matching_list_open {
            return;
        }
        if ui.button("Add##imate-match-add") {
            self.adding_match = true;
            self.focus_match_input = true;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        let can_move_up = self.selected_match.is_some_and(|i| i > 0);
        {
            let _d = ui.begin_disabled(!can_move_up);
            if ui.button("Move Up##imate-match-up")
                && let Some(idx) = self.selected_match
                && idx > 0
            {
                self.matching_list.swap(idx, idx - 1);
                self.selected_match = Some(idx - 1);
            }
        }
        ui.same_line_with_spacing(0.0, 4.0);
        let can_move_down = self
            .selected_match
            .is_some_and(|i| i + 1 < self.matching_list.len());
        {
            let _d = ui.begin_disabled(!can_move_down);
            if ui.button("Move Down##imate-match-down")
                && let Some(idx) = self.selected_match
                && idx + 1 < self.matching_list.len()
            {
                self.matching_list.swap(idx, idx + 1);
                self.selected_match = Some(idx + 1);
            }
        }
        ui.same_line_with_spacing(0.0, 4.0);
        {
            let _d = ui.begin_disabled(self.selected_match.is_none());
            if ui.button("Remove##imate-match-remove")
                && let Some(idx) = self.selected_match
                && idx < self.matching_list.len()
            {
                self.matching_list.remove(idx);
                self.selected_match = None;
            }
        }
        if self.adding_match {
            if self.focus_match_input {
                ui.set_keyboard_focus_here();
                self.focus_match_input = false;
            }
            ui.set_next_item_width(-1.0);
            let committed = ui
                .input_text("##imate-match-input", &mut self.pending_match_name)
                .enter_returns_true(true)
                .build();
            if committed {
                self.commit_pending_match();
            }
        }
        if self.matching_list.is_empty() {
            ui.text_disabled("(empty)");
        } else {
            for (idx, item) in self.matching_list.iter().enumerate() {
                let selected = self.selected_match == Some(idx);
                if ui
                    .selectable_config(format!("{item}##imate-match-row-{idx}"))
                    .selected(selected)
                    .build()
                {
                    self.selected_match = Some(idx);
                }
            }
        }
    }

    fn commit_pending_match(&mut self) {
        let name = self.pending_match_name.trim().to_owned();
        if !name.is_empty() && !self.matching_list.iter().any(|existing| existing == &name) {
            self.matching_list.push(name);
            self.selected_match = Some(self.matching_list.len() - 1);
        }
        self.pending_match_name.clear();
        self.adding_match = false;
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(preview) = &state.imate_preview
            && let GuiIMatePreview::Failed(message) = &preview.result
        {
            ui.text_colored([0.95, 0.35, 0.30, 1.0], message);
        }
        let commit_req = self.request(state);
        let can_commit = commit_req.as_ref().is_some_and(|req| {
            GuiShellAction::IMate(GuiIMateAction::Commit(Box::new(req.clone()))).enabled(state)
        });
        {
            let _disabled = ui.begin_disabled(!can_commit);
            if ui.button("OK##imate-ok")
                && let Some(req) = commit_req.clone()
            {
                self.submitted = Some(req.clone());
                self.keep_open_after_apply = false;
                actions.push(GuiShellAction::IMate(GuiIMateAction::Commit(Box::new(req))));
            }
            ui.same_line_with_spacing(0.0, 6.0);
            if ui.button("Apply##imate-apply")
                && let Some(req) = commit_req
            {
                self.submitted = Some(req.clone());
                self.keep_open_after_apply = true;
                actions.push(GuiShellAction::IMate(GuiIMateAction::Commit(Box::new(req))));
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if ui.button("Cancel##imate-cancel") {
            self.close(actions);
        }
    }
}
