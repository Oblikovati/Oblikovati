// SPDX-License-Identifier: GPL-2.0-only
//! The Projects dialog, with the wizard for a new project and its folder browser (#4429).

mod folder_fields;
mod folders;
mod libraries;
mod project_file;
mod requests;
#[cfg(test)]
mod tests;
mod wizard;

use super::{modal_frame::ModalFrame, text_fit};
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::{GuiFolders, NativeFolders};
use crate::{GuiCommandState, GuiProject, GuiShellAction};
use folder_fields::FolderEdits;
use imgui::{Key, SelectableFlags, Ui};
use project_file::ProjectFileWindow;
use requests::ProjectRequests;
use std::{path::PathBuf, rc::Rc};
use wizard::{ProjectWizard, WizardContext, WizardEnd};

const PROJECTS_TITLE: &str = "Projects";

const FOLDER_OPTIONS: &str = "Folder Options";

const GROUPS: [&str; 4] = [
    FOLDER_OPTIONS,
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
    file: Option<ProjectFileWindow>,
    edits: FolderEdits,
    requests: ProjectRequests,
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
            file: None,
            edits: FolderEdits::default(),
            requests: ProjectRequests::default(),
        }
    }

    pub(crate) fn request_open(&mut self) {
        self.requested = true;
        self.selected_index = 0;
        self.selected_group = None;
        self.expanded = [false; 4];
        self.wizard = None;
        self.file = None;
        self.edits = FolderEdits::default();
        self.requests = ProjectRequests::default();
    }

    pub(crate) fn needs_frame(&self) -> bool {
        let file_is_new = self.file.as_ref().is_some_and(|it| it.is_new);
        self.requested
            || file_is_new
            || self.requests.is_waiting()
            || self.wizard.as_ref().is_some_and(ProjectWizard::needs_frame)
    }

    /// Draw the Projects dialog and any child wizard/folder modals; a request goes to
    /// `actions`. Returns `true` on the frame the Projects dialog transitions from open to closed.
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let is_new = std::mem::take(&mut self.requested);
        self.open |= is_new;
        if !self.open {
            return false;
        }
        self.follow_answer(state);
        let closed = self.draw_window(ui, state, is_new);
        actions.extend(self.requests.send(&state.project_reply));
        closed
    }

    /// The wizard and the changed folders stay when the host refuses them.
    fn follow_answer(&mut self, state: &GuiCommandState) {
        match self.requests.take_done(&state.project_reply) {
            Some(GuiShellAction::CreateProject(_)) => self.wizard = None,
            Some(GuiShellAction::SaveProject(saved)) => self.edits.forget(&saved),
            _ => {}
        }
    }

    fn draw_window(&mut self, ui: &Ui, state: &GuiCommandState, is_new: bool) -> bool {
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
        if self.wizard.is_none() {
            draw_refusal(ui, &self.requests.refusal);
        }
        self.draw_footer_buttons(ui, state);
        self.draw_wizard_modal(ui, state);
        self.draw_file_window(ui);
    }

    /// No window is in front of the dialog and no field has the keyboard, thus the keys are for it.
    fn has_keys(&self, ui: &Ui) -> bool {
        self.wizard.is_none() && self.file.is_none() && !ui.is_any_item_active()
    }

    fn draw_file_window(&mut self, ui: &Ui) {
        let answer = self.file.as_mut().and_then(|window| window.draw(ui));
        if let Some(file) = answer {
            self.file = None;
            file.into_iter()
                .for_each(|file| self.requests.open_project(file));
        }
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
        if keep_open_selectable(ui, &label, self.selected_index == idx, 0.) {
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
        let Some(idx) = self.selected_group.filter(|_| self.has_keys(ui)) else {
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
        if keep_open_selectable(ui, &label, self.selected_group == Some(idx), 0.) {
            self.selected_group = Some(idx);
        }
        record_item(ui, crate::GuiAccessibleRole::TreeItem, group);
        if !self.expanded[idx] {
            return;
        }
        ui.indent_by(18.);
        if let Some(project) = project.filter(|_| group == FOLDER_OPTIONS) {
            self.edits.draw(ui, project);
        }
        draw_group_children(ui, group, project);
        ui.unindent_by(18.);
    }

    fn draw_footer_buttons(&mut self, ui: &Ui, state: &GuiCommandState) {
        if record_btn(ui, "New", true) {
            self.requests.refusal.clear();
            let folder = new_project_folder(state, self.folders.as_ref());
            self.wizard = Some(ProjectWizard::new(folder));
        }
        ui.same_line();
        if record_btn(ui, "Browse", true) {
            let folder = new_project_folder(state, self.folders.as_ref());
            self.file = Some(ProjectFileWindow::new(folder));
        }
        ui.same_line();
        self.draw_apply(ui, state);
        ui.same_line();
        let esc = self.has_keys(ui) && ui.is_key_pressed_no_repeat(Key::Escape);
        if record_btn(ui, "Done", true) || esc {
            self.open = false;
        }
    }

    fn draw_apply(&mut self, ui: &Ui, state: &GuiCommandState) {
        let selected = state.projects.get(self.selected_index);
        let is_free = !self.requests.is_waiting();
        let changed = selected.and_then(|project| self.edits.changed(project));
        let changed = changed.filter(|_| is_free);
        let saves = record_btn(ui, "Save", changed.is_some());
        if let Some(draft) = changed.filter(|_| saves) {
            self.requests.ask(GuiShellAction::SaveProject(draft));
        }
        ui.same_line();
        let inactive = selected.filter(|project| !project.active && is_free);
        let applies = record_btn(ui, "Apply", inactive.is_some());
        if let Some(project) = inactive.filter(|_| applies) {
            self.requests.open_project(PathBuf::from(&project.location));
        }
    }

    fn draw_wizard_modal(&mut self, ui: &Ui, state: &GuiCommandState) {
        let context = WizardContext {
            folders: self.folders.as_ref(),
            projects: &state.projects,
            refusal: &self.requests.refusal,
            is_waiting: self.requests.is_waiting(),
        };
        let end = self.wizard.as_mut().and_then(|it| it.draw(ui, context));
        match end {
            Some(WizardEnd::Finish(draft)) => {
                self.requests.ask(GuiShellAction::CreateProject(draft));
            }
            Some(WizardEnd::Cancel) => {
                self.wizard = None;
                self.requests.refusal.clear();
            }
            None => {}
        }
    }
}

fn draw_refusal(ui: &Ui, refusal: &str) {
    if !refusal.is_empty() {
        let _wrap = ui.push_text_wrap_pos();
        ui.colored_text(crate::theme::error_accent(ui), refusal);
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

fn draw_group_children(ui: &Ui, label: &str, project: Option<&GuiProject>) {
    let mut groups = project.iter().flat_map(|project| &project.groups);
    let rows = groups.find(|group| group.label == label);
    let rows = rows.map_or(&[][..], |group| &group.rows);
    if rows.is_empty() && label != FOLDER_OPTIONS {
        ui.plain_text("(empty)");
    }
    rows.iter().for_each(|row| ui.plain_text(row));
}

/// A row without a width takes the full width of the window.
fn keep_open_selectable(ui: &Ui, label: &str, selected: bool, width: f32) -> bool {
    ui.choice_row_config(label)
        .selected(selected)
        .size([width, 0.])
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
