// SPDX-License-Identifier: GPL-2.0-only
//! Status and File Names stage UI controls for Assembly Mirror Components.
use super::{AssemblyMirrorDialog, AssemblyMirrorRow};
use crate::declarative::view_models::assembly_dialogs::{
    DEFAULT_MIRROR_FILE_NAME_RULE, GuiAssemblyMirrorPlane as AssemblyMirrorPlane,
    GuiAssemblyMirrorStatus as AssemblyMirrorStatus,
};
use crate::{GuiAssemblyMirrorAction, GuiAssemblyMirrorStage, GuiCommandState, GuiShellAction};
use imgui::{Condition, StyleColor, Ui};

const TOKEN_POPUP: &str = "##asm-mirror-token-menu";
const GREEN_MARKER: [f32; 4] = [0.18, 0.72, 0.30, 1.0];
const YELLOW_MARKER: [f32; 4] = [0.92, 0.76, 0.14, 1.0];
const RED_MARKER: [f32; 4] = [0.88, 0.24, 0.22, 1.0];
const WARNING_COLOR: [f32; 4] = [0.95, 0.65, 0.15, 1.0];

impl AssemblyMirrorDialog {
    pub(super) fn draw_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.stage {
            GuiAssemblyMirrorStage::Status => self.draw_status_stage(ui, state, actions),
            GuiAssemblyMirrorStage::FileNames => self.draw_file_names_stage(ui, state, actions),
        }
    }

    fn draw_status_stage(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.text("Status");
        ui.separator();
        self.draw_hierarchy(ui, state);
        ui.spacing();
        self.draw_status_controls(ui);
        ui.separator();
        self.draw_mirror_plane(ui, actions);
        ui.separator();
        crate::accessibility::checkbox(
            ui,
            "Mirror Relationships",
            &mut self.mirror_relationships,
            true,
        );
        crate::accessibility::checkbox(
            ui,
            "Ground New Components",
            &mut self.ground_new_components,
            true,
        );
        self.draw_additional_options(ui);
        ui.separator();
        self.draw_status_footer(ui, actions);
    }

    fn draw_hierarchy(&mut self, ui: &Ui, state: &GuiCommandState) {
        ui.text("Components");
        let root_name = self.assembly_display_name(state);
        let token = ui.tree_node_config(&root_name).default_open(true).push();
        crate::accessibility::record_tree_item(ui, &root_name, true);
        if let Some(_root) = token {
            if self.rows.is_empty() {
                ui.text_disabled("(select components in browser)");
                record_static(ui, "(select components in browser)");
            } else {
                for idx in 0..self.rows.len() {
                    self.draw_hierarchy_row(ui, idx);
                }
            }
        }
    }

    fn draw_hierarchy_row(&mut self, ui: &Ui, idx: usize) {
        let Some(row) = self.rows.get(idx) else {
            return;
        };
        let (marker, color) = status_marker(row.status);
        let selected = self.selected_row == Some(idx);
        ui.text_colored(color, marker);
        record_static(ui, marker);
        ui.same_line_with_spacing(0.0, 6.0);
        let label = format!("{}##asm-mirror-row-{idx}", row.occurrence_name);
        let clicked = ui.selectable_config(&label).selected(selected).build();
        crate::accessibility::record_tree_item(ui, &row.occurrence_name, true);
        if clicked {
            self.selected_row = Some(idx);
        }
    }

    fn draw_status_controls(&mut self, ui: &Ui) {
        let has_selection = self.selected_row.is_some_and(|idx| idx < self.rows.len());
        let active_status = self
            .selected_row
            .and_then(|idx| self.rows.get(idx))
            .map(|row| row.status);
        let _disabled = ui.begin_disabled(!has_selection);
        let btn_w = 84.0;
        for (idx, (label, status, color)) in [
            (
                "Mirror##asm-status-green",
                AssemblyMirrorStatus::Mirror,
                GREEN_MARKER,
            ),
            (
                "Reuse##asm-status-yellow",
                AssemblyMirrorStatus::Reuse,
                YELLOW_MARKER,
            ),
            (
                "Exclude##asm-status-red",
                AssemblyMirrorStatus::Exclude,
                RED_MARKER,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let is_current = active_status == Some(status);
            let _tint = is_current.then(|| ui.push_style_color(StyleColor::Button, color));
            if crate::accessibility::button(ui, label, [btn_w, 22.0], has_selection)
                && let Some(row_idx) = self.selected_row
                && let Some(row) = self.rows.get_mut(row_idx)
            {
                row.status = status;
            }
        }
    }

    fn draw_mirror_plane(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Mirror Plane");
        record_static(ui, "Mirror Plane");
        let plane_text = self
            .plane
            .map(AssemblyMirrorPlane::label)
            .unwrap_or("Select Mirror Plane");
        ui.text_disabled(plane_text);
        let btn_w = 92.0;
        for (idx, plane) in [
            AssemblyMirrorPlane::Yz,
            AssemblyMirrorPlane::Xz,
            AssemblyMirrorPlane::Xy,
        ]
        .into_iter()
        .enumerate()
        {
            if idx > 0 {
                ui.same_line_with_spacing(0.0, 4.0);
            }
            let selected = self.plane == Some(plane);
            let active_bg = ui.style_color(StyleColor::ButtonActive);
            let _tint = selected.then(|| ui.push_style_color(StyleColor::Button, active_bg));
            let label = format!("{}##asm-mirror-plane-{idx}", plane.label());
            if crate::accessibility::button(ui, &label, [btn_w, 22.0], true) {
                self.select_plane(plane, actions);
            }
        }
    }

    fn draw_additional_options(&mut self, ui: &Ui) {
        let toggle_label = if self.options_expanded {
            "Options <<##asm-mirror-more"
        } else {
            "Options >>##asm-mirror-more"
        };
        if crate::accessibility::button(ui, toggle_label, [100.0, 22.0], true) {
            self.options_expanded = !self.options_expanded;
        }
        if !self.options_expanded {
            return;
        }
        crate::accessibility::checkbox(
            ui,
            "Reuse Standard Content and Factory Parts",
            &mut self.reuse_standard_content,
            true,
        );
        ui.text("Preview");
        crate::accessibility::checkbox(ui, "Mirrored", &mut self.preview_mirrored, true);
        crate::accessibility::checkbox(ui, "Reused", &mut self.preview_reused, true);
        crate::accessibility::checkbox(
            ui,
            "Standard Content",
            &mut self.preview_standard_content,
            true,
        );
    }

    fn draw_status_footer(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let can_next = self.can_advance_to_file_names();
        {
            let _disabled = ui.begin_disabled(!can_next);
            if crate::accessibility::button(ui, "Next", [72.0, 24.0], can_next) && can_next {
                self.stage = GuiAssemblyMirrorStage::FileNames;
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if crate::accessibility::button(ui, "Cancel", [72.0, 24.0], true) {
            self.close(actions);
        }
    }

    fn draw_file_names_stage(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.text("File Names");
        record_static(ui, "File Names");
        ui.separator();
        crate::accessibility::checkbox(
            ui,
            "Create New Assembly",
            &mut self.create_new_assembly,
            true,
        );
        self.draw_file_name_rule(ui);
        ui.spacing();
        self.draw_file_names_table(ui, state);
        ui.separator();
        self.draw_file_names_footer(ui, state, actions);
    }

    fn draw_file_name_rule(&mut self, ui: &Ui) {
        ui.text("File Name");
        let empty_rule = self.file_name_rule.trim().is_empty();
        let avail = ui.content_region_avail()[0].max(160.0);
        let warn_w = if empty_rule { 22.0 } else { 0.0 };
        let token_w = 58.0;
        let input_w = (avail - warn_w - token_w - 8.0).max(80.0);
        ui.set_next_item_width(input_w);
        ui.input_text("##asm-mirror-file-name-rule", &mut self.file_name_rule)
            .build();
        crate::accessibility::record_input(ui, "File Name", true);
        if empty_rule {
            ui.same_line_with_spacing(0.0, 4.0);
            ui.text_colored(WARNING_COLOR, "!");
            record_static(ui, "!");
            if ui.is_item_hovered() {
                ui.tooltip_text("File Name rule is empty");
            }
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if crate::accessibility::button(ui, "Tokens##asm-mirror-tokens", [token_w, 22.0], true) {
            ui.open_popup(TOKEN_POPUP);
        }
        self.draw_token_menu(ui);
    }

    fn draw_token_menu(&mut self, ui: &Ui) {
        let Some(_popup) = ui.begin_popup(TOKEN_POPUP) else {
            return;
        };
        for (label, token) in [
            ("Assembly Name", "<Assembly Name>"),
            ("Year", "<Year>"),
            ("Month", "<Month>"),
            ("Day", "<Day>"),
            ("Project Name", "<Project Name>"),
            ("Source File Name", "<Source File Name>"),
            ("Unique Number", "<Unique Number>"),
        ] {
            if crate::accessibility::menu_item(ui, label) {
                self.file_name_rule.push_str(token);
            }
        }
        ui.separator();
        if crate::accessibility::menu_item(ui, "Reset") {
            self.file_name_rule = DEFAULT_MIRROR_FILE_NAME_RULE.to_owned();
        }
    }

    fn draw_file_names_table(&self, ui: &Ui, state: &GuiCommandState) {
        let entries = self.build_file_name_entries(state);
        let flags = imgui::TableFlags::BORDERS
            | imgui::TableFlags::ROW_BG
            | imgui::TableFlags::SIZING_FIXED_FIT;
        if let Some(_table) =
            ui.begin_table_with_sizing("##asm-mirror-table", 4, flags, [515.0, 140.0], 0.0)
        {
            ui.table_setup_column_with(imgui::TableColumnSetup {
                name: "Source Name",
                flags: imgui::TableColumnFlags::WIDTH_FIXED,
                init_width_or_weight: 140.0,
                user_id: ui.new_id_int(0),
            });
            ui.table_setup_column_with(imgui::TableColumnSetup {
                name: "Output Name",
                flags: imgui::TableColumnFlags::WIDTH_FIXED,
                init_width_or_weight: 175.0,
                user_id: ui.new_id_int(1),
            });
            ui.table_setup_column_with(imgui::TableColumnSetup {
                name: "Location",
                flags: imgui::TableColumnFlags::WIDTH_FIXED,
                init_width_or_weight: 85.0,
                user_id: ui.new_id_int(2),
            });
            ui.table_setup_column_with(imgui::TableColumnSetup {
                name: "Status",
                flags: imgui::TableColumnFlags::WIDTH_FIXED,
                init_width_or_weight: 80.0,
                user_id: ui.new_id_int(3),
            });
            ui.table_next_row_with_flags(imgui::TableRowFlags::HEADERS);
            for header in ["Source Name", "Output Name", "Location", "Status"] {
                ui.table_next_column();
                ui.table_header(header);
                record_static(ui, header);
            }
            for entry in &entries {
                ui.table_next_row();
                ui.table_next_column();
                ui.text(&entry.source_name);
                record_static(ui, &entry.source_name);
                ui.table_next_column();
                ui.text(&entry.output_name);
                record_static(ui, &entry.output_name);
                ui.table_next_column();
                ui.text(&entry.location);
                record_static(ui, &entry.location);
                ui.table_next_column();
                ui.text(&entry.status);
                record_static(ui, &entry.status);
            }
        }
    }

    fn draw_file_names_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if crate::accessibility::button(ui, "Return to Selection", [130.0, 24.0], true) {
            self.stage = GuiAssemblyMirrorStage::Status;
        }
        ui.same_line_with_spacing(0.0, 6.0);
        let can_ok = self.can_accept(state);
        {
            let _disabled = ui.begin_disabled(!can_ok);
            if crate::accessibility::button(ui, "OK", [64.0, 24.0], can_ok)
                && can_ok
                && let Some(request) = self.build_commit_request(state)
            {
                actions.push(GuiShellAction::AssemblyMirror(
                    GuiAssemblyMirrorAction::Commit(Box::new(request)),
                ));
                self.open = false;
                self.document = None;
            }
        }
        ui.same_line_with_spacing(0.0, 6.0);
        if crate::accessibility::button(ui, "Cancel", [64.0, 24.0], true) {
            self.close(actions);
        }
    }
}

pub(super) fn status_marker(status: AssemblyMirrorStatus) -> (&'static str, [f32; 4]) {
    match status {
        AssemblyMirrorStatus::Mirror => ("[M]", GREEN_MARKER),
        AssemblyMirrorStatus::Reuse => ("[R]", YELLOW_MARKER),
        AssemblyMirrorStatus::Exclude => ("[X]", RED_MARKER),
    }
}

pub(super) fn configure_initial_window(
    ui: &Ui,
    area: crate::application::document_creation::workspaces::WorkspaceArea,
) -> ([f32; 2], [f32; 2]) {
    let _ = ui;
    let size = [540.0, 560.0];
    let pos = [area.left + 8.0, area.top + 8.0];
    (pos, size)
}

fn record_static(ui: &Ui, text: &str) {
    crate::accessibility::record_list_item(ui, text, true);
}

#[allow(dead_code)]
fn _keep_condition_import(_: Condition, _: &AssemblyMirrorRow) {}
