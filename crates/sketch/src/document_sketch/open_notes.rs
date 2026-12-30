// SPDX-License-Identifier: GPL-2.0-only
//! What the user must know about the sketches of an opened file (#4430).

use super::DocumentSketches;
use oblikovati_foundation::Diagnostic;

/// The messages are about the file and not about the contents, thus they make no document different.
#[derive(Clone, Debug, Default)]
pub(super) struct OpenNotes(Vec<Diagnostic>);

impl PartialEq for OpenNotes {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl DocumentSketches {
    /// The changes that the open of the file made to its sketches, for example a pattern that is
    /// normal geometry now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// assert!(DocumentSketches::default().open_notes().is_empty());
    /// ```
    pub fn open_notes(&self) -> &[Diagnostic] {
        &self.open_notes.0
    }

    pub(crate) fn tell_when_open(&mut self, notes: Vec<Diagnostic>) {
        self.open_notes = OpenNotes(notes);
    }
}
