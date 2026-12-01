// SPDX-License-Identifier: GPL-2.0-only

use super::*;

impl DocumentEditHistory {
    /// List committed labels oldest first; example: `history.undo_labels()`.
    pub fn undo_labels(&self) -> Vec<&str> {
        self.done.iter().map(|step| step.label.as_str()).collect()
    }

    /// List undone labels in redo order; example: `history.redo_labels()`.
    pub fn redo_labels(&self) -> Vec<&str> {
        self.undone
            .iter()
            .rev()
            .map(|step| step.label.as_str())
            .collect()
    }

    /// Inspect the committed cursor even during an edit; example: `history.committed_undo_label()` for controls.
    pub fn committed_undo_label(&self) -> Option<&str> {
        self.done.last().map(|step| step.label.as_str())
    }
    /// Inspect the next committed redo even during an edit; example: `history.committed_redo_label()` for controls.
    pub fn committed_redo_label(&self) -> Option<&str> {
        self.undone.last().map(|step| step.label.as_str())
    }

    /// Restore the latest committed snapshot; example: `let label = history.undo()?;`.
    pub fn undo(&mut self) -> Result<String, HistoryError> {
        self.undo_label()?;
        let generation = self.next_generation()?;
        let step = self.done.pop().ok_or(HistoryError::Empty("undo"))?;
        self.current = step.before.clone();
        self.generation.store(generation, Ordering::Release);
        let label = step.label.clone();
        self.undone.push(step);
        Ok(label)
    }

    /// Reapply the most recently undone snapshot; example: `let label = history.redo()?;`.
    pub fn redo(&mut self) -> Result<String, HistoryError> {
        self.redo_label()?;
        let generation = self.next_generation()?;
        let step = self.undone.pop().ok_or(HistoryError::Empty("redo"))?;
        self.current = step.after.clone();
        self.generation.store(generation, Ordering::Release);
        let label = step.label.clone();
        self.done.push(step);
        Ok(label)
    }

    /// Validate an undo before notifying observers; example: `history.undo_label()?`.
    pub fn undo_label(&self) -> Result<&str, HistoryError> {
        self.require_closed()?;
        self.next_generation()?;
        self.committed_undo_label()
            .ok_or(HistoryError::Empty("undo"))
    }

    /// Validate a redo before notifying observers; example: `history.redo_label()?`.
    pub fn redo_label(&self) -> Result<&str, HistoryError> {
        self.require_closed()?;
        self.next_generation()?;
        self.committed_redo_label()
            .ok_or(HistoryError::Empty("redo"))
    }

    /// Discard any pending redo steps when entering a new edit command.
    pub fn clear_redo(&mut self) {
        self.undone.clear();
    }

    pub(super) fn require_closed(&self) -> Result<(), HistoryError> {
        if let Some(frame) = self.open.last() {
            return Err(HistoryError::Open(frame.token.clone()));
        }
        Ok(())
    }
}
