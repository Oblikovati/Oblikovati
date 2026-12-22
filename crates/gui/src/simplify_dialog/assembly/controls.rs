// SPDX-License-Identifier: GPL-2.0-only
//! Section controls and footer for the Assembly Simplify Properties panel.
use super::AssemblySimplifyDialogState;
use super::types::{AssemblySimplifyPreset, GuiAssemblySimplifySummary};
use crate::simplify_dialog::format_mm;
use crate::simplify_dialog::types::GuiSimplifyAction;
use crate::widget_abi;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::simplify::{
    SimplifyEnvelopeMode, SimplifyEnvelopeType, SimplifyRemovalMode,
};

const LABEL_COL_WIDTH: f32 = 104.0;
const OUTPUT_TYPES: [&str; 3] = ["New Part File", "Substitute", "Revit Model (RVT)"];
const BOM_STRUCTURES: [&str; 5] = ["Normal", "Phantom", "Reference", "Purchased", "Inseparable"];
const OUTPUT_STYLES: [&str; 2] = [
    "Maintain each solid as a solid body",
    "Single solid body merging out seams",
];

impl AssemblySimplifyDialogState {
    pub(super) fn draw_preset_combo(&mut self, ui: &Ui) {
        row_label(ui, "Preset");
        ui.set_next_item_width(-1.0);
        let preview = self.preset.label();
        if let Some(_combo) = ui.begin_combo("##asm-simplify-preset", preview) {
            for preset in AssemblySimplifyPreset::ALL {
                let chosen = ui
                    .selectable_config(preset.label())
                    .selected(self.preset == preset)
                    .build();
                crate::accessibility::record_list_item(ui, preset.label(), true);
                if chosen {
                    self.apply_preset(preset);
                }
            }
        } else {
            crate::accessibility::record_list_item(ui, preview, true);
        }
        crate::accessibility::record_list_item(ui, "Preset", true);
    }

    pub(super) fn draw_all_sections(
        &mut self,
        ui: &Ui,
        summary: &GuiAssemblySimplifySummary,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let avail_h = (ui.content_region_avail()[1] - 34.0).max(120.0);
        ui.child_window("##asm-simplify-scroll")
            .size([0.0, avail_h])
            .build(|| {
                if section_header(ui, "Input", &mut self.section_open[0]) {
                    self.draw_input_section(ui);
                }
                if section_header(ui, "Replace with Envelopes", &mut self.section_open[1]) {
                    self.draw_envelopes_section(ui, summary);
                }
                if section_header(ui, "Exclude Components", &mut self.section_open[2]) {
                    self.draw_exclude_section(ui, summary, actions);
                }
                if section_header(ui, "Remove Features", &mut self.section_open[3]) {
                    self.draw_remove_features_section(ui);
                }
                if section_header(ui, "Output", &mut self.section_open[4]) {
                    self.draw_output_section(ui);
                }
                if section_header(ui, "Advanced Properties", &mut self.section_open[5]) {
                    self.draw_advanced_section(ui);
                }
            });
    }

    fn draw_input_section(&mut self, ui: &Ui) {
        draw_static_combo(
            ui,
            "Model State",
            "##asm-simplify-ms",
            &mut self.model_state,
        );
        draw_static_combo(ui, "View", "##asm-simplify-view", &mut self.design_view);
        draw_static_combo(
            ui,
            "Position",
            "##asm-simplify-pos",
            &mut self.position_view,
        );
    }

