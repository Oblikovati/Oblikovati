// SPDX-License-Identifier: GPL-2.0-only
//! File Names stage UI for Copy Components: naming rules, table, and output options.
use super::types::{GuiCopyComponentsAction, GuiCopyComponentsState};
use crate::GuiShellAction;
use crate::declarative::view_models::GuiCopyComponentStatus as CopyComponentStatus;
use imgui::Ui;

#[derive(Default)]
pub(super) struct FileNameBuffers {
    pub(super) file_name_rule: String,
    pub(super) display_name_rule: String,
    pub(super) synced_file_rule: String,
    pub(super) synced_display_rule: String,
}

impl FileNameBuffers {
    pub(super) fn sync(&mut self, copy_state: &GuiCopyComponentsState) {
        if self.synced_file_rule != copy_state.file_name_rule {
            self.file_name_rule.clone_from(&copy_state.file_name_rule);
            self.synced_file_rule.clone_from(&copy_state.file_name_rule);
        }
        if self.synced_display_rule != copy_state.display_name_rule {
            self.display_name_rule
                .clone_from(&copy_state.display_name_rule);
            self.synced_display_rule
                .clone_from(&copy_state.display_name_rule);
        }
    }
}

pub(super) fn draw(
    ui: &Ui,
    copy_state: &GuiCopyComponentsState,
    buffers: &mut FileNameBuffers,
    actions: &mut Vec<GuiShellAction>,
) {
    buffers.sync(copy_state);
    ui.text("Copy Components: File Names");
    record_static(ui, "Copy Components: File Names");
    ui.separator();
    draw_rule_controls(ui, copy_state, buffers, actions);
    ui.separator();
    draw_table(ui, copy_state);
    ui.separator();
    draw_footer(ui, actions);
}

fn draw_rule_controls(
    ui: &Ui,
    copy_state: &GuiCopyComponentsState,
    buffers: &mut FileNameBuffers,
    actions: &mut Vec<GuiShellAction>,
) {
    let file_enter = ui
        .input_text("File Name", &mut buffers.file_name_rule)
        .enter_returns_true(true)
        .build();
    crate::accessibility::record_input(ui, "File Name", true);
    if file_enter || ui.is_item_deactivated_after_edit() {
        buffers.synced_file_rule.clone_from(&buffers.file_name_rule);
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetFileNameRule(buffers.file_name_rule.clone()),
        ));
    }

    let display_enter = ui
        .input_text("Display Name", &mut buffers.display_name_rule)
        .enter_returns_true(true)
        .build();
    crate::accessibility::record_input(ui, "Display Name", true);
    if display_enter || ui.is_item_deactivated_after_edit() {
        buffers
            .synced_display_rule
            .clone_from(&buffers.display_name_rule);
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetDisplayNameRule(buffers.display_name_rule.clone()),
        ));
    }

    let mut increment = copy_state.increment_checked && copy_state.increment_enabled;
    let inc_disabled = ui.begin_disabled(!copy_state.increment_enabled);
    let _ = crate::accessibility::checkbox(
        ui,
        "Increment",
        &mut increment,
        copy_state.increment_enabled,
    );
    drop(inc_disabled);

    let mut create_asm = copy_state.create_new_assembly;
    if crate::accessibility::checkbox(ui, "Create New Assembly", &mut create_asm, true) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::SetCreateNewAssembly(create_asm),
        ));
    }
}

fn draw_table(ui: &Ui, copy_state: &GuiCopyComponentsState) {
    let header = "Display Name | New File Name | File Location | Status";
    ui.text(header);
    record_static(ui, header);
    ui.separator();
    let asm_line = if copy_state.create_new_assembly {
        format!(
            "{} | {}.oad | Source Path | New File",
            copy_state.proposed_assembly_name, copy_state.proposed_assembly_name
        )
    } else {
        format!(
            "{} | {} | Source Path | Existing",
            copy_state.assembly_name, copy_state.assembly_name
        )
    };
    ui.text(&asm_line);
    record_static(ui, &asm_line);
    for row in copy_state
        .rows
        .iter()
        .filter(|row| row.status == CopyComponentStatus::Copy)
    {
        let line = format!(
            "{} | {}.opd | Source Path | New File",
            row.display_name, row.output_base_name
        );
        ui.text(&line);
        record_static(ui, &line);
    }
}

fn record_static(ui: &Ui, text: &str) {
    crate::accessibility::record_list_item(ui, text, true);
}

fn draw_footer(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    if crate::accessibility::button(ui, "Return to Selection", [150., 0.], true) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::ReturnToSelection,
        ));
    }
    ui.same_line();
    if crate::accessibility::button(ui, "OK", [80., 0.], true) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::AcceptFileNames,
        ));
    }
    ui.same_line();
    if crate::accessibility::button(ui, "Cancel", [80., 0.], true) {
        actions.push(GuiShellAction::CopyComponents(
            GuiCopyComponentsAction::Cancel,
        ));
    }
}
