// SPDX-License-Identifier: GPL-2.0-only
//! The changes that can have a conflict, and the answers of the user to its warning (#4433).

use super::window::RelationshipWindow;
use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiConflictAnswer, GuiConstraintDraft};
use oblikovati_workspace::{DocumentFiles, RelationshipChange, RelationshipKey};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A relationship that comes back can conflict with the others, thus the user decides.
    pub(super) fn suppress_relationship(
        &mut self,
        key: RelationshipKey,
        suppressed: bool,
    ) -> Result<(), String> {
        let change = RelationshipChange::Suppress(key, suppressed);
        if suppressed {
            return self.change_relationship("Suppress", &change);
        }
        self.change_or_ask("Suppress", change, "Undo this change to suppression status")
    }

    /// Make a change of the browser menu; the user decides about one with a conflict.
    pub(super) fn change_or_ask(
        &mut self,
        label: &str,
        change: RelationshipChange,
        undo: &'static str,
    ) -> Result<(), String> {
        let assembly = self
            .workspace
            .active_document_id()
            .ok_or_else(|| format!("{label}: expected an open assembly, got none"))?;
        let solved = self
            .workspace
            .preview_relationship(assembly, &change)
            .map_err(|cause| cause.to_string())?;
        if solved.conflicts.is_empty() {
            return self.change_relationship(label, &change);
        }
        self.open_conflict_warning(assembly, change, Some(undo));
        Ok(())
    }

    pub(super) fn open_conflict_warning(
        &mut self,
        assembly: oblikovati_foundation::DocumentId,
        change: RelationshipChange,
        undo: Option<&'static str>,
    ) {
        self.frame.relationship = Some(RelationshipWindow {
            assembly: Some(assembly),
            changes: vec![change],
            asks: true,
            undo,
            ..RelationshipWindow::default()
        });
    }

    pub(super) fn answer_conflict(&mut self, answer: GuiConflictAnswer) -> Result<(), String> {
        match answer {
            GuiConflictAnswer::Edit => self.edit_conflict(),
            GuiConflictAnswer::Accept => self.store_relationships(),
            GuiConflictAnswer::Cancel => {
                self.cancel_conflict();
                Ok(())
            }
            GuiConflictAnswer::Diagnose => self.diagnose_conflict(),
        }
    }

    /// After Apply the window stays for the next relationship, and after OK it closes.
    fn cancel_conflict(&mut self) {
        let window = self.frame.relationship.take();
        self.status_message = "Ready".into();
        if let Some(window) = window {
            self.reopen_after_apply(window);
        }
    }

    pub(super) fn reopen_after_apply(&mut self, window: RelationshipWindow) {
        if let Some(draft) = window.draft.filter(|_| window.keeps_open) {
            let empty = GuiConstraintDraft {
                sides: Default::default(),
                name: String::new(),
                active: 0,
                ..draft
            };
            self.open_relationship_window(None, empty);
        }
    }

    /// Go back to the inputs; the warning about a change of the browser has no inputs yet.
    fn edit_conflict(&mut self) -> Result<(), String> {
        let Some(window) = &mut self.frame.relationship else {
            return Ok(());
        };
        if window.draft.is_some() {
            window.asks = false;
            return Ok(());
        }
        match window.changes.first() {
            Some(RelationshipChange::Suppress(key, _) | RelationshipChange::Guard(key, _)) => {
                let key = *key;
                self.edit_relationship(key)
            }
            _ => Ok(()),
        }
    }
}
