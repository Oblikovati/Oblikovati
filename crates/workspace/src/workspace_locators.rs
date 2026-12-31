// SPDX-License-Identifier: GPL-2.0-only
//! The measurement locators of the part in front (#4405).

use crate::workspace::{Workspace, WorkspaceError};
use oblikovati_command_core::PanelValue;
use oblikovati_storage::DocumentFiles;

/// The view line, its visible parts, and the pick radius.
type Sight<'a> = ([[f64; 3]; 2], &'a [([f64; 2], bool)], [f64; 2]);

impl<F: DocumentFiles> Workspace<F> {
    /// The anchor at the cursor for the item `index` of the tool `command` with the changed fields of
    /// its panel. The other arguments are as in [`Self::pick_active_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let sight = ([[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]], [].as_slice(), [0.1, 0.0]);
    /// let picked = ws.pick_locator_anchor(("Inspect.MeasureRadius", 0, &[]), sight);
    /// assert!(picked.is_err(), "no part is open");
    /// ```
    pub fn pick_locator_anchor(
        &mut self,
        item: (&str, usize, &[(String, PanelValue)]),
        sight: Sight<'_>,
    ) -> Result<Option<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, part) = self.state.pickable_part(id)?;
        Ok(evaluated.pick_locator_anchor(part, item, sight)?)
    }
}
