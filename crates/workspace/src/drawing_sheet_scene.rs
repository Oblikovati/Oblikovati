// SPDX-License-Identifier: GPL-2.0-only
//! What the active sheet of an open drawing shows, for hosts that display it (#4399, #4421).

use crate::{
    DocumentFiles, OpenDocument, Workspace, WorkspaceDependencies, WorkspaceError,
    host::resolve_drawing_source_part, workspace_state::WorkspaceState,
};
use oblikovati_drawing::{DrawingCommandSlice, ProjectedDrawingView};
use oblikovati_foundation::{Defect, DocumentId, SheetScene};
use std::collections::BTreeSet;

impl<F: DocumentFiles> Workspace<F> {
    /// All that the active sheet of the drawing `id` shows now, from the current model. The
    /// drawing can be behind another document. A model that cannot be shown is a defect.
    ///
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(workspace.drawing_sheet_scene(missing).is_err());
    /// ```
    pub fn drawing_sheet_scene(&mut self, id: DocumentId) -> Result<SheetScene, WorkspaceError> {
        sheet_scene(&mut self.state, id)
    }

    /// Changes when the drawing `id` or a document that it shows changes, directly or through an
    /// assembly.
    ///
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert_eq!(workspace.drawing_sheet_revision(missing), None);
    /// ```
    pub fn drawing_sheet_revision(&self, id: DocumentId) -> Option<Vec<(u64, u64)>> {
        self.document(id).and_then(OpenDocument::as_drawing)?;
        let shown = shown_documents(self.state.dependencies(), id);
        let documents = shown.into_iter().filter_map(|id| self.document(id));
        Some(
            documents
                .map(|document| (document.id().raw(), document.generation()))
                .collect(),
        )
    }
}

fn shown_documents(links: &WorkspaceDependencies, id: DocumentId) -> BTreeSet<DocumentId> {
    let edges = links.edges();
    let mut shown = BTreeSet::from([id]);
    let mut open = vec![id];
    while let Some(consumer) = open.pop() {
        let sources = edges.iter().filter(|edge| edge.consumer == consumer);
        open.extend(
            sources
                .map(|edge| edge.source)
                .filter(|id| shown.insert(*id)),
        );
    }
    shown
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