    fn draw_envelopes_section(&mut self, ui: &Ui, summary: &GuiAssemblySimplifySummary) {
        row_label(ui, "Replace");
        let avail = ui.content_region_avail()[0];
        let btn_w = ((avail - 12.0) / 4.0).floor().max(38.0);
        let captions = ["None", "All", "Top", "Parts"];
        for (idx, mode) in SimplifyEnvelopeMode::ALL.into_iter().enumerate() {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let label = format!("{}##asm-simplify-env-{idx}", captions[idx]);
            let toggled =
                widget_abi::toggle_button(ui, &label, [btn_w, 22.0], self.envelope_mode == mode);
            crate::accessibility::record_button(ui, &label, true);
            if toggled {
                let was_envelope = self.envelope_mode != SimplifyEnvelopeMode::None;
                self.envelope_mode = mode;
                if mode == SimplifyEnvelopeMode::None && was_envelope {
                    self.set_all_feature_modes(SimplifyRemovalMode::None);
                }
            }
            if ui.is_item_hovered() {
                ui.tooltip_text(mode.label());
            }
        }
        if self.envelope_mode == SimplifyEnvelopeMode::None {
            return;
        }
        row_label(ui, "Type");
        ui.set_next_item_width(-1.0);
        let env_label = self.envelope_type.label();
        if let Some(_combo) = ui.begin_combo("##asm-simplify-env-type", env_label) {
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
        } else {
            crate::accessibility::record_list_item(ui, env_label, true);
        }
        crate::accessibility::record_list_item(ui, "Type", true);
        if self.envelope_mode == SimplifyEnvelopeMode::AllInOne {
            let [a, b, c] = summary.envelope_edges_cm.unwrap_or([0.0, 0.0, 0.0]);
            let vol = summary.envelope_volume_cm3.unwrap_or(0.0);
            draw_readonly_row(ui, "Edge A", &format_mm(a));
            draw_readonly_row(ui, "Edge B", &format_mm(b));
            draw_readonly_row(ui, "Edge C", &format_mm(c));
            draw_readonly_row(ui, "Volume", &format!("{:.1} mm^3", vol * 1000.0));
        }
    }

    fn draw_exclude_section(
        &mut self,
        ui: &Ui,
        summary: &GuiAssemblySimplifySummary,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if crate::accessibility::checkbox(
            ui,
            "Exclude parts by size",
            &mut self.exclude_by_size,
            true,
        ) && self.exclude_by_size
        {
            self.had_size_or_manual_exclusion = true;
        }
        if self.exclude_by_size {
            row_label(ui, "Max. Diagonal");
            ui.set_next_item_width(-1.0);
            ui.input_text("##asm-simplify-max-diagonal", &mut self.max_diagonal_text)
                .build();
            let diag_label = format!("Max. Diagonal: {}", self.max_diagonal_text);
            crate::accessibility::record_input(ui, &diag_label, true);
        }
        let total = summary.total();
        let excluded = summary.excluded_count(
            &self.excluded_occurrences,
            self.exclude_by_size,
            self.parsed_max_diagonal_cm(),
        );
        let empty_label = if self.envelope_mode == SimplifyEnvelopeMode::EachTopLevel {
            "Select Components"
        } else {
            "Select Parts"
        };
        let pill_text = if excluded == 0 {
            empty_label.to_string()
        } else {
            format!("{excluded} / {total} Parts")
        };
        row_label(ui, "Exclude");
        let avail = ui.content_region_avail()[0];
        let pill_label = format!("{pill_text}##asm-simplify-exclude-pill");
        let pill_clicked =
            widget_abi::toggle_button(ui, &pill_label, [avail, 22.0], self.manual_pick_active);
        crate::accessibility::record_button(ui, &pill_label, true);
        if pill_clicked {
            self.activate_manual_pick(actions);
        }
        row_label(ui, "");
        let half = ((ui.content_region_avail()[0] - 4.0) * 0.5).max(52.0);
        let left_clicked = widget_abi::toggle_button(
            ui,
            "Exclude Parts##asm-simplify-pick-left",
            [half, 22.0],
            self.manual_pick_active,
        );
        crate::accessibility::record_button(ui, "Exclude Parts", true);
        if left_clicked {
            self.activate_manual_pick(actions);
        }
        ui.same_line_with_spacing(0.0, 4.0);
        let right_clicked = widget_abi::toggle_button(
            ui,
            "All Occurrences##asm-simplify-pick-right",
            [half, 22.0],
            false,
        );
        crate::accessibility::record_button(ui, "All Occurrences", true);
        if right_clicked {
            self.manual_pick_active = false;
            actions.push(GuiShellAction::Simplify(
                GuiSimplifyAction::AssemblySetPickMode(false),
            ));
        }
    }

