// SPDX-License-Identifier: GPL-2.0-only
//! Projects dialog, new single-user project wizard, and workspace folder browser (#4429).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiProject};
use imgui::{Condition, Key, Ui};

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
        let was_open = self.open;
        let just_opened = std::mem::take(&mut self.requested);
        if just_opened {
            self.open = true;
            ui.open_popup(PROJECTS_TITLE);
            center_modal(ui, [720., 460.]);
        }
        let Some(_modal) = ui.modal_dialog(PROJECTS_TITLE) else {
            if !just_opened {
                self.open = false;
                return was_open;
            }
            return false;
        };
        crate::accessibility::record_dialog(ui, PROJECTS_TITLE);
        self.draw_project_list(ui, state);
        ui.separator();
        self.draw_settings_tree(ui, state);
        ui.separator();
        self.draw_footer_buttons(ui);
        self.draw_wizard_modal(ui);
        if !self.open {
            ui.close_current_popup();
        }
        was_open && !self.open
    }

    fn draw_project_list(&mut self, ui: &Ui, state: &GuiCommandState) {
        ui.plain_text("Name");
        ui.same_line_with_pos(220.);
        ui.plain_text("Location");
        ui.separator();
        if state.projects.is_empty() {
            ui.plain_text("* Default");
        } else {
            if self.selected_index >= state.projects.len() {
                self.selected_index = 0;
            }
            for (idx, proj) in state.projects.iter().enumerate() {
                let mark = if proj.active { "* " } else { "  " };
                let label = format!("{mark}{}##proj-row-{idx}", proj.name);
                let selected = self.selected_index == idx;
                let clicked = ui
                    .selectable_config(&label)
                    .selected(selected)
                    .flags(imgui::SelectableFlags::DONT_CLOSE_POPUPS)
                    .build();
                crate::accessibility::record_last_item(
                    ui,
                    crate::GuiAccessibleRole::ListItem,
                    &proj.name,
                    true,
                );
                if clicked {
                    self.selected_index = idx;
                }
                ui.same_line_with_pos(220.);
                ui.plain_text(&proj.location);
            }
        }
        if self
            .wizard
            .as_ref()
            .is_some_and(|w| w.page != WizardPage::ProjectType)
        {
            let name = self
                .wizard
                .as_ref()
                .map_or("New Project 1", |w| w.project_name.as_str());
            ui.plain_text(format!("  {name} (provisional)"));
        }
    }

    fn draw_settings_tree(&mut self, ui: &Ui, state: &GuiCommandState) {
        let selected_project = state.projects.get(self.selected_index);
        if self.wizard.is_none()
            && let Some(idx) = self.selected_group
        {
            if ui.is_key_pressed_no_repeat(Key::RightArrow) {
                self.expanded[idx] = true;
            } else if ui.is_key_pressed_no_repeat(Key::LeftArrow) {
                self.expanded[idx] = false;
            }
        }
        for (idx, group) in GROUPS.iter().enumerate() {
            let prefix = if self.expanded[idx] { "v " } else { "> " };
            let label = format!("{prefix}{group}##proj-grp-{idx}");
            let is_sel = self.selected_group == Some(idx);
            let clicked = ui
                .selectable_config(&label)
                .selected(is_sel)
                .flags(imgui::SelectableFlags::DONT_CLOSE_POPUPS)
                .build();
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::TreeItem,
                group,
                true,
            );
            if clicked {
                self.selected_group = Some(idx);
            }
            if self.expanded[idx] {
                draw_group_children(ui, idx, selected_project);
            }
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
        if record_btn(ui, "Done", true)
            || (self.wizard.is_none() && ui.is_key_pressed_no_repeat(Key::Escape))
        {
            self.open = false;
        }
    }

    fn draw_wizard_modal(&mut self, ui: &Ui) {
        let Some(wizard) = self.wizard.as_mut() else {
            return;
        };
        let just_opened = std::mem::take(&mut wizard.request_open);
        if just_opened {
            ui.open_popup(WIZARD_TITLE);
            center_modal(ui, [560., 360.]);
        }
        let keep_open = if let Some(_modal) = ui.modal_dialog(WIZARD_TITLE) {
            crate::accessibility::record_dialog(ui, WIZARD_TITLE);
            match wizard.page {
                WizardPage::ProjectType => draw_wizard_type_page(ui),
                WizardPage::ProjectFile => draw_wizard_file_page(ui, wizard),
                WizardPage::SelectLibraries => draw_wizard_libraries_page(ui),
            }
            ui.separator();
            let stay = draw_wizard_footer(ui, wizard);
            draw_folder_browser_modal(ui, wizard);
            if !stay {
                ui.close_current_popup();
            }
            stay
        } else {
            just_opened
        };
        if !keep_open {
            self.wizard = None;
        }
    }
}

