// SPDX-License-Identifier: GPL-2.0-only
//! Session commands for creating and editing 2D Sketch Equation Curves.
use crate::{CommandError, DocumentSession, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::SketchPrimitiveCreationError,
    sketch::{SketchEntityId, SketchEquationCurveInput},
};

impl<O: TransactionObserver> DocumentSession<O> {
    /// Create one undoable 2D equation curve in `sketch`.
    pub fn create_sketch_equation_curve(
        &mut self,
        sketch: DocumentSketchId,
        input: SketchEquationCurveInput,
    ) -> Result<SketchEntityId, CommandError<SketchPrimitiveCreationError>> {
        self.run("Create equation curve", |snapshot, ids| {
            snapshot.create_sketch_equation_curve(sketch, input, ids)
        })
    }

    /// Edit an existing 2D equation curve in one undoable history step.
    pub fn edit_sketch_equation_curve(
        &mut self,
        sketch: DocumentSketchId,
        id: SketchEntityId,
        input: SketchEquationCurveInput,
    ) -> Result<(), CommandError<SketchPrimitiveCreationError>> {
        self.run("Edit equation curve", |snapshot, ids| {
            snapshot.edit_sketch_equation_curve(sketch, id, input, ids)
        })
    }
}
