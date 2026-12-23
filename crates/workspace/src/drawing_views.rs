// SPDX-License-Identifier: GPL-2.0-only
//! Locations of the views in the active drawing, for hosts that do not link the drawing crate.
use crate::{
    DocumentFiles, OpenDocument, Workspace, host::resolve_drawing_source_part,
    types::WorkspaceError, workspace_state::WorkspaceState,
};
use oblikovati_api::types::DrawingViewType;
use oblikovati_drawing::{DrawingCommandSlice, ProjectedDrawingView};
use oblikovati_foundation::{Defect, DocumentId, SheetScene};

/// The place of one view in its drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingViewLocation {
    /// The view name, which is unique in the drawing.
    pub name: String,
    /// The view type of the public API.
    pub kind: DrawingViewType,
    /// Zero-based sheet index.
    pub sheet_index: usize,
    /// Zero-based view index in the sheet.
    pub view_index: usize,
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
                        kind: view.kind,
                        sheet_index,
                        view_index,
                        ordinal,
                    },
                )
                .collect(),
        )
    }

    /// All that the active sheet of the active drawing shows now, from the current model; `None`
    /// when no drawing is active. A model that cannot be shown is a defect of the scene.
    ///
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.active_sheet_scene().unwrap().is_none());
    /// ```
    pub fn active_sheet_scene(&mut self) -> Result<Option<SheetScene>, WorkspaceError> {
        let active = self
            .active_document()
            .filter(|doc| doc.as_drawing().is_some());
        let Some(id) = active.map(OpenDocument::id) else {
            return Ok(None);
        };
        sheet_scene(&mut self.state, id).map(Some)
    }
}

fn sheet_scene(state: &mut WorkspaceState, id: DocumentId) -> Result<SheetScene, WorkspaceError> {
    let part = resolve_drawing_source_part(state, id);
    let part = part.map_err(|cause| WorkspaceError::Invalid(cause.to_string()))?;
    let (views, defect) = shown_views(state, id);
    let drawing = state.require_drawing(id)?.document();
    let mut scene = DrawingCommandSlice::sheet_scene(drawing, &views, part.as_deref())?;
    scene.defects.extend(defect);
    Ok(scene)
}

fn shown_views(
    state: &mut WorkspaceState,
    id: DocumentId,
) -> (Vec<ProjectedDrawingView>, Option<Defect>) {
    let shown = evaluate_new_assembly(state, id).and_then(|()| state.project_drawing(id));
    match shown {
        Ok(views) => (views, None),
        Err(cause) => {
            let expected = "views that show the model of the drawing";
            let defect = Defect::new(
                "drawing.views",
                id.raw().to_string(),
                cause.to_string(),
                expected,
            );
            (Vec::new(), Some(defect))
        }
    }
}

/// The first drawing of an assembly can be older than the first evaluation of the assembly.
fn evaluate_new_assembly(state: &mut WorkspaceState, id: DocumentId) -> Result<(), WorkspaceError> {
    let Some(source) = state.dependencies().primary_source_of(id) else {
        return Ok(());
    };
    let model = state.document(source).and_then(OpenDocument::as_assembly);
    if model.is_some() && state.dependencies().assembly_snapshot(source).is_none() {
        state.evaluate_assembly(source)?;
    }
    Ok(())
}