fn draw_group_children(ui: &Ui, idx: usize, project: Option<&GuiProject>) {
    ui.indent_by(18.);
    match idx {
        0 => {
            let tpl = project
                .map(|p| p.settings.templates.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("Default");
            let dd = project
                .map(|p| p.settings.design_data.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("Default");
            ui.plain_text(format!("Templates = {tpl}"));
            ui.plain_text(format!("Design Data = {dd}"));
            ui.plain_text("Presets = Default");
        }
        1 => {
            ui.plain_text("Old Versions To Keep On Save = 1");
            ui.plain_text("Use Unique File Names = Yes");
        }
        2 => {
            ui.plain_text("Project Appearance Library");
        }
        3 => {
            ui.plain_text("Project Material Library");
        }
        _ => {}
    }
    ui.unindent_by(18.);
}

fn draw_wizard_type_page(ui: &Ui) {
    ui.plain_text("What type of project are you creating?");
    let _ = ui.radio_button_bool("New Single User Project", true);
    crate::accessibility::record_last_item(
        ui,
        crate::GuiAccessibleRole::RadioButton,
        "New Single User Project",
        true,
    );
}

fn draw_wizard_file_page(ui: &Ui, wizard: &mut ProjectWizardState) {
    ui.plain_text("Name");
    ui.same_line_with_pos(150.);
    ui.plain_text(&wizard.project_name);
    ui.plain_text("Workspace");
    ui.same_line_with_pos(150.);
    ui.plain_text(&wizard.workspace_folder);
    ui.same_line();
    if record_btn(ui, "Browse", true) {
        wizard.folder_browser = Some(FolderBrowserState {
            selected: wizard.workspace_folder.clone(),
            request_open: true,
        });
    }
    let opj_path = format!(
        "{}/{}.opj",
        wizard.workspace_folder.trim_end_matches('/'),
        wizard.project_name
    );
    ui.plain_text("Project File");
    ui.same_line_with_pos(150.);
    ui.plain_text(opj_path);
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
    let can_finish = wizard.page != WizardPage::ProjectType;
    if record_btn(ui, "Back", can_back) && can_back {
        wizard.page = match wizard.page {
            WizardPage::SelectLibraries => WizardPage::ProjectFile,
            WizardPage::ProjectFile | WizardPage::ProjectType => WizardPage::ProjectType,
        };
    }
    ui.same_line();
    if record_btn(ui, "Next", can_next) && can_next {
        wizard.page = match wizard.page {
            WizardPage::ProjectType => WizardPage::ProjectFile,
            WizardPage::ProjectFile | WizardPage::SelectLibraries => WizardPage::SelectLibraries,
        };
    }
    ui.same_line();
    if record_btn(ui, "Finish", can_finish) && can_finish {
        return false;
    }
    ui.same_line();
    if record_btn(ui, "Cancel", true)
        || (wizard.folder_browser.is_none() && ui.is_key_pressed_no_repeat(Key::Escape))
    {
        return false;
    }
    true
}

fn draw_folder_browser_modal(ui: &Ui, wizard: &mut ProjectWizardState) {
    let Some(browser) = wizard.folder_browser.as_mut() else {
        return;
    };
    let just_opened = std::mem::take(&mut browser.request_open);
    if just_opened {
        ui.open_popup(FOLDER_TITLE);
        center_modal(ui, [420., 320.]);
    }
    let mut keep_open = true;
    let mut accepted: Option<String> = None;
    if let Some(_modal) = ui.modal_dialog(FOLDER_TITLE) {
        crate::accessibility::record_dialog(ui, FOLDER_TITLE);
        for folder in ["Home", "Documents", "Projects"] {
            let is_sel = browser.selected == folder;
            if ui
                .selectable_config(folder)
                .selected(is_sel)
                .flags(imgui::SelectableFlags::DONT_CLOSE_POPUPS)
                .build()
            {
                browser.selected = folder.to_owned();
            }
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::TreeItem,
                folder,
                true,
            );
            if folder == "Documents" && is_sel {
                ui.indent_by(18.);
                ui.plain_text("Designs");
                ui.unindent_by(18.);
            }
        }
        ui.separator();
        ui.plain_text(format!("Folder: {}", browser.selected));
        let _ = record_btn(ui, "Make New Folder", true);
        ui.same_line();
        if record_btn(ui, "OK", true) {
            accepted = Some(browser.selected.clone());
            keep_open = false;
        }
        ui.same_line();
        if record_btn(ui, "Cancel", true) || ui.is_key_pressed_no_repeat(Key::Escape) {
            keep_open = false;
        }
        if !keep_open {
            ui.close_current_popup();
        }
    } else {
        keep_open = just_opened;
    }
    if let Some(chosen) = accepted {
        wizard.workspace_folder = chosen;
    }
    if !keep_open {
        wizard.folder_browser = None;
    }
}

fn record_btn(ui: &Ui, label: &str, enabled: bool) -> bool {
    let dis = ui.begin_disabled(!enabled);
    let clicked = crate::widget_abi::button(ui, label, [0.; 2]);
    crate::accessibility::record_button(ui, label, enabled);
    drop(dis);
    clicked && enabled
}

fn center_modal(ui: &Ui, size: [f32; 2]) {
    let clamped = [
        size[0].min(ui.io().display_size[0] - 24.),
        size[1].min(ui.io().display_size[1] - 24.),
    ];
    let pos = std::array::from_fn(|axis| (ui.io().display_size[axis] - clamped[axis]) * 0.5);
    crate::widget_abi::window_geometry(ui, pos, clamped, Condition::Appearing);
}
