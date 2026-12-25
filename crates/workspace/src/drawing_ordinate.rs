// SPDX-License-Identifier: GPL-2.0-only
//! Ordinate dimensions of the sheet in front (#4434).

use crate::drawing_models::OpenModels;
use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_drawing::{BaselineLayout, DrawingCommandSlice, DrawingDocument};

/// Labels of a menu with their state.
type Checks = Vec<(&'static str, bool)>;

impl<F: DocumentFiles> Workspace<F> {
    /// Add a label for the origin and for each point, as one step of the undo. The result is the
    /// names of the new dimensions.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{BaselineLayout, MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.place_ordinates(&BaselineLayout::default(), [0.0; 2], &[]).is_err(), "no drawing is open");
    /// ```
    pub fn place_ordinates(
        &mut self,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Result<Vec<String>, WorkspaceError> {
        let (_, open) = self.drawing_with_models()?;
        let mut names = Vec::new();
        self.change_sheet_in_front("Ordinate Dimensions", |drawing| {
            let models = open.models();
            names = DrawingCommandSlice::place_ordinates(drawing, &models, layout, origin, points)?;
            Ok(())
        })?;
        Ok(names)
    }

    /// The labels that [`Self::place_ordinates`] would add: their leader and their text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{BaselineLayout, MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.ordinate_preview(&BaselineLayout::default(), [0.0; 2], &[]).is_empty(), "no drawing is open");
    /// ```
    pub fn ordinate_preview(
        &self,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Vec<(Vec<[f64; 2]>, String)> {
        let Ok(drawing) = self.drawing_in_front() else {
            return Vec::new();
        };
        DrawingCommandSlice::ordinate_preview(drawing, layout, origin, points)
    }

    /// The drawing in front and the models as they are now.
    pub(crate) fn drawing_with_models(
        &mut self,
    ) -> Result<(DrawingDocument, OpenModels), WorkspaceError> {
        let drawing = self.drawing_in_front()?.clone();
        let missing = || WorkspaceError::NotFound("dimensions: no document".into());
        let id = self.state.active_document_id().ok_or_else(missing)?;
        let open = self.state.drawing_models(id, &drawing)?;
        Ok((drawing, open))
    }

    /// The view and the position of the origin indicator near a point of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.ordinate_origin_near([0.0; 2], 5.0).is_none(), "no drawing is open");
    /// ```
    pub fn ordinate_origin_near(
        &mut self,
        at: [f64; 2],
        reach_mm: f64,
    ) -> Option<(String, [f64; 2])> {
        let (drawing, open) = self.drawing_with_models().ok()?;
        DrawingCommandSlice::ordinate_origin_near(&drawing, &open.models(), at, reach_mm)
    }

    /// The options and the precisions of the menu of an ordinate dimension.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.ordinate_menu("Ord1").is_none(), "no drawing is open");
    /// ```
    pub fn ordinate_menu(&self, name: &str) -> Option<(Checks, Checks)> {
        DrawingCommandSlice::ordinate_menu(self.drawing_in_front().ok()?, name)
    }

    /// The layout and the origin that a new member of an ordinate set continues.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.ordinate_layout("Ord1").is_none(), "no drawing is open");
    /// ```
    pub fn ordinate_layout(&mut self, name: &str) -> Option<(BaselineLayout, [f64; 2])> {
        let (drawing, open) = self.drawing_with_models().ok()?;
        DrawingCommandSlice::ordinate_layout(&drawing, &open.models(), name)
    }

    /// The options of a set that is not on the sheet yet, with the rows that the user turned.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let rows = Workspace::<MemoryDocumentFiles>::new_ordinate_options(&[]);
    /// assert!(rows.contains(&("Reverse Direction", false)));
    /// ```
    pub fn new_ordinate_options(turned: &[String]) -> Checks {
        DrawingCommandSlice::new_ordinate_options(turned)
    }

    /// Choose a row of [`Self::ordinate_menu`] for a dimension and for all members of its set.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.choose_for_ordinates("Ord1", "0").is_err(), "no drawing is open");
    /// ```
    pub fn choose_for_ordinates(&mut self, name: &str, row: &str) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front(row, |drawing| {
            DrawingCommandSlice::choose_for_ordinates(drawing, name, row)
        })
    }
}
