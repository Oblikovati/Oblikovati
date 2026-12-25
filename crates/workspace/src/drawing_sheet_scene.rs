// SPDX-License-Identifier: GPL-2.0-only
//! What the active sheet of an open drawing shows, for hosts that display it (#4399, #4421).

use crate::propagation::WorkspaceDependencies;
use crate::{
    DocumentFiles, OpenDocument, Workspace, WorkspaceError, drawing_models::OpenModels,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{
    types::BOM_PARTS_ONLY,
    wire::{BOMRowInfo, BOMViewResult, METHOD_ASSEMBLY_BOM_VIEW},
};
use oblikovati_drawing::{
    DrawingCommandSlice, DrawingDocument, DrawingPartsListRow, DrawingSheetModel,
};
use oblikovati_foundation::{DocumentId, SheetScene};
use serde_json::json;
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
        Some(self.state.generations_below(id))
    }
}

impl WorkspaceState {
    /// The change count of the document `id` and of each document that it shows.
    pub(crate) fn generations_below(&self, id: DocumentId) -> Vec<(u64, u64)> {
        let shown = shown_documents(self.dependencies(), id).into_iter();
        let documents = shown.filter_map(|id| self.document(id));
        documents
            .map(|document| (document.id().raw(), document.generation()))
            .collect()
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
    let drawing = state.require_drawing(id)?.document().clone();
    sheet_scene_of_copy(state, (id, &drawing))
}

/// What the active sheet of a drawing shows, or of a changed copy; the open drawing stays as it is.
pub(crate) fn sheet_scene_of_copy(
    state: &mut WorkspaceState,
    (id, drawing): (DocumentId, &DrawingDocument),
) -> Result<SheetScene, WorkspaceError> {
    let models = state.drawing_models(id, drawing)?;
    let model = sheet_model(state, (id, drawing), &models);
    Ok(DrawingCommandSlice::sheet_scene(drawing, &model)?)
}

fn sheet_model<'a>(
    state: &WorkspaceState,
    (id, drawing): (DocumentId, &DrawingDocument),
    models: &'a OpenModels,
) -> DrawingSheetModel<'a> {
    DrawingSheetModel {
        parts: parts_list_rows(state, state.own_model_of(id, drawing)),
        ..DrawingSheetModel::of_sheet(drawing, models.models())
    }
}

/// Write the sheet that the display shows.
pub(crate) fn export_sheet_dxf(
    state: &mut WorkspaceState,
    id: DocumentId,
    request_json: &str,
) -> Result<String, WorkspaceError> {
    let drawing = state.require_drawing(id)?.document().clone();
    let models = state.drawing_models(id, &drawing)?;
    let model = sheet_model(state, (id, &drawing), &models);
    let reply = DrawingCommandSlice::export_dxf(&drawing, &model, request_json)?;
    Ok(reply)
}

/// The parts-only BOM of the model, or why the model has none.
fn parts_list_rows(
    state: &WorkspaceState,
    source: Option<DocumentId>,
) -> Result<Vec<DrawingPartsListRow>, String> {
    let source = source.and_then(|id| state.document(id));
    let source = source.ok_or("the model of the drawing is not open")?;
    if source.as_assembly().is_none() {
        return Err("the model is a part, not an assembly".into());
    }
    let request = json!({ "view": BOM_PARTS_ONLY }).to_string();
    let reply = state.bill_reply(source.id(), METHOD_ASSEMBLY_BOM_VIEW, &request);
    let reply = reply.map_err(|cause| cause.to_string())?;
    let bom: BOMViewResult = serde_json::from_str(&reply).map_err(|cause| cause.to_string())?;
    let rows = bom.rows.unwrap_or_default().into_iter();
    Ok(rows.map(parts_list_row).collect())
}

fn parts_list_row(row: BOMRowInfo) -> DrawingPartsListRow {
    DrawingPartsListRow {
        item: row.item_number,
        part_number: row.part_number,
        description: row.description,
        quantity: row.quantity,
    }
}
