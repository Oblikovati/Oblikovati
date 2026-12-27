// SPDX-License-Identifier: GPL-2.0-only
//! Drawings that keep their views as they are when their models change (#4422).

use super::DesktopRuntime;
use oblikovati_api::wire::OpenDocumentArgs;
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a drawing and hold the updates of its views, until the user changes Defer Updates in
    /// its Document Settings.
    pub(super) fn open_deferred_drawing(&mut self, path: &str) -> Result<(), String> {
        let before = self.workspace.active_document_id();
        self.open_document_shell_action(&OpenDocumentArgs {
            full_document_name: path.to_owned(),
            visible: true,
            ..OpenDocumentArgs::default()
        });
        if self.workspace.active_document_id() == before {
            // The open told its own cause; an open drawing in front keeps its state.
            return Err(self.status_message.clone());
        }
        let drawing = self.active_drawing();
        let drawing =
            drawing.ok_or_else(|| format!("open {path:?} deferred: expected a drawing"))?;
        self.frame.deferred_drawings.insert(drawing);
        Ok(())
    }

    /// Whether the drawing in front holds its updates; nothing when no drawing is in front.
    pub(super) fn drawing_defers_updates(&self) -> Option<bool> {
        let drawing = self.active_drawing()?;
        Some(self.frame.deferred_drawings.contains(&drawing))
    }

    pub(super) fn set_drawing_defers_updates(&mut self, on: bool) {
        let Some(drawing) = self.active_drawing() else {
            return;
        };
        if on {
            self.frame.deferred_drawings.insert(drawing);
        } else {
            self.frame.deferred_drawings.remove(&drawing);
        }
    }

    pub(super) fn apply_deferred_drawing(&self, commands: &mut GuiCommandState) {
        commands.drawing_updates_deferred = self.drawing_defers_updates() == Some(true);
    }

    /// A view or an associated annotation needs the model, which a deferred drawing does not read.
    pub(super) fn refuse_deferred_command(&self, id: &str) -> Result<(), String> {
        let holds = self.drawing_defers_updates() == Some(true);
        if !holds || !oblikovati_gui::drawing_command_needs_model(id) {
            return Ok(());
        }
        Err(format!(
            "{id}: expected a drawing that updates its views, got deferred updates; \
             clear Defer Updates in Document Settings"
        ))
    }

    pub(super) fn forget_closed_deferred_drawings(&mut self) {
        let documents = self.workspace.documents();
        let is_open = |id: &u64| documents.keys().any(|open| open.raw() == *id);
        self.frame.deferred_drawings.retain(is_open);
    }
}
