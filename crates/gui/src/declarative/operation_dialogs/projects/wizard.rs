// SPDX-License-Identifier: GPL-2.0-only
//! The wizard for a new project: its type, its name and folder, and its libraries (#4429).

use super::{ModalFrame, folders::FolderTree, record_btn};
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::GuiFolders;
use imgui::{Key, Ui};
use std::path::Path;

const TITLE: &str = "Project Wizard";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WizardPage {
    ProjectType,
    ProjectFile,
    SelectLibraries,
}

pub(super) struct ProjectWizard {
    page: WizardPage,
    name: String,
    folder: String,
    browser: Option<FolderTree>,
    is_new: bool,
}

impl ProjectWizard {
    /// Start on the first page, with `folder` as the proposed workspace.
    pub(super) fn new(folder: String) -> Self {
        Self {
            page: WizardPage::ProjectType,
            name: "New Project 1".to_owned(),
            folder,
            browser: None,
            is_new: true,
        }
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_new || self.browser.as_ref().is_some_and(FolderTree::needs_frame)
    }

    /// The name of the project after the user chose its type.
    pub(super) fn proposed_name(&self) -> Option<&str> {
        (self.page != WizardPage::ProjectType).then_some(self.name.as_str())
    }

    /// Draw the wizard; true when it closes.
    pub(super) fn draw(&mut self, ui: &Ui, folders: &dyn GuiFolders) -> bool {
        let frame = ModalFrame {
            title: TITLE,
            size: [560., 360.],
            is_new: std::mem::take(&mut self.is_new),
        };
        let closed = frame.draw(ui, || {
            crate::accessibility::record_dialog(ui, TITLE);
            draw_wizard_page(ui, self, folders);
            ui.separator();
            let is_closed = draw_wizard_footer(ui, self);
            self.draw_browser(ui, folders);
            is_closed.then_some(())
        });
        closed.is_some()
    }

    fn draw_browser(&mut self, ui: &Ui, folders: &dyn GuiFolders) {
        let answer = self.browser.as_mut().and_then(|it| it.draw(ui, folders));
        let Some(answer) = answer else {
            return;
        };
        self.browser = None;
        if let Some(folder) = answer {
            self.folder = folder;
        }
    }
}

fn draw_wizard_page(ui: &Ui, wizard: &mut ProjectWizard, folders: &dyn GuiFolders) {
    match wizard.page {
        WizardPage::ProjectType => draw_wizard_type_page(ui),
        WizardPage::ProjectFile => draw_wizard_file_page(ui, wizard, folders),
        WizardPage::SelectLibraries => draw_wizard_libraries_page(ui),
    }
}

fn draw_wizard_type_page(ui: &Ui) {
    ui.plain_text("What type of project are you creating?");
    let _ = ui.radio_row("New Single User Project", true);
}

fn draw_wizard_file_page(ui: &Ui, wizard: &mut ProjectWizard, folders: &dyn GuiFolders) {
    label_row(ui, "Name", &wizard.name);
    label_row(ui, "Workspace", &wizard.folder);
    ui.same_line();
    if record_btn(ui, "Browse", true) {
        wizard.browser = Some(FolderTree::new(&wizard.folder, folders));
    }
    let file = Path::new(&wizard.folder).join(format!("{}.opj", wizard.name));
    label_row(ui, "Project File", &file.display().to_string());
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

fn draw_wizard_footer(ui: &Ui, wizard: &mut ProjectWizard) -> bool {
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
    // The host has no call that makes a project, thus the last step is not available.
    let _ = record_btn(ui, "Finish", false);
    ui.same_line();
    let esc = wizard.browser.is_none() && ui.is_key_pressed_no_repeat(Key::Escape);
    record_btn(ui, "Cancel", true) || esc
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
