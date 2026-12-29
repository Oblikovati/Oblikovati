// SPDX-License-Identifier: GPL-2.0-only
//! The Projects dialog, with the wizard for a new project and its folder browser (#4429).

mod folders;
#[cfg(test)]
mod tests;
mod wizard;

use super::modal_frame::ModalFrame;
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::{GuiFolders, NativeFolders};
use crate::{GuiCommandState, GuiProject};
use imgui::{Key, SelectableFlags, Ui};
use std::rc::Rc;
use wizard::ProjectWizard;

const PROJECTS_TITLE: &str = "Projects";

const GROUPS: [&str; 4] = [
    "Folder Options",
    "Options",
    "Appearance Libraries",
    "Material Libraries",
];

pub(crate) struct ProjectsDialog {
    folders: Rc<dyn GuiFolders>,
    requested: bool,
    open: bool,
    selected_index: usize,
    selected_group: Option<usize>,
    expanded: [bool; 4],
    wizard: Option<ProjectWizard>,
}

impl Default for ProjectsDialog {
    fn default() -> Self {
        Self::with_folders(Rc::new(NativeFolders))
    }
}

impl ProjectsDialog {
    pub(crate) fn with_folders(folders: Rc<dyn GuiFolders>) -> Self {
        Self {
            folders,
            requested: false,
            open: false,
            selected_index: 0,
            selected_group: None,
            expanded: [false; 4],
            wizard: None,
        }
    }

    pub(crate) fn request_open(&mut self) {
        self.requested = true;
        self.selected_index = 0;
        self.selected_group = None;
        self.expanded = [false; 4];
        self.wizard = None;
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.requested || self.wizard.as_ref().is_some_and(ProjectWizard::needs_frame)
    }

    /// Draw the Projects dialog and any child wizard/folder modals.
    /// Returns `true` on the frame the Projects dialog transitions from open to closed.
    pub(crate) fn draw(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        let is_new = std::mem::take(&mut self.requested);
        if is_new {
            self.open = true;
        }
        if !self.open {
            return false;
        }
        let frame = ModalFrame {
            title: PROJECTS_TITLE,
            size: [720., 460.],
            is_new,
        };
        let closed = frame.draw(ui, || {
            self.draw_dialog_body(ui, state);
            (!self.open).then_some(())
        });
        closed.is_some()
    }

    fn draw_dialog_body(&mut self, ui: &Ui, state: &GuiCommandState) {
        crate::accessibility::record_dialog(ui, PROJECTS_TITLE);
        self.draw_project_list(ui, state);
        ui.separator();
        self.draw_settings_tree(ui, state);
        ui.separator();
        self.draw_footer_buttons(ui, state);
        self.draw_wizard_modal(ui);
    }

    fn draw_project_list(&mut self, ui: &Ui, state: &GuiCommandState) {
        draw_active_project_banner(ui, state);
        draw_project_columns(ui);
        if state.projects.is_empty() {
            ui.plain_text("* Default");
        } else {
            self.selected_index = self.selected_index.min(state.projects.len() - 1);
            for (idx, proj) in state.projects.iter().enumerate() {
                self.draw_project_row(ui, idx, proj);
            }
        }
        self.draw_provisional_row(ui);
    }

    fn draw_project_row(&mut self, ui: &Ui, idx: usize, proj: &GuiProject) {
        let mark = if proj.active { "* " } else { "  " };
        let label = format!("{mark}{}##proj-row-{idx}", proj.name);
        if keep_open_selectable(ui, &label, self.selected_index == idx) {
            self.selected_index = idx;
        }
        crate::accessibility::record_last_item_checked(
            ui,
            crate::GuiAccessibleRole::ListItem,
            &proj.name,
            true,
            Some(proj.active),
        );
        ui.same_line_with_pos(220.);
        ui.plain_text(&proj.location);
    }

    fn draw_provisional_row(&self, ui: &Ui) {
        let name = self.wizard.as_ref().and_then(ProjectWizard::proposed_name);
        if let Some(name) = name {
            ui.plain_text(format!("  {name} (provisional)"));
        }
    }

    fn draw_settings_tree(&mut self, ui: &Ui, state: &GuiCommandState) {
        self.handle_tree_keys(ui);
        let selected_project = state.projects.get(self.selected_index);
        for (idx, group) in GROUPS.iter().enumerate() {
            self.draw_group_row(ui, idx, group, selected_project);
        }
    }

    fn handle_tree_keys(&mut self, ui: &Ui) {
        let Some(idx) = self.selected_group.filter(|_| self.wizard.is_none()) else {
            return;
        };
        if ui.is_key_pressed_no_repeat(Key::RightArrow) {
            self.expanded[idx] = true;
        } else if ui.is_key_pressed_no_repeat(Key::LeftArrow) {
            self.expanded[idx] = false;
        }
    }

