// SPDX-License-Identifier: GPL-2.0-only
//! Projects dialog, new single-user project wizard, and workspace folder browser (#4429).

use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::modal_frame::ModalFrame;
use crate::{GuiCommandState, GuiProject};
use imgui::{Key, SelectableFlags, Ui};

const PROJECTS_TITLE: &str = "Projects";
const WIZARD_TITLE: &str = "Project Wizard";
const FOLDER_TITLE: &str = "Browse For Folder";

const GROUPS: [&str; 4] = [
    "Folder Options",
    "Options",
    "Appearance Libraries",
    "Material Libraries",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WizardPage {
    ProjectType,
    ProjectFile,
    SelectLibraries,
}

#[derive(Clone, Debug)]
struct FolderBrowserState {
    selected: String,
    request_open: bool,
}

#[derive(Clone, Debug)]
struct ProjectWizardState {
    page: WizardPage,
    project_name: String,
    workspace_folder: String,
    folder_browser: Option<FolderBrowserState>,
    request_open: bool,
}

impl Default for ProjectWizardState {
    fn default() -> Self {
        Self {
            page: WizardPage::ProjectType,
            project_name: "New Project 1".to_owned(),
            workspace_folder: "/home/user/Projects".to_owned(),
            folder_browser: None,
            request_open: true,
        }
    }
}

#[derive(Default)]
pub(super) struct ProjectsDialog {
    requested: bool,
    open: bool,
    selected_index: usize,
    selected_group: Option<usize>,
    expanded: [bool; 4],
    wizard: Option<ProjectWizardState>,
}

impl ProjectsDialog {
    pub(super) fn request_open(&mut self) {
        self.requested = true;
        self.selected_index = 0;
        self.selected_group = None;
        self.expanded = [false; 4];
        self.wizard = None;
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.requested
            || self.wizard.as_ref().is_some_and(|w| {
                w.request_open || w.folder_browser.as_ref().is_some_and(|f| f.request_open)
            })
    }

    /// Draw the Projects dialog and any child wizard/folder modals.
    /// Returns `true` on the frame the Projects dialog transitions from open to closed.
    pub(super) fn draw(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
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
        self.draw_footer_buttons(ui);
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
        if let Some(w) = self
            .wizard
            .as_ref()
            .filter(|w| w.page != WizardPage::ProjectType)
        {
            ui.plain_text(format!("  {} (provisional)", w.project_name));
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

    fn draw_footer_buttons(&mut self, ui: &Ui) {
        if record_btn(ui, "New", true) {
            self.wizard = Some(ProjectWizardState::default());
        }
        ui.same_line();
        let _ = record_btn(ui, "Browse", true);
        ui.same_line();
        let _ = record_btn(ui, "Save", true);
        ui.same_line();
        let _ = record_btn(ui, "Apply", true);
        ui.same_line();
        let esc = self.wizard.is_none() && ui.is_key_pressed_no_repeat(Key::Escape);
        if record_btn(ui, "Done", true) || esc {
            self.open = false;
        }
    }

    fn draw_wizard_modal(&mut self, ui: &Ui) {
        let Some(wizard) = self.wizard.as_mut() else {
            return;
        };
        let frame = ModalFrame {
            title: WIZARD_TITLE,
            size: [560., 360.],
            is_new: std::mem::take(&mut wizard.request_open),
        };
        if frame
            .draw(ui, || draw_wizard_contents(ui, wizard))
            .is_some()
        {
            self.wizard = None;
        }
    }
}

fn draw_wizard_contents(ui: &Ui, wizard: &mut ProjectWizardState) -> Option<()> {
    crate::accessibility::record_dialog(ui, WIZARD_TITLE);
    draw_wizard_page(ui, wizard);
    ui.separator();
    let stay = draw_wizard_footer(ui, wizard);
    draw_folder_browser_modal(ui, wizard);
    (!stay).then_some(())
}

fn draw_wizard_page(ui: &Ui, wizard: &mut ProjectWizardState) {
    match wizard.page {
        WizardPage::ProjectType => draw_wizard_type_page(ui),
        WizardPage::ProjectFile => draw_wizard_file_page(ui, wizard),
        WizardPage::SelectLibraries => draw_wizard_libraries_page(ui),
    }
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

fn draw_wizard_type_page(ui: &Ui) {
    ui.plain_text("What type of project are you creating?");
    let _ = ui.radio_row("New Single User Project", true);
}

fn draw_wizard_file_page(ui: &Ui, wizard: &mut ProjectWizardState) {
    label_row(ui, "Name", &wizard.project_name);
    label_row(ui, "Workspace", &wizard.workspace_folder);
    ui.same_line();
    if record_btn(ui, "Browse", true) {
        wizard.folder_browser = Some(FolderBrowserState {
            selected: wizard.workspace_folder.clone(),
            request_open: true,
        });
    }
    let root = wizard.workspace_folder.trim_end_matches('/');
    label_row(
        ui,
        "Project File",
        &format!("{root}/{}.opj", wizard.project_name),
    );
}

fn label_row(ui: &Ui, key: &str, value: &str) {
    ui.plain_text(key);
    ui.same_line_with_pos(150.);
    ui.plain_text(value);
}

fn draw_wizard_libraries_page(ui: &Ui) {
    ui.plain_text("Select Libraries");
    ui.plain_text("All Projects");
    ui.same_line_with_pos(260.);
    ui.plain_text("New Project");
    ui.plain_text("(empty)");
    ui.same_line_with_pos(200.);
    let _ = record_btn(ui, ">>", false);
    ui.same_line();
    let _ = record_btn(ui, "<<", false);
}

fn draw_wizard_footer(ui: &Ui, wizard: &mut ProjectWizardState) -> bool {
    let can_back = wizard.page != WizardPage::ProjectType;
    let can_next = wizard.page != WizardPage::SelectLibraries;
    if record_btn(ui, "Back", can_back) {
        wizard.page = step_back(wizard.page);
    }
    ui.same_line();
    if record_btn(ui, "Next", can_next) {
        wizard.page = step_next(wizard.page);
    }
    ui.same_line();
    let finished = record_btn(ui, "Finish", can_back);
    ui.same_line();
    let esc = wizard.folder_browser.is_none() && ui.is_key_pressed_no_repeat(Key::Escape);
    !(finished || record_btn(ui, "Cancel", true) || esc)
}

fn step_back(page: WizardPage) -> WizardPage {
    match page {
        WizardPage::SelectLibraries => WizardPage::ProjectFile,
        WizardPage::ProjectFile | WizardPage::ProjectType => WizardPage::ProjectType,
    }
}

fn step_next(page: WizardPage) -> WizardPage {
    match page {
        WizardPage::ProjectType => WizardPage::ProjectFile,
        WizardPage::ProjectFile | WizardPage::SelectLibraries => WizardPage::SelectLibraries,
    }
}

fn draw_folder_browser_modal(ui: &Ui, wizard: &mut ProjectWizardState) {
    let Some(browser) = wizard.folder_browser.as_mut() else {
        return;
    };
    let frame = ModalFrame {
        title: FOLDER_TITLE,
        size: [420., 320.],
        is_new: std::mem::take(&mut browser.request_open),
    };
    if let Some(accepted) = frame.draw(ui, || draw_folder_contents(ui, browser)) {
        if let Some(chosen) = accepted {
            wizard.workspace_folder = chosen;
        }
        wizard.folder_browser = None;
    }
}

fn draw_folder_contents(ui: &Ui, browser: &mut FolderBrowserState) -> Option<Option<String>> {
    crate::accessibility::record_dialog(ui, FOLDER_TITLE);
    draw_folder_tree(ui, browser);
    ui.separator();
    ui.plain_text(format!("Folder: {}", browser.selected));
    let (keep, accepted) = draw_folder_buttons(ui, &browser.selected);
    (!keep).then_some(accepted)
}

fn draw_folder_tree(ui: &Ui, browser: &mut FolderBrowserState) {
    for folder in ["Home", "Documents", "Projects"] {
        let is_sel = browser.selected == folder;
        if keep_open_selectable(ui, folder, is_sel) {
            browser.selected = folder.to_owned();
        }
        record_item(ui, crate::GuiAccessibleRole::TreeItem, folder);
        if folder == "Documents" && is_sel {
            ui.indent_by(18.);
            ui.plain_text("Designs");
            ui.unindent_by(18.);
        }
    }
}

fn draw_folder_buttons(ui: &Ui, selected: &str) -> (bool, Option<String>) {
    let _ = record_btn(ui, "Make New Folder", true);
    ui.same_line();
    if record_btn(ui, "OK", true) {
        return (false, Some(selected.to_owned()));
    }
    ui.same_line();
    let cancel = record_btn(ui, "Cancel", true) || ui.is_key_pressed_no_repeat(Key::Escape);
    (!cancel, None)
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
