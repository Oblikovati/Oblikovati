// SPDX-License-Identifier: GPL-2.0-only
//! The model of a drawing as the display and the DXF file show it.

use crate::{
    model::{DrawingDocument, DrawingPartsListRow},
    projection::{DrawingProjectionService, ProjectedDrawingView},
};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

/// What the host knows about the model of a drawing now. The default has no model.
///
/// ```
/// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument, DrawingSheetModel};
/// let model = DrawingSheetModel::default();
/// let scene = DrawingCommandSlice::sheet_scene(&DrawingDocument::new(), &model).unwrap();
/// assert_eq!(scene.size_mm, [420.0, 297.0]);
/// ```
pub struct DrawingSheetModel<'a> {
    /// The views of the active sheet in their order; empty without a model.
    pub projected: Vec<ProjectedDrawingView>,
    /// The part that the dimensions follow.
    pub part: Option<&'a EvaluatedPart>,
    /// The rows of the parts lists, or why the model has none.
    pub parts: Result<Vec<DrawingPartsListRow>, String>,
}

impl Default for DrawingSheetModel<'_> {
    fn default() -> Self {
        Self {
            projected: Vec::new(),
            part: None,
            parts: Err("the drawing has no assembly".into()),
        }
    }
}

impl<'a> DrawingSheetModel<'a> {
    /// The model of a drawing that shows one part.
    pub(super) fn of_part(
        doc: &DrawingDocument,
        part: Option<&'a EvaluatedPart>,
    ) -> Result<Self, DomainError> {
        let views = &doc.sheets()[doc.active_sheet()].views;
        let show = |part| {
            let shown = views.iter();
            let shown = shown
                .map(|view| DrawingProjectionService::project_part_on_sheet(views, view, part));
            shown.collect::<Result<Vec<_>, _>>()
        };
        Ok(Self {
            projected: part.map(show).transpose()?.unwrap_or_default(),
            part,
            ..Self::default()
        })
    }
}
