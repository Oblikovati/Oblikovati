// SPDX-License-Identifier: GPL-2.0-only
//! The answers of the user to the warning about a conflict (#4433).

use super::window::RelationshipWindow;
use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiConflictAnswer, GuiConstraintDraft};
use oblikovati_workspace::{DocumentFiles, RelationshipChange};

impl<F: DocumentFiles> DesktopRuntime<F> {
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

    /// Go back to the inputs; the warning about a suppression has no inputs yet.
    fn edit_conflict(&mut self) -> Result<(), String> {
        let Some(window) = &mut self.frame.relationship else {
            return Ok(());
        };
        if window.draft.is_some() {
            window.asks = false;
            return Ok(());
        }
        match window.changes.first() {
            Some(RelationshipChange::Suppress(key, _)) => {
                let key = *key;
                self.edit_relationship(key)
            }
            _ => Ok(()),
        }
    }
}
