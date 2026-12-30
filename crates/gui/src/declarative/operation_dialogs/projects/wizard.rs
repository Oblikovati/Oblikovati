// SPDX-License-Identifier: GPL-2.0-only
//! The wizard for a new project: its type, its name and folder, and its libraries (#4429).

use super::{ModalFrame, folders::FolderTree, libraries::LibraryChoice, record_btn};
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::GuiFolders;
use crate::{GuiProject, GuiProjectDraft, GuiProjectSettings};
use imgui::{Key, Ui};
use std::path::{Path, PathBuf};

const TITLE: &str = "Project Wizard";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WizardPage {
    ProjectType,
    ProjectFile,
    SelectLibraries,
}

/// What the wizard knows of the rest of the window.
#[derive(Clone, Copy)]
pub(super) struct WizardContext<'a> {
    pub(super) folders: &'a dyn GuiFolders,
    pub(super) projects: &'a [GuiProject],
    /// Why the host did not make the project; empty without a refusal.
    pub(super) refusal: &'a str,
    /// The host has not answered the last request.
    pub(super) is_waiting: bool,
}

/// How the user ends the wizard.
pub(super) enum WizardEnd {
    Cancel,
    Finish(GuiProjectDraft),
}

pub(super) struct ProjectWizard {
    page: WizardPage,
    name: String,
    folder: String,
    libraries: LibraryChoice,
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
            libraries: LibraryChoice::default(),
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

    /// Draw the wizard. It stays open after Finish, until the host made the project.
    pub(super) fn draw(&mut self, ui: &Ui, context: WizardContext<'_>) -> Option<WizardEnd> {
        let frame = ModalFrame {
            title: TITLE,
            size: [560., 360.],
            is_new: std::mem::take(&mut self.is_new),
        };
        let mut end = None;
        let _ = frame.draw(ui, || {
            crate::accessibility::record_dialog(ui, TITLE);
            draw_wizard_page(ui, self, context);
            ui.separator();
            super::draw_refusal(ui, context.refusal);
            end = draw_wizard_footer(ui, self, context.is_waiting);
            self.draw_browser(ui, context.folders);
            matches!(end, Some(WizardEnd::Cancel)).then_some(())
        });
        end
    }

    fn file(&self) -> PathBuf {
        Path::new(&self.folder).join(format!("{}.opj", self.name.trim()))
    }

    fn draft(&self) -> GuiProjectDraft {
        GuiProjectDraft {
            name: self.name.trim().to_owned(),
            file: self.file(),
            settings: GuiProjectSettings {
                workspace: self.folder.clone(),
                libraries: self.libraries.chosen().to_vec(),
                ..Default::default()
            },
        }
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

fn draw_wizard_page(ui: &Ui, wizard: &mut ProjectWizard, context: WizardContext<'_>) {
    match wizard.page {
        WizardPage::ProjectType => draw_wizard_type_page(ui),
        WizardPage::ProjectFile => draw_wizard_file_page(ui, wizard, context.folders),
        WizardPage::SelectLibraries => wizard.libraries.draw(ui, context.projects),
    }
}

fn draw_wizard_type_page(ui: &Ui) {
    ui.plain_text("What type of project are you creating?");
    let _ = ui.radio_row("New Single User Project", true);
}

fn draw_wizard_file_page(ui: &Ui, wizard: &mut ProjectWizard, folders: &dyn GuiFolders) {
    ui.plain_text("Name");
    ui.same_line_with_pos(150.);
    ui.input_text("##project-name", &mut wizard.name).build();
    ui.tell_field("Name", &wizard.name);
    label_row(ui, "Workspace", &wizard.folder);
    ui.same_line();
    if record_btn(ui, "Browse", true) {
        wizard.browser = Some(FolderTree::new(&wizard.folder, folders));
    }
    label_row(ui, "Project File", &wizard.file().display().to_string());
}

fn label_row(ui: &Ui, key: &str, value: &str) {
    ui.plain_text(key);
    ui.same_line_with_pos(150.);
    ui.plain_text(value);
}

fn draw_wizard_footer(ui: &Ui, wizard: &mut ProjectWizard, is_waiting: bool) -> Option<WizardEnd> {
    let has_file = wizard.page != WizardPage::ProjectType;
    draw_page_buttons(ui, wizard);
    ui.same_line();
    let can_finish = has_file && !is_waiting && !wizard.name.trim().is_empty();
    if record_btn(ui, "Finish", can_finish) {
        return Some(WizardEnd::Finish(wizard.draft()));
    }
    ui.same_line();
    // Escape in the name field gives the last name back and keeps the wizard.
    let has_keys = wizard.browser.is_none() && !ui.is_any_item_active();
    let esc = has_keys && ui.is_key_pressed_no_repeat(Key::Escape);
    (record_btn(ui, "Cancel", true) || esc).then_some(WizardEnd::Cancel)
}

fn draw_page_buttons(ui: &Ui, wizard: &mut ProjectWizard) {
    if record_btn(ui, "Back", wizard.page != WizardPage::ProjectType) {
        wizard.page = step_back(wizard.page);
    }
    ui.same_line();
    if record_btn(ui, "Next", wizard.page != WizardPage::SelectLibraries) {
        wizard.page = step_next(wizard.page);
    }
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
