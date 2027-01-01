// SPDX-License-Identifier: GPL-2.0-only
//! How the views draw: options of the person for all windows and documents. No modelling decision
//! reads them (#4405).

use crate::{Workspace, WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_part::DisplayDetail;
use oblikovati_storage::DocumentFiles;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;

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
    /// Smooth the edges of the faces.
    pub smooth_faces: bool,
    /// The samples for each pixel of smooth faces.
    pub face_samples: i32,
    /// Smooth the lines.
    pub smooth_lines: bool,
    /// The samples for each pixel of smooth lines.
    pub line_samples: i32,
    /// The width of a curve in pixels.
    pub curve_width: f32,
    /// The width in pixels of the lines of a picked object.
    pub picked_width: f32,
}

/// The fewest samples that a graphics card smooths a pixel with.
const START_SAMPLES: i32 = 4;
const MOST_SAMPLES: i32 = 32;
const MOST_WIDTH: f32 = 20.0;

impl Default for ViewLooks {
    fn default() -> Self {
        Self {
            draw_precision: DisplayDetail::USUAL_PRECISION,
            smooth_faces: false,
            face_samples: START_SAMPLES,
            smooth_lines: false,
            line_samples: START_SAMPLES,
            curve_width: 2.0,
            picked_width: 3.0,
        }
    }
}

impl ViewLooks {
    pub(crate) fn check(&self) -> Result<(), String> {
        let samples = [self.face_samples, self.line_samples];
        let widths = [self.curve_width, self.picked_width];
        check_range("draw precision", &[self.draw_precision], [0.0, 1.0])?;
        check_range("samples", &samples, [1, MOST_SAMPLES])?;
        check_range("line widths", &widths, [1.0, MOST_WIDTH])
    }
}

fn check_range<T: PartialOrd + Debug>(
    name: &str,
    given: &[T],
    [low, high]: [T; 2],
) -> Result<(), String> {
    if given.iter().all(|it| (&low..=&high).contains(&it)) {
        return Ok(());
    }
    Err(format!(
        "{name} {given:?}: expected numbers from {low:?} to {high:?}"
    ))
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
    /// let looks = ViewLooks { draw_precision: 2.0, ..ViewLooks::default() };
    /// assert!(workspace.keep_view_looks(looks).is_err());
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
