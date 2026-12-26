// SPDX-License-Identifier: GPL-2.0-only
//! Locations of the views in the active drawing, for hosts that do not link the drawing crate.
use crate::{DocumentFiles, OpenDocument, Workspace};
use oblikovati_api::types::DrawingViewType;

/// The place of one view in its drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingViewLocation {
    /// The view name, which is unique in the drawing.
    pub name: String,
    /// The view type of the public API.
    pub kind: DrawingViewType,
    /// Zero-based sheet index.
    pub sheet_index: usize,
    /// Zero-based view index in the sheet.
    pub view_index: usize,
    /// The letter of a section or a detail; the name of a different view.
    pub identifier: String,
    /// The changes of the view, for example its breaks, without their lines on the sheet.
    pub items: Vec<oblikovati_foundation::SheetItem>,
    /// One-based position in the drawing, counted through all sheets.
    pub ordinal: u64,
}

impl<F: DocumentFiles> Workspace<F> {
    /// All views of the active drawing in sheet order, or `None` when no drawing is active.
    ///
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.active_drawing_views().is_none());
    /// ```
    pub fn active_drawing_views(&self) -> Option<Vec<DrawingViewLocation>> {
        let session = self.active_document().and_then(OpenDocument::as_drawing)?;
        let sheets = session.document().sheets().iter().enumerate();
        let views = sheets.flat_map(|(sheet_index, sheet)| {
            let views = sheet.views.iter().enumerate();
            views.map(move |(view_index, view)| (sheet_index, view_index, view))
        });
        let located = (1..).zip(views);
        Some(
            located
                .map(
                    |(ordinal, (sheet_index, view_index, view))| DrawingViewLocation {
                        name: view.name.clone(),
                        identifier: view.display_identifier().to_owned(),
                        items: view.items(),
                        kind: view.kind,
                        sheet_index,
                        view_index,
                        ordinal,
                    },
                )
                .collect(),
        )
    }
}
