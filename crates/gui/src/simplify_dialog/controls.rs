// SPDX-License-Identifier: GPL-2.0-only
//! Controls for Part Simplify: Presets, Bodies, Envelopes, Remove Features, and Advanced Properties (#3918).
use super::SimplifyDialog;
use super::types::{
    GuiSimplifyAction, GuiSimplifyBodySummary, GuiSimplifyPickMode, GuiSimplifyPreview,
};
use crate::declarative::view_models::feature::{
    SimplifyBodyMode, SimplifyEnvelopeMode, SimplifyEnvelopeType, SimplifyPreset,
    SimplifyRemovalMode,
};
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const LABEL_COL_WIDTH: f32 = 104.0;

impl SimplifyDialog {
    pub(super) fn draw_preset_section(&mut self, ui: &Ui) {
        row_label(ui, "Preset");
        ui.set_next_item_width(-1.0);
        if let Some(_combo) = ui.begin_combo("##simplify-preset", self.preset.label()) {
            for preset in SimplifyPreset::ALL {
                let chosen = ui
                    .selectable_config(preset.label())
                    .selected(self.preset == preset)
                    .build();
                crate::accessibility::record_list_item(ui, preset.label(), true);
                if chosen {
                    self.apply_preset(preset);
                }
            }
        }
        crate::accessibility::record_list_item(ui, "Preset", true);
    }