    fn activate_manual_pick(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.exclude_by_size = false;
        self.manual_pick_active = true;
        self.had_size_or_manual_exclusion = true;
        actions.push(GuiShellAction::Simplify(
            GuiSimplifyAction::AssemblySetPickMode(true),
        ));
    }

    fn draw_remove_features_section(&mut self, ui: &Ui) {
        if self.envelope_mode != SimplifyEnvelopeMode::None {
            return;
        }
        draw_removal_row(
            ui,
            "Hole",
            "Max. Diameter",
            "##asm-simplify-hole",
            &mut self.remove_holes_mode,
            &mut self.hole_max_text,
        );
        draw_removal_row(
            ui,
            "Fillet",
            "Max. Radius",
            "##asm-simplify-fillet",
            &mut self.remove_fillets_mode,
            &mut self.fillet_max_text,
        );
        draw_removal_row(
            ui,
            "Chamfer",
            "Max. Distance",
            "##asm-simplify-chamfer",
            &mut self.remove_chamfers_mode,
            &mut self.chamfer_max_text,
        );
        draw_removal_row(
            ui,
            "Pocket",
            "Max. Depth",
            "##asm-simplify-pocket",
            &mut self.remove_pockets_mode,
            &mut self.pocket_max_text,
        );
        draw_removal_row(
            ui,
            "Emboss",
            "Max. Height",
            "##asm-simplify-emboss",
            &mut self.remove_embosses_mode,
            &mut self.emboss_max_text,
        );
        draw_binary_removal_row(
            ui,
            "Tunnel",
            "##asm-simplify-tunnel",
            &mut self.remove_tunnels_mode,
        );
        let any_active = self.remove_holes_mode != SimplifyRemovalMode::None
            || self.remove_fillets_mode != SimplifyRemovalMode::None
            || self.remove_chamfers_mode != SimplifyRemovalMode::None
            || self.remove_pockets_mode != SimplifyRemovalMode::None
            || self.remove_embosses_mode != SimplifyRemovalMode::None
            || self.remove_tunnels_mode != SimplifyRemovalMode::None;
        let avail = ui.content_region_avail()[0];
        let half = ((avail - 6.0) * 0.5).max(60.0);
        let _ = crate::accessibility::button(
            ui,
            "Preserve feature selection##asm-preserve",
            [half, 22.0],
            true,
        );
        ui.same_line_with_spacing(0.0, 6.0);
        let _disabled = ui.begin_disabled(!any_active);
        let _ =
            crate::accessibility::button(ui, "Highlight##asm-highlight", [half, 22.0], any_active);
    }

    fn draw_output_section(&mut self, ui: &Ui) {
        draw_string_combo(
            ui,
            "Type",
            "##asm-simplify-out-type",
            &mut self.output_type,
            &OUTPUT_TYPES,
        );
        row_label(ui, "Template");
        ui.set_next_item_width(-1.0);
        ui.input_text("##asm-simplify-out-template", &mut self.output_template)
            .build();
        crate::accessibility::record_input(ui, "Template", true);
        row_label(ui, "Name");
        ui.set_next_item_width(-1.0);
        ui.input_text("##asm-simplify-out-name", &mut self.output_name)
            .build();
        crate::accessibility::record_input(ui, "Name", true);
        row_label(ui, "Location");
        ui.set_next_item_width(-1.0);
        ui.input_text("##asm-simplify-out-loc", &mut self.output_location)
            .build();
        crate::accessibility::record_input(ui, "Location", true);
        draw_string_combo(
            ui,
            "BOM Structure",
            "##asm-simplify-out-bom",
            &mut self.bom_structure,
            &BOM_STRUCTURES,
        );
        draw_string_combo(
            ui,
            "Style",
            "##asm-simplify-out-style",
            &mut self.output_style,
            &OUTPUT_STYLES,
        );
    }

