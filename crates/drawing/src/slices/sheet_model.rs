// SPDX-License-Identifier: GPL-2.0-only
//! The model of a drawing as the display and the DXF file show it.

use crate::{
    model::{DrawingDocument, DrawingPartsListRow},
    models::DrawingModels,
    projection::ProjectedDrawingView,
};

/// What the host knows about the model of a drawing now. The default has no model.
///
/// ```
/// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument, DrawingSheetModel};
/// let model = DrawingSheetModel::default();
/// let scene = DrawingCommandSlice::sheet_scene(&DrawingDocument::new(), &model).unwrap();
/// assert_eq!(scene.size_mm, [420.0, 297.0]);
/// ```
pub struct DrawingSheetModel<'a> {
    /// The views of the active sheet in their order: `None` for a draft view, or why the view
    /// does not show its model.
    pub projected: Vec<Result<Option<ProjectedDrawingView>, String>>,
    /// The models that the dimensions follow.
    pub models: DrawingModels<'a>,
    /// The rows of the parts lists, or why the model has none.
    pub parts: Result<Vec<DrawingPartsListRow>, String>,
}

impl Default for DrawingSheetModel<'_> {
    fn default() -> Self {
        Self {
            projected: Vec::new(),
            models: DrawingModels::default(),
            parts: Err("the drawing has no assembly".into()),
        }
    }
}

impl<'a> DrawingSheetModel<'a> {
    /// The active sheet of a drawing with these models.
    ///
    /// ```
    /// use oblikovati_drawing::{DrawingDocument, DrawingModels, DrawingSheetModel};
    /// let model = DrawingSheetModel::of_sheet(&DrawingDocument::new(), DrawingModels::default());
    /// assert!(model.projected.is_empty(), "a new sheet has no views");
    /// ```
    pub fn of_sheet(doc: &DrawingDocument, models: DrawingModels<'a>) -> Self {
        let views = &doc.sheets()[doc.active_sheet()].views;
        let own = doc.model_reference();
        let shown = views.iter().map(|view| models.shown(views, view, own));
        Self {
            projected: shown.collect(),
            models,
            ..Self::default()
        }
    }
}
