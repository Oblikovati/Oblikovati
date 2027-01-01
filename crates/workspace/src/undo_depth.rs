// SPDX-License-Identifier: GPL-2.0-only
//! The number of edits that the user can undo in each document (#4405).

use crate::{Workspace, workspace_state::WorkspaceState};
use oblikovati_storage::DocumentFiles;
use std::ops::RangeInclusive;

const DEPTHS: RangeInclusive<usize> = 1..=1000;

impl WorkspaceState {
    /// A smaller depth removes the oldest edits of the open documents at once.
    pub(crate) fn set_undo_depth(&mut self, depth: usize) -> Result<(), String> {
        if !DEPTHS.contains(&depth) {
            let [low, high] = [DEPTHS.start(), DEPTHS.end()];
            return Err(format!("Undo Depth {depth}: expected {low} to {high}"));
        }
        self.preferences_mut().options.undo_depth = depth;
        for document in self.documents.values_mut() {
            document.set_undo_depth(depth);
        }
        Ok(())
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// Change how many edits the user can undo, in the open documents and in the next ones.
    ///
    /// # Errors
    /// Returns the limits when `depth` is not between them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.set_undo_depth(10).unwrap();
    /// assert_eq!(ws.preferences().options.undo_depth, 10);
    /// assert!(ws.set_undo_depth(0).is_err());
    /// ```
    pub fn set_undo_depth(&mut self, depth: usize) -> Result<(), String> {
        self.state.set_undo_depth(depth)
    }
}
