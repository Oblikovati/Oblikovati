// SPDX-License-Identifier: GPL-2.0-only
//! How the views draw: options of the person for all windows and documents. No modelling decision
//! reads them (#4405).

use crate::{Workspace, WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_part::DisplayDetail;
use oblikovati_storage::DocumentFiles;
use serde::{Deserialize, Serialize};

/// What the person chose for the picture. A value that the options file does not have is the usual
/// one.
///
/// # Example
/// ```
/// assert_eq!(oblikovati_workspace::ViewLooks::default().draw_precision, 0.5);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ViewLooks {
    /// How fine a view draws curved faces, from 0 to 1.
    pub draw_precision: f64,
}

impl Default for ViewLooks {
    fn default() -> Self {
        Self {
            draw_precision: DisplayDetail::USUAL_PRECISION,
        }
    }
}

impl ViewLooks {
    pub(crate) fn check(&self) -> Result<(), String> {
        if (0.0..=1.0).contains(&self.draw_precision) {
            return Ok(());
        }
        let precision = self.draw_precision;
        Err(format!(
            "draw precision {precision}: expected a number from 0 to 1"
        ))
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// How the views of all documents draw.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, ViewLooks, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(workspace.view_looks(), ViewLooks::default());
    /// ```
    pub fn view_looks(&self) -> ViewLooks {
        self.preferences().view_looks
    }

    /// Use other looks. No document has a change, thus the caller asks for the new picture.
    ///
    /// # Errors
    /// Returns the value that is out of its range; the looks then stay as they are.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, ViewLooks, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.keep_view_looks(ViewLooks { draw_precision: 2.0 }).is_err());
    /// ```
    pub fn keep_view_looks(&mut self, looks: ViewLooks) -> Result<(), WorkspaceError> {
        looks.check().map_err(WorkspaceError::Invalid)?;
        self.preferences_mut().view_looks = looks;
        Ok(())
    }
}

impl WorkspaceState {
    /// The limits of the meshes that the windows show.
    pub(crate) fn display_detail(&self) -> DisplayDetail {
        DisplayDetail::for_precision(self.preferences().view_looks.draw_precision)
    }
}
