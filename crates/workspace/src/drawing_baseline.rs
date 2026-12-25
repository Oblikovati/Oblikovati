// SPDX-License-Identifier: GPL-2.0-only
//! Dimensions of the sheet in front that start at one origin (#4434).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_drawing::{BaselineLayout, DrawingCommandSlice, DrawingModels};

/// The two measured points of a new dimension, and the middle of its line.
type PlacedLine = ([[f64; 2]; 2], [f64; 2]);

impl<F: DocumentFiles> Workspace<F> {
    /// Add a dimension from the first point to each other one, as one step of the undo. The result
    /// is the names of the dimensions.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{BaselineLayout, MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let points = [[0.0, 0.0], [0.0, 9.0]];
    /// let added = workspace.place_baseline(&BaselineLayout::default(), points[0], &points);
    /// assert!(added.is_err(), "no drawing is open");
    /// ```
    pub fn place_baseline(
        &mut self,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Result<Vec<String>, WorkspaceError> {
        let drawing = self.drawing_in_front()?.clone();
        let no_document = || WorkspaceError::NotFound("baseline dimensions: no document".into());
        let id = self.state.active_document_id().ok_or_else(no_document)?;
        let open = self.state.drawing_models(id, &drawing)?;
        let mut names = Vec::new();
        self.change_sheet_in_front("Baseline Dimensions", |drawing| {
            names = DrawingCommandSlice::place_baseline(
                drawing,
                &open.models(),
                layout,
                origin,
                points,
            )?;
            Ok(())
        })?;
        Ok(names)
    }

    /// The lines that [`Self::place_baseline`] would add, for a preview; none when it would fail.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{BaselineLayout, MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let lines = workspace.baseline_preview(&BaselineLayout::default(), [0.0; 2], &[[0.0, 9.0]]);
    /// assert!(lines.is_empty(), "no drawing is open");
    /// ```
    pub fn baseline_preview(
        &self,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Vec<PlacedLine> {
        let Ok(drawing) = self.drawing_in_front() else {
            return Vec::new();
        };
        let mut copy = drawing.clone();
        // The lines do not need the model, thus the preview does not evaluate it.
        let models = DrawingModels::default();
        let added = DrawingCommandSlice::place_baseline(&mut copy, &models, layout, origin, points);
        let names = added.unwrap_or_default();
        let dimensions = copy.dimensions_on_sheet(copy.active_sheet());
        let added = dimensions.iter().filter(|dim| names.contains(&dim.name));
        added
            .map(|dim| {
                (
                    [dim.anchor_start_mm, dim.anchor_end_mm],
                    dim.text_position_mm,
                )
            })
            .collect()
    }
}
