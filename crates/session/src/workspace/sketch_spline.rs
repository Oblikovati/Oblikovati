// SPDX-License-Identifier: GPL-2.0-only
use super::SessionCommands;
use crate::{CommandError, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{
        SketchSplineHandleEdit, SketchSplineHandleEditError, SketchSplineHandleReport,
        SketchSplinePropertyEdit,
    },
    sketch::SketchEntityId,
};

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Activate, move, or deactivate a fit-spline handle on this document.
    pub fn edit_spline_handle(
        &mut self,
        sketch: DocumentSketchId,
        edit: SketchSplineHandleEdit,
    ) -> Result<SketchSplineHandleReport, CommandError<SketchSplineHandleEditError>> {
        self.session.edit_spline_handle(sketch, edit)
    }

    /// Apply a spline property or fit-point edit on this document.
    pub fn edit_sketch_spline(
        &mut self,
        sketch: DocumentSketchId,
        label: &str,
        edit: SketchSplinePropertyEdit,
    ) -> Result<Option<SketchEntityId>, CommandError<SketchSplineHandleEditError>> {
        self.session.edit_sketch_spline(sketch, label, edit)
    }

    /// Create one undoable 2D equation curve in `sketch`.
    pub fn create_sketch_equation_curve(
        &mut self,
        sketch: DocumentSketchId,
        input: oblikovati_model::sketch::SketchEquationCurveInput,
    ) -> Result<SketchEntityId, CommandError<oblikovati_model::history::SketchPrimitiveCreationError>>
    {
        self.session.create_sketch_equation_curve(sketch, input)
    }

    /// Edit an existing 2D equation curve in one undoable history step.
    pub fn edit_sketch_equation_curve(
        &mut self,
        sketch: DocumentSketchId,
        id: SketchEntityId,
        input: oblikovati_model::sketch::SketchEquationCurveInput,
    ) -> Result<(), CommandError<oblikovati_model::history::SketchPrimitiveCreationError>> {
        self.session.edit_sketch_equation_curve(sketch, id, input)
    }
}
