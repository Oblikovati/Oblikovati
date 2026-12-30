// SPDX-License-Identifier: GPL-2.0-only
//! The Projects dialog writes a new project and the changed folders of a known one (#4429).

use super::{DesktopRuntime, template_catalog::shown_project};
use oblikovati_gui::{GuiProject, GuiProjectDraft, GuiShellAction};
use oblikovati_workspace::{DesignProject, DocumentFiles};
use std::path::{Component, Path};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Do one request of the Projects dialog. The dialog also shows the refusal.
    pub(super) fn project_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        let done = match action {
            GuiShellAction::OpenProject(file) => self.open_project(file),
            GuiShellAction::CreateProject(draft) => self.create_project(draft),
            GuiShellAction::SaveProject(draft) => self.save_project(draft),
            _ => return Ok(()),
        };
        let reply = &mut self.frame.project_reply;
        reply.revision += 1;
        reply.refusal = done.as_ref().err().cloned().unwrap_or_default();
        done
    }

    fn create_project(&mut self, draft: &GuiProjectDraft) -> Result<(), String> {
        require_file_name(&draft.name)?;
        let project = drafted_project(draft);
        let made = self.workspace.create_project_file(&draft.file, &project);
        let file = made.map_err(|cause| cause.to_string())?;
        self.list_project(&file)?;
        self.status_message = format!("Created project {}", draft.name);
        Ok(())
    }

    fn save_project(&mut self, draft: &GuiProjectDraft) -> Result<(), String> {
        let project = drafted_project(draft);
        let saved = self.workspace.save_project_file(&draft.file, &project);
        saved.map_err(|cause| format!("{}: {cause}", draft.file.display()))?;
        self.list_project(&draft.file)?;
        self.status_message = format!("Saved project {}", draft.name);
        Ok(())
    }

    /// Show the project as its file has it now. The list keeps its order.
    fn list_project(&mut self, file: &Path) -> Result<(), String> {
        let project = self.workspace.read_project_file(file);
        let project = project.map_err(|cause| cause.to_string())?;
        let active = self.workspace.project();
        let is_active = active.file() == project.file();
        let shown = shown_project(&project).map(|shown| GuiProject {
            active: is_active,
            ..shown
        });
        if self.frame.known_projects.is_empty() {
            self.frame.known_projects.extend(shown_project(active));
        }
        if let Some(shown) = shown {
            self.put_known_project(shown);
        }
        Ok(())
    }

    pub(super) fn put_known_project(&mut self, shown: GuiProject) {
        let known = &mut self.frame.known_projects;
        match known.iter_mut().find(|it| it.location == shown.location) {
            Some(listed) => *listed = shown,
            None => known.push(shown),
        }
    }
}

/// The name is also the name of the file, thus it must not go to another folder.
fn require_file_name(name: &str) -> Result<(), String> {
    let mut parts = Path::new(name).components();
    let is_name = matches!((parts.next(), parts.next()), (Some(Component::Normal(only)), None) if only == name);
    if is_name && !name.contains(['/', '\\']) {
        return Ok(());
    }
    Err(format!(
        "project name {name:?}: expected a file name without a folder"
    ))
}

fn drafted_project(draft: &GuiProjectDraft) -> DesignProject {
    let settings = &draft.settings;
    let mut project = DesignProject::new(&draft.name, settings.workspace.trim());
    for library in &settings.libraries {
        project.add_library_path(library);
    }
    match settings.templates.trim() {
        "" => {}
        templates => project.add_template_path(templates),
    }
    match settings.design_data.trim() {
        "" => {}
        folder => project.set_design_data(folder),
    }
    project
}
