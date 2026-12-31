// SPDX-License-Identifier: GPL-2.0-only
//! The measurement locators of the part in front (#4405).

use crate::workspace::{Workspace, WorkspaceError};
use oblikovati_command_core::PanelValue;
use oblikovati_storage::DocumentFiles;

/// The view line, its visible parts, and the pick radius.
type Sight<'a> = ([[f64; 3]; 2], &'a [([f64; 2], bool)], [f64; 2]);

impl<F: DocumentFiles> Workspace<F> {
    /// The anchor at the cursor for the item `index` of the tool `command`. The other arguments
    /// are as in [`Self::pick_active_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let sight = ([[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]], [].as_slice(), [0.1, 0.0]);
    /// let picked = ws.pick_locator_anchor(("Inspect.MeasureRadius", 0), sight);
    /// assert!(picked.is_err(), "no part is open");
    /// ```
    pub fn pick_locator_anchor(
        &mut self,
        item: (&str, usize),
        sight: Sight<'_>,
    ) -> Result<Option<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, part) = self.state.pickable_part(id)?;
        Ok(evaluated.pick_locator_anchor(part, item, sight)?)
    }

    /// Add a locator as one step of the history, and return its ID. The arguments are as in
    /// `PartDocument::add_locator`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let added = ws.add_locator("Inspect.MeasureRadius", &[], &[], [0.0, 0.0, -1.0]);
    /// assert!(added.is_err(), "no part is open");
    /// ```
    pub fn add_locator(
        &mut self,
        command: &str,
        anchors: &[String],
        options: &[(String, PanelValue)],
        view: [f64; 3],
    ) -> Result<u64, WorkspaceError> {
        let part = self.picked_part()?;
        let added = self.edit_part(part, "Add Locator", |part| {
            part.add_locator(command, anchors, options, view)
        });
        Ok(added?.0)
    }
}
