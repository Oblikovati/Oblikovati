// SPDX-License-Identifier: GPL-2.0-only
//! The component that a drawing layout shows: the question before Create, and the drawing after
//! the answer (#4429).

use super::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::wire::{METHOD_DRAWING_SET_MODEL_REFERENCE, SetModelReferenceArgs};
use oblikovati_foundation::{ApplicationPrompt, DocumentKind};
use oblikovati_gui::{
    GuiLayoutAnswer, GuiProjectTemplate, GuiSheetNotice, OUTDATED_COMPONENT_TITLE,
};
use oblikovati_workspace::{DocumentFiles, OpenDocument};
use std::path::{Path, PathBuf};

/// The open question: the layout, and the file of the component that the dialog shows.
pub(super) struct LayoutQuestion {
    template: GuiProjectTemplate,
    component: Option<PathBuf>,
}

fn is_component(document: &OpenDocument) -> bool {
    matches!(document.kind(), DocumentKind::Part | DocumentKind::Assembly)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The file in the open dialog; an empty name when no component is proposed.
    pub(super) fn shown_layout_file(&self) -> Option<String> {
        let question = self.frame.layout_question.as_ref()?;
        let file = question.component.as_deref().map(Path::to_string_lossy);
        Some(file.unwrap_or_default().into_owned())
    }

    /// Propose the document in front. A drawing finds its model by the file, thus a document
    /// without a file is not proposed.
    pub(super) fn ask_layout_component(&mut self, template: &GuiProjectTemplate) {
        let front = self.workspace.active_document();
        let front = front.filter(|document| is_component(document));
        self.frame.layout_question = Some(LayoutQuestion {
            template: template.clone(),
            component: front.and_then(OpenDocument::path).map(Path::to_path_buf),
        });
    }

    pub(super) fn answer_layout_component(
        &mut self,
        answer: GuiLayoutAnswer,
    ) -> Result<(), String> {
        match answer {
            GuiLayoutAnswer::Browse => {
                self.frame.drawing_prompt.chooses_model = true;
                Ok(())
            }
            GuiLayoutAnswer::Accept => self.create_layout_drawing(),
            GuiLayoutAnswer::Cancel => {
                self.frame.layout_question = None;
                self.status_message = "Ready".into();
                Ok(())
            }
        }
    }

    /// The file of the Open dialog replaces the proposed component; `false` when no layout waits.
    pub(super) fn give_layout_file(&mut self, file: &str) -> bool {
        let Some(question) = &mut self.frame.layout_question else {
            return false;
        };
        question.component = Some(file.into());
        self.frame.drawing_prompt.chooses_model = false;
        true
    }

    /// A component that cannot open keeps the question, thus the user can select another one.
    fn create_layout_drawing(&mut self) -> Result<(), String> {
        let question = self.frame.layout_question.as_ref();
        let question = question.ok_or("layout: expected an open question, got none")?;
        let file = question.component.clone();
        let file = file.ok_or("layout: expected the file of a component, got no file")?;
        let template = question.template.clone();
        let full_document_name = self.open_layout_component(&file)?;
        let outdated = self.outdated_component(&full_document_name);
        self.frame.layout_question = None;
        self.create_from_project_template(&template)?;
        let model = SetModelReferenceArgs { full_document_name };
        self.request_reply(&WireRequest::new(
            METHOD_DRAWING_SET_MODEL_REFERENCE,
            &model,
        )?)?;
        self.sync_display_from_workspace()?;
        self.tell_outdated_component(outdated);
        Ok(())
    }

    /// The name of the component when a changed parameter waits for an update.
    fn outdated_component(&self, file: &str) -> Option<String> {
        let mut documents = self.workspace.documents().iter();
        let (id, _) = documents.find(|(_, document)| document.path() == Some(Path::new(file)))?;
        let name = Path::new(file).file_stem()?.to_string_lossy();
        let waits = self.workspace.waits_for_update(*id);
        waits.then(|| name.into_owned())
    }

    fn tell_outdated_component(&mut self, component: Option<String>) {
        let Some(name) = component else {
            return;
        };
        if self.should_suppress_prompt(ApplicationPrompt::OutdatedComponent) {
            return;
        }
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: OUTDATED_COMPONENT_TITLE,
            text: format!(
                "{name} needs an update. The drawing shows the model as it is now, not updated."
            ),
            answer: "OK",
        });
    }

    /// The views read an open model. Return its file name as the document has it.
    fn open_layout_component(&mut self, file: &Path) -> Result<String, String> {
        let documents = self.workspace.documents();
        let is_open = |document: &OpenDocument| document.path() == Some(file);
        if !documents.iter().any(|(_, document)| is_open(document)) {
            self.open_workspace_document(file, false)?;
        }
        let mut documents = self.workspace.documents().iter();
        let found = documents.find(|(_, document)| is_open(document));
        // The workspace can keep a different spelling of the name, but it shows the opened file.
        let found = found.map(|(_, document)| document);
        let component = found.or_else(|| self.workspace.active_document());
        let component = component.filter(|document| is_component(document));
        let name = component.and_then(OpenDocument::path);
        let name =
            name.ok_or_else(|| format!("layout {file:?}: expected a part or an assembly"))?;
        Ok(name.to_string_lossy().into_owned())
    }
}

#[cfg(test)]
#[path = "tests/layout_component_tests.rs"]
mod tests;