    fn draw_advanced_section(&mut self, ui: &Ui) {
        crate::accessibility::checkbox(ui, "Break link", &mut self.break_link, true);
        crate::accessibility::checkbox(ui, "Suppress link", &mut self.suppress_link, true);
        crate::accessibility::checkbox(ui, "Rename", &mut self.rename, true);
        crate::accessibility::checkbox(
            ui,
            "Fill internal voids",
            &mut self.fill_internal_voids,
            true,
        );
        crate::accessibility::checkbox(
            ui,
            "Remove internal parts",
            &mut self.remove_internal_parts,
            true,
        );
        crate::accessibility::checkbox(
            ui,
            "Use color override from source component",
            &mut self.use_color_override,
            true,
        );
        let mut independent_bodies = false;
        let _disabled = ui.begin_disabled(true);
        crate::accessibility::checkbox(
            ui,
            "Make independent bodies on failed Boolean",
            &mut independent_bodies,
            false,
        );
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let commit_action = self.current_request(state).map(|request| {
            GuiShellAction::Simplify(GuiSimplifyAction::AssemblyCommit(Box::new(request)))
        });
        let can_commit = commit_action
            .as_ref()
            .is_some_and(|action| action.enabled(state));
        let half = ((ui.content_region_avail()[0] - 6.0) * 0.5).max(60.0);
        {
            let _disabled = ui.begin_disabled(!can_commit);
            if crate::accessibility::button(ui, "OK##asm-simplify-ok", [half, 24.0], can_commit)
                && let Some(action) = commit_action
            {
                if let GuiShellAction::Simplify(GuiSimplifyAction::AssemblyCommit(ref req)) = action
                {
                    self.submitted = Some((**req).clone());
                }
                actions.push(action);
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if crate::accessibility::button(ui, "Cancel##asm-simplify-cancel", [half, 24.0], true) {
            self.close(actions);
        }
    }
}

fn section_header(ui: &Ui, title: &str, open: &mut bool) -> bool {
    let prefix = if *open { "v " } else { "> " };
    let label = format!("{prefix}{title}##asm-section-{title}");
    if crate::accessibility::button(ui, &label, [ui.content_region_avail()[0], 22.0], true) {
        *open = !*open;
    }
    *open
}

fn row_label(ui: &Ui, label: &str) {
    ui.align_text_to_frame_padding();
    ui.text(label);
    ui.same_line_with_pos(LABEL_COL_WIDTH);
}

fn draw_readonly_row(ui: &Ui, label: &str, value: &str) {
    row_label(ui, label);
    ui.text(value);
    crate::accessibility::record_list_item(ui, &format!("{label}: {value}"), true);
}

fn draw_static_combo(ui: &Ui, label: &str, id: &str, current: &mut String) {
    draw_string_combo(ui, label, id, current, &["Primary"]);
}

fn draw_string_combo(ui: &Ui, label: &str, id: &str, current: &mut String, options: &[&str]) {
    row_label(ui, label);
    ui.set_next_item_width(-1.0);
    let preview = current.clone();
    if let Some(_combo) = ui.begin_combo(id, preview.as_str()) {
        for &option in options {
            let chosen = ui
                .selectable_config(option)
                .selected(current == option)
                .build();
            crate::accessibility::record_list_item(ui, option, true);
            if chosen {
                *current = option.to_string();
            }
        }
    } else {
        crate::accessibility::record_list_item(ui, &preview, true);
    }
    crate::accessibility::record_list_item(ui, label, true);
}

fn draw_removal_row(
    ui: &Ui,
    label: &str,
    range_label: &str,
    id: &str,
    mode: &mut SimplifyRemovalMode,
    text: &mut String,
) {
    let _ = super::super::controls::draw_removal_row(ui, label, range_label, id, mode, text);
}

fn draw_binary_removal_row(ui: &Ui, label: &str, id: &str, mode: &mut SimplifyRemovalMode) {
    let _ = super::super::controls::draw_binary_removal_row(ui, label, id, mode);
}