    pub(super) fn draw_bodies_section(
        &mut self,
        ui: &Ui,
        summary: &GuiSimplifyBodySummary,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let total = summary.total();
        let excluded = summary.excluded_count(
            self.body_mode,
            &self.selected_bodies,
            self.exclude_by_size,
            self.parsed_max_diagonal_cm(),
        );
        let included = total.saturating_sub(excluded);
        let pill_text = match self.body_mode {
            SimplifyBodyMode::Exclude => {
                if excluded == 0 {
                    "Select Bodies".to_string()
                } else {
                    format!("{excluded} / {total} Bodies")
                }
            }
            SimplifyBodyMode::Include => format!("{included} / {total} Bodies"),
        };
        row_label(ui, self.body_mode.label());
        let avail = ui.content_region_avail()[0];
        let has_manual = !self.selected_bodies.is_empty();
        let clear_w = if has_manual { 24.0 } else { 0.0 };
        let toggle_w = 28.0;
        let pill_w = (avail - toggle_w - clear_w - if has_manual { 8.0 } else { 4.0 }).max(70.0);
        let pill_label = format!("{pill_text}##simplify-body-selector");
        if selector_pill(
            ui,
            &pill_label,
            excluded > 0 || self.body_mode == SimplifyBodyMode::Include,
            self.pick_mode == GuiSimplifyPickMode::Bodies,
            [pill_w, 22.0],
        ) {
            self.pick_mode = GuiSimplifyPickMode::Bodies;
            actions.push(GuiShellAction::Simplify(GuiSimplifyAction::SetPickMode(
                GuiSimplifyPickMode::Bodies,
            )));
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if crate::accessibility::button(ui, "<->##simplify-body-mode", [toggle_w, 22.0], true) {
            self.body_mode = match self.body_mode {
                SimplifyBodyMode::Exclude => SimplifyBodyMode::Include,
                SimplifyBodyMode::Include => SimplifyBodyMode::Exclude,
            };
        }
        if ui.is_item_hovered() {
            ui.tooltip_text("Switch Exclude / Include");
        }
        if has_manual {
            ui.same_line_with_spacing(0.0, 4.0);
            if crate::accessibility::button(ui, "X##simplify-body-clear", [clear_w, 22.0], true) {
                self.selected_bodies.clear();
            }
        }
        if crate::accessibility::checkbox(
            ui,
            "Exclude Bodies by size",
            &mut self.exclude_by_size,
            true,
        ) {
            self.preset = SimplifyPreset::Custom;
        }
        if self.exclude_by_size {
            row_label(ui, "Max. Diagonal");
            ui.set_next_item_width(-1.0);
            let edited = ui
                .input_text("##simplify-max-diagonal", &mut self.max_diagonal_text)
                .build();
            crate::accessibility::record_input(ui, "Max. Diagonal", true);
            if edited {
                self.preset = SimplifyPreset::Custom;
            }
        }
    }

    pub(super) fn draw_envelopes_section(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Replace with Envelopes");
        let avail = ui.content_region_avail()[0];
        let btn_w = ((avail - 12.0) / 4.0).floor().max(44.0);
        let captions = ["None", "All", "Each", "Selected"];
        for (idx, mode) in SimplifyEnvelopeMode::ALL.into_iter().enumerate() {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##simplify-env-mode-{idx}", captions[idx]);
            if toggle_button(ui, &label, self.envelope_mode == mode, [btn_w, 22.0]) {
                self.envelope_mode = mode;
                self.preset = SimplifyPreset::Custom;
                if mode == SimplifyEnvelopeMode::SelectedBodies {
                    self.pick_mode = GuiSimplifyPickMode::Envelopes;
                    actions.push(GuiShellAction::Simplify(GuiSimplifyAction::SetPickMode(
                        GuiSimplifyPickMode::Envelopes,
                    )));
                }
            }
            if ui.is_item_hovered() {
                ui.tooltip_text(mode.label());
            }
        }
        if self.envelope_mode == SimplifyEnvelopeMode::None {
            return;
        }
        if self.envelope_mode == SimplifyEnvelopeMode::SelectedBodies {
            row_label(ui, "Envelopes");
            let row_avail = ui.content_region_avail()[0];
            let count = self.envelope_bodies.len();
            let caption = match count {
                0 => "Select Bodies".to_string(),
                1 => "1 Body".to_string(),
                n => format!("{n} Bodies"),
            };
            let has_env = count > 0;
            let clear_w = if has_env { 24.0 } else { 0.0 };
            let pill_w = (row_avail - clear_w - if has_env { 4.0 } else { 0.0 }).max(70.0);
            let pill_label = format!("{caption}##simplify-env-selector");
            if selector_pill(
                ui,
                &pill_label,
                has_env,
                self.pick_mode == GuiSimplifyPickMode::Envelopes,
                [pill_w, 22.0],
            ) {
                self.pick_mode = GuiSimplifyPickMode::Envelopes;
                actions.push(GuiShellAction::Simplify(GuiSimplifyAction::SetPickMode(
                    GuiSimplifyPickMode::Envelopes,
                )));
            }
            if has_env {
                ui.same_line_with_spacing(0.0, 4.0);
                if crate::accessibility::button(ui, "X##simplify-env-clear", [clear_w, 22.0], true)
                {
                    self.envelope_bodies.clear();
                    self.pick_mode = GuiSimplifyPickMode::Envelopes;
                    actions.push(GuiShellAction::Simplify(GuiSimplifyAction::SetPickMode(
                        GuiSimplifyPickMode::Envelopes,
                    )));
                }
            }
        }
        row_label(ui, "Envelope Type");
        ui.set_next_item_width(-1.0);
        if let Some(_combo) = ui.begin_combo("##simplify-env-type", self.envelope_type.label()) {
            for kind in SimplifyEnvelopeType::ALL {
                let chosen = ui
                    .selectable_config(kind.label())
                    .selected(self.envelope_type == kind)
                    .build();
                crate::accessibility::record_list_item(ui, kind.label(), true);
                if chosen {
                    self.envelope_type = kind;
                }
            }
        }
        crate::accessibility::record_list_item(ui, "Envelope Type", true);
    }

    pub(super) fn draw_features_section(&mut self, ui: &Ui) {
        ui.text("Remove Features");
        let changed = draw_removal_row(
            ui,
            "Hole",
            "Max. Diameter",
            "##simplify-hole",
            &mut self.remove_holes_mode,
            &mut self.hole_max_text,
        ) | draw_removal_row(
            ui,
            "Fillet",
            "Max. Radius",
            "##simplify-fillet",
            &mut self.remove_fillets_mode,
            &mut self.fillet_max_text,
        ) | draw_removal_row(
            ui,
            "Chamfer",
            "Max. Distance",
            "##simplify-chamfer",
            &mut self.remove_chamfers_mode,
            &mut self.chamfer_max_text,
        ) | draw_removal_row(
            ui,
            "Pocket",
            "Max. Depth",
            "##simplify-pocket",
            &mut self.remove_pockets_mode,
            &mut self.pocket_max_text,
        ) | draw_removal_row(
            ui,
            "Emboss",
            "Max. Height",
            "##simplify-emboss",
            &mut self.remove_embosses_mode,
            &mut self.emboss_max_text,
        ) | draw_binary_removal_row(
            ui,
            "Tunnel",
            "##simplify-tunnel",
            &mut self.remove_tunnels_mode,
        );
        if changed {
            self.preset = SimplifyPreset::Custom;
        }
    }

    pub(super) fn draw_advanced_section(&mut self, ui: &Ui) {
        ui.text("Advanced Properties");
        if crate::accessibility::checkbox(
            ui,
            "Fill internal voids",
            &mut self.fill_internal_voids,
            true,
        ) {
            self.preset = SimplifyPreset::Custom;
        }
        if crate::accessibility::checkbox(
            ui,
            "Remove internal bodies",
            &mut self.remove_internal_bodies,
            true,
        ) {
            self.preset = SimplifyPreset::Custom;
        }
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(preview) = state.simplify_preview.as_ref()
            && let GuiSimplifyPreview::Failed(cause) = &preview.result
        {
            let _color =
                ui.push_style_color(imgui::StyleColor::Text, crate::theme::error_accent(ui));
            ui.text_wrapped(cause);
        }
        let commit_action = self
            .current_request(state)
            .map(|request| GuiShellAction::Simplify(GuiSimplifyAction::Commit(Box::new(request))));
        let can_commit = commit_action
            .as_ref()
            .is_some_and(|action| action.enabled(state));
        let half = ((ui.content_region_avail()[0] - 6.0) * 0.5).max(60.0);
        {
            let _disabled = ui.begin_disabled(!can_commit);
            if crate::accessibility::button(ui, "OK##simplify-ok", [half, 24.0], can_commit)
                && let Some(action) = commit_action
            {
                if let GuiShellAction::Simplify(GuiSimplifyAction::Commit(ref request)) = action {
                    self.submitted = Some((**request).clone());
                }
                actions.push(action);
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if crate::accessibility::button(ui, "Cancel##simplify-cancel", [half, 24.0], true) {
            self.close(actions);
        }
    }
}

fn row_label(ui: &Ui, label: &str) {
    ui.align_text_to_frame_padding();
    ui.text(label);
    ui.same_line_with_pos(LABEL_COL_WIDTH);
}

fn draw_mode_combo(
    ui: &Ui,
    label: &str,
    id: &str,
    mode: &mut SimplifyRemovalMode,
    options: &[SimplifyRemovalMode],
) -> bool {
    let mut changed = false;
    row_label(ui, label);
    ui.set_next_item_width(-1.0);
    let preview = mode.label();
    if let Some(_combo) = ui.begin_combo(id, preview) {
        for &option in options {
            let chosen = ui
                .selectable_config(option.label())
                .selected(*mode == option)
                .build();
            crate::accessibility::record_list_item(ui, option.label(), true);
            if chosen {
                *mode = option;
                changed = true;
            }
        }
    } else {
        crate::accessibility::record_list_item(ui, preview, true);
    }
    crate::accessibility::record_list_item(ui, label, true);
    changed
}

pub(super) fn draw_removal_row(
    ui: &Ui,
    label: &str,
    range_label: &str,
    id: &str,
    mode: &mut SimplifyRemovalMode,
    text: &mut String,
) -> bool {
    let mut changed = draw_mode_combo(ui, label, id, mode, &SimplifyRemovalMode::ALL);
    if *mode == SimplifyRemovalMode::Range {
        row_label(ui, range_label);
        ui.set_next_item_width(-1.0);
        let range_id = format!("{id}-range");
        if ui.input_text(&range_id, text).build() {
            changed = true;
        }
        crate::accessibility::record_input(ui, range_label, true);
    }
    changed
}

pub(super) fn draw_binary_removal_row(
    ui: &Ui,
    label: &str,
    id: &str,
    mode: &mut SimplifyRemovalMode,
) -> bool {
    draw_mode_combo(ui, label, id, mode, &SimplifyRemovalMode::BINARY)
}

fn selector_pill(ui: &Ui, label: &str, filled: bool, active: bool, size: [f32; 2]) -> bool {
    let bg = if active {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else if filled {
        ui.style_color(imgui::StyleColor::ButtonHovered)
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _bg = ui.push_style_color(imgui::StyleColor::Button, bg);
    crate::accessibility::button(ui, label, size, true)
}

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let clicked = widget_abi::toggle_button(ui, label, size, selected);
    crate::accessibility::record_button(ui, label, true);
    clicked
}