    fn draw_group_row(&mut self, ui: &Ui, idx: usize, group: &str, project: Option<&GuiProject>) {
        let prefix = if self.expanded[idx] { "v " } else { "> " };
        let label = format!("{prefix}{group}##proj-grp-{idx}");
        if keep_open_selectable(ui, &label, self.selected_group == Some(idx)) {
            self.selected_group = Some(idx);
        }
        record_item(ui, crate::GuiAccessibleRole::TreeItem, group);
        if self.expanded[idx] {
            draw_group_children(ui, idx, project);
        }
    }

    fn draw_footer_buttons(&mut self, ui: &Ui, state: &GuiCommandState) {
        if record_btn(ui, "New", true) {
            let folder = new_project_folder(state, self.folders.as_ref());
            self.wizard = Some(ProjectWizard::new(folder));
        }
        ui.same_line();
        // The host has no call that opens, saves or activates a project.
        for name in ["Browse", "Save", "Apply"] {
            let _ = record_btn(ui, name, false);
            ui.same_line();
        }
        let esc = self.wizard.is_none() && ui.is_key_pressed_no_repeat(Key::Escape);
        if record_btn(ui, "Done", true) || esc {
            self.open = false;
        }
    }

    fn draw_wizard_modal(&mut self, ui: &Ui) {
        let folders = self.folders.as_ref();
        let closed = self.wizard.as_mut().map(|wizard| wizard.draw(ui, folders));
        if closed == Some(true) {
            self.wizard = None;
        }
    }
}

/// A new project starts beside the active one; without a project file, in the home folder.
fn new_project_folder(state: &GuiCommandState, folders: &dyn GuiFolders) -> String {
    let active = state.projects.iter().find(|it| it.active);
    let folder = active.and_then(|it| std::path::Path::new(&it.location).parent());
    let folder = folder.map(|it| it.display().to_string());
    let folder = folder.filter(|it| !it.is_empty());
    let first_place = || folders.system_locations().into_iter().next();
    folder
        .or_else(|| first_place().map(|(_, folder)| folder))
        .unwrap_or_else(|| folders.default_folder())
}

fn draw_active_project_banner(ui: &Ui, state: &GuiCommandState) {
    let Some(active) = state.projects.iter().find(|p| p.active) else {
        return;
    };
    let banner = format!("Active Project: {}", active.name);
    ui.plain_text(&banner);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, &banner, true);
}

fn draw_project_columns(ui: &Ui) {
    ui.plain_text("Name");
    ui.same_line_with_pos(220.);
    ui.plain_text("Location");
    ui.separator();
}

fn draw_group_children(ui: &Ui, idx: usize, project: Option<&GuiProject>) {
    ui.indent_by(18.);
    match idx {
        0 => draw_folder_options(ui, project),
        1 => draw_project_options(ui),
        2 => ui.plain_text("Project Appearance Library"),
        3 => ui.plain_text("Project Material Library"),
        _ => {}
    }
    ui.unindent_by(18.);
}

fn draw_folder_options(ui: &Ui, project: Option<&GuiProject>) {
    let tpl = non_empty(project.map(|p| p.settings.templates.as_str()));
    let dd = non_empty(project.map(|p| p.settings.design_data.as_str()));
    ui.plain_text(format!("Templates = {tpl}"));
    ui.plain_text(format!("Design Data = {dd}"));
    ui.plain_text("Presets = Default");
}

fn draw_project_options(ui: &Ui) {
    ui.plain_text("Old Versions To Keep On Save = 1");
    ui.plain_text("Use Unique File Names = Yes");
}

fn non_empty(val: Option<&str>) -> &str {
    val.filter(|s| !s.is_empty()).unwrap_or("Default")
}

fn keep_open_selectable(ui: &Ui, label: &str, selected: bool) -> bool {
    ui.choice_row_config(label)
        .selected(selected)
        .flags(SelectableFlags::DONT_CLOSE_POPUPS)
        .build()
}

fn record_item(ui: &Ui, role: crate::GuiAccessibleRole, name: &str) {
    crate::accessibility::record_last_item(ui, role, name, true);
}

fn record_btn(ui: &Ui, label: &str, enabled: bool) -> bool {
    let dis = ui.begin_disabled(!enabled);
    let clicked = crate::widget_abi::button(ui, label, [0.; 2]);
    crate::accessibility::record_button(ui, label, enabled);
    drop(dis);
    clicked && enabled
}
