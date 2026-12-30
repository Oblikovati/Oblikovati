// SPDX-License-Identifier: GPL-2.0-only
//! The folders of a project that the user can change, until Save writes them (#4429).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiProject, GuiProjectDraft, GuiProjectSettings};
use imgui::Ui;
use std::{collections::BTreeMap, path::PathBuf};

const FIELD_START: f32 = 150.;

/// The changed folders of each project, by the location of its file.
#[derive(Default)]
pub(super) struct FolderEdits(BTreeMap<String, GuiProjectSettings>);

impl FolderEdits {
    /// The project with the changes of the user; `None` without a change.
    pub(super) fn changed(&self, project: &GuiProject) -> Option<GuiProjectDraft> {
        let settings = self.0.get(&project.location)?;
        (*settings != project.settings).then(|| GuiProjectDraft {
            name: project.name.clone(),
            file: PathBuf::from(&project.location),
            settings: settings.clone(),
        })
    }

    pub(super) fn forget(&mut self, saved: &GuiProjectDraft) {
        self.0.remove(saved.file.to_string_lossy().as_ref());
    }

    /// Draw one field for each folder.
    pub(super) fn draw(&mut self, ui: &Ui, project: &GuiProject) {
        let edited = self.0.get(&project.location);
        let mut settings = edited.unwrap_or(&project.settings).clone();
        let mut has_change = folder_field(ui, "Workspace", &mut settings.workspace);
        has_change |= folder_field(ui, "Templates", &mut settings.templates);
        has_change |= folder_field(ui, "Design Data", &mut settings.design_data);
        if has_change {
            self.0.insert(project.location.clone(), settings);
        }
    }
}

/// A folder without a text is the default one.
fn folder_field(ui: &Ui, name: &str, folder: &mut String) -> bool {
    ui.plain_text(name);
    ui.same_line_with_pos(FIELD_START);
    ui.set_next_item_width(-1.);
    let field = ui.input_text(format!("##project-{name}"), folder);
    let has_change = field.hint("Default").build();
    ui.tell_field(name, folder);
    has_change
}
