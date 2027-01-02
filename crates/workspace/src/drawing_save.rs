// SPDX-License-Identifier: GPL-2.0-only
//! The curves of the views that a drawing file keeps. A reader without the models shows them.

use crate::{
    drawing_models::{OpenModels, model_references},
    session::SaveWarning,
    types::WorkspaceError,
    workspace::Workspace,
};
use oblikovati_drawing::{DrawingDocument, SavedDrawingView, SavedDrawingViews};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

/// The curves for the file, and a warning for each view without curves.
type ViewsForSave = (Option<SavedDrawingViews>, Vec<SaveWarning>);

impl<F: DocumentFiles> Workspace<F> {
    /// Show each view of all sheets for the file. A model that is not open is read first.
    pub(crate) fn views_for_save(
        &mut self,
        (id, destination): (DocumentId, &Path),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<ViewsForSave, WorkspaceError> {
        let document = self.state.require_document(id)?;
        let Some(drawing) = document.as_drawing().map(|it| it.document().clone()) else {
            return Ok((None, Vec::new()));
        };
        if model_references(&drawing).is_empty() {
            return Ok((None, Vec::new()));
        }
        // The names of the models of a new drawing start at the folder of its first file.
        let folder = document.path().unwrap_or(destination).parent();
        let folder = folder.map(Path::to_path_buf);
        self.open_references_behind((id, folder.as_deref()), version, guids)?;
        let models = self.state.drawing_models(id, &drawing)?;
        Ok(curves_of_all_sheets(&drawing, &models))
    }
}

/// The curves of all views. A file has the curves of each view or of none, thus a reader never takes
/// a view without its model for an empty view.
fn curves_of_all_sheets(drawing: &DrawingDocument, open: &OpenModels) -> ViewsForSave {
    let models = open.models();
    let (mut views, mut warnings) = (Vec::new(), Vec::new());
    for sheet_index in 0..drawing.sheets().len() {
        collect_sheet_curves(drawing, sheet_index, &models, &mut views, &mut warnings);
    }
    let saved = SavedDrawingViews {
        version: SavedDrawingViews::VERSION,
        drawing_recipe: drawing.recipe().clone(),
        views,
    };
    (warnings.is_empty().then_some(saved), warnings)
}

fn collect_sheet_curves(
    drawing: &DrawingDocument,
    sheet_index: usize,
    models: &oblikovati_drawing::DrawingModels<'_>,
    views: &mut Vec<SavedDrawingView>,
    warnings: &mut Vec<SaveWarning>,
) {
    let sheet = &drawing.sheets()[sheet_index];
    for view in &sheet.views {
        match models.shown(&sheet.views, view, drawing.model_reference()) {
            Ok(shown) => views.push(SavedDrawingView {
                sheet: sheet.name.clone(),
                view: view.name.clone(),
                lines: shown.map(|shown| shown.lines).unwrap_or_default(),
            }),
            Err(cause) => warnings.push(no_curves(&view.name, &cause)),
        }
    }
}

fn no_curves(view: &str, cause: &str) -> SaveWarning {
    SaveWarning {
        code: "drawing.view.model".into(),
        detail: format!("the file has no curves of the views, because of view {view:?}: {cause}"),
    }
}
