// SPDX-License-Identifier: GPL-2.0-only
//! The commands in the browser menu of one component of the open assembly (#4433).

use super::WireRequest;
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::wire::*;
use oblikovati_foundation::ApplicationPrompt;
use oblikovati_gui::{GuiBrowserChoice, GuiOccurrencePath};
use oblikovati_workspace::DocumentFiles;

/// A change of the suppression that waits for the answer to its notice.
pub(in crate::runtime) struct WaitingSuppression {
    document: u64,
    component: u64,
    suppressed: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn run_component_choice(
        &mut self,
        document: u64,
        choice: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        use GuiBrowserChoice as C;
        Some(match choice {
            C::EditOccurrence(path) => self.edit_browser_component(path),
            C::OpenOccurrence(path) => self.open_occurrence_doc(path),
            C::OccurrenceProperties(path) => self.open_occurrence_props(path),
            C::CopyOccurrence(path) => self.start_with_component(document, path, "Assembly.Copy"),
            C::FreeMoveOccurrence(path) => {
                self.start_with_component(document, path, "Assembly.FreeMove")
            }
            _ => return self.run_component_secondary_choice(document, choice),
        })
    }

    fn run_component_secondary_choice(
        &mut self,
        document: u64,
        choice: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        use GuiBrowserChoice as C;
        Some(match choice {
            C::OccurrenceFolder(path) => self.open_component_folder(path),
            C::DeleteOccurrence(path) => self.delete_component(path),
            C::SetOccurrenceSuppressed { path, suppressed } => {
                self.ask_suppression(document, path, *suppressed)
            }
            C::PartSelectOtherChoose(index) => self.choose_select_other(*index),
            C::PartSelectOtherDismiss => self.dismiss_select_other(),
            _ => return None,
        })
    }

    fn open_occurrence_doc(&mut self, path: &GuiOccurrencePath) -> Result<(), String> {
        let id = self.occurrence_id(path)?;
        self.open_document_of_component(id)
    }

    fn open_occurrence_props(&mut self, path: &GuiOccurrencePath) -> Result<(), String> {
        let id = self.occurrence_id(path)?;
        self.open_component_properties(path, id)
    }

    fn dismiss_select_other(&mut self) -> Result<(), String> {
        self.close_select_other();
        Ok(())
    }

    fn start_with_component(
        &mut self,
        document: u64,
        path: &GuiOccurrencePath,
        command: &str,
    ) -> Result<(), String> {
        let item = format!("occurrence/{}", self.occurrence_id(path)?);
        self.click_row(document, item, ClickMode::Replace)?;
        self.start_command(command)
    }

    fn open_component_folder(&mut self, path: &GuiOccurrencePath) -> Result<(), String> {
        let component = self.occurrence_id(path)?;
        let document = self.workspace.document_of_component(component);
        let document = document.map_err(|cause| cause.to_string())?;
        let document = document.ok_or_else(|| {
            format!("component {component}: expected a component with a loaded document")
        })?;
        self.open_document_folder(document.raw())
    }

    fn delete_component(&mut self, path: &GuiOccurrencePath) -> Result<(), String> {
        let id = self.occurrence_id(path)?;
        let args = RemoveOccurrenceArgs { id };
        self.run_request(&WireRequest::new(METHOD_ASSEMBLY_REMOVE, &args)?)?;
        self.clear_model_items();
        Ok(())
    }

    fn ask_suppression(
        &mut self,
        document: u64,
        path: &GuiOccurrencePath,
        suppressed: bool,
    ) -> Result<(), String> {
        let change = WaitingSuppression {
            document,
            component: self.occurrence_id(path)?,
            suppressed,
        };
        if self.should_suppress_prompt(ApplicationPrompt::SuppressComponent) {
            return self.suppress_component(&change);
        }
        self.frame.waiting_suppression = Some(change);
        Ok(())
    }

    /// The user can come from another document to the answer, thus the document is checked again.
    pub(in crate::runtime) fn answer_suppression(&mut self, accepted: bool) {
        let waiting = self.frame.waiting_suppression.take();
        let Some(change) = waiting.filter(|_| accepted) else {
            return;
        };
        if let Err(reason) = self.suppress_component(&change) {
            self.status_message = reason;
        }
    }

    fn suppress_component(&mut self, change: &WaitingSuppression) -> Result<(), String> {
        self.require_active(change.document)?;
        let args = SuppressOccurrenceArgs {
            id: change.component,
            suppressed: change.suppressed,
        };
        self.run_request(&WireRequest::new(METHOD_ASSEMBLY_SUPPRESS, &args)?)
    }
}
