// SPDX-License-Identifier: GPL-2.0-only
//! Finish Sketch as a step of Undo and Redo (#4430). The document does not change when the user
//! leaves a sketch, thus its history has no entry for it. The window keeps the place in the
//! history at which the user left the sketch.

use super::{DesktopRuntime, edited_sketch::EditedSketch};
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const LABEL: &str = "Finish Sketch";

/// One press of Finish Sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FinishStep {
    left: EditedSketch,
    /// The last change of the document before the user left the sketch.
    after: Option<u64>,
    /// The number of the next new change at the time of Undo; `None` when it is not undone. A
    /// new change makes the number larger, and then Redo has nothing to do.
    undone_at: Option<u64>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Remember that the user left the sketch `left` of the active document now.
    pub(super) fn note_finished_sketch(&mut self, left: Option<EditedSketch>) {
        let front = self.workspace.active_document_id();
        let left = left.filter(|left| Some(left.document) == front);
        let Some((left, (after, _))) = left.zip(self.workspace.history_place()) else {
            return;
        };
        let steps = &mut self.frame.finished_sketches;
        steps.retain(|step| step.left.document != left.document || step.after != after);
        steps.push(FinishStep {
            left,
            after,
            undone_at: None,
        });
    }

    /// Open the sketch again when Finish Sketch is the last step. False when it is not.
    pub(super) fn undo_finished_sketch(&mut self) -> Result<bool, String> {
        let Some(index) = self
            .finish_at_place(false)
            .filter(|_| self.active_sketch().is_none())
        else {
            return Ok(false);
        };
        let next = self.workspace.history_place().map(|(_, next)| next);
        let step = &mut self.frame.finished_sketches[index];
        step.undone_at = next;
        let left = step.left;
        self.edit_sketch(left.document.raw(), left.sketch)?;
        Ok(true)
    }

    /// Leave the sketch again when Finish Sketch is the next step. False when it is not.
    pub(super) fn redo_finished_sketch(&mut self) -> bool {
        let next = self.finish_at_place(true);
        let left = next.map(|index| self.frame.finished_sketches[index].left);
        let is_open = left.is_some() && self.frame.edited_sketch == left;
        if is_open {
            self.finish_active_sketch_shell_action();
        }
        is_open
    }

    /// Redo came to the place at which the user left a sketch: the sketch was open there.
    pub(super) fn follow_redone_change(&mut self) -> Result<(), String> {
        let Some(index) = self.finish_at_place(true) else {
            return Ok(());
        };
        let left = self.frame.finished_sketches[index].left;
        if self.frame.edited_sketch == Some(left) {
            return Ok(());
        }
        self.edit_sketch(left.document.raw(), left.sketch)
    }

    /// Undo and Redo of the window must be available for Finish Sketch too.
    pub(super) fn apply_finish_history(&self, commands: &mut GuiCommandState) {
        if self.active_sketch().is_none() && self.finish_at_place(false).is_some() {
            commands.undo_labels.push(LABEL.into());
            commands.undo_label = Some(LABEL.into());
        }
        let next = self.finish_at_place(true);
        let next = next.map(|index| self.frame.finished_sketches[index].left);
        if next.is_some() && self.frame.edited_sketch == next {
            commands.redo_label = Some(LABEL.into());
        }
    }

    /// The step at the current place of the history, undone or not.
    fn finish_at_place(&self, undone: bool) -> Option<usize> {
        let document = self.workspace.active_document_id()?;
        let (last, next) = self.workspace.history_place()?;
        let wanted = undone.then_some(next);
        let mut steps = self.frame.finished_sketches.iter();
        steps.position(|step| {
            step.left.document == document && step.after == last && step.undone_at == wanted
        })
    }
}
