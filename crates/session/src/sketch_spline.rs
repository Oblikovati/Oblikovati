// SPDX-License-Identifier: GPL-2.0-only
//! Undoable session commands for fit-spline handles and spline properties.
use crate::{CommandError, DocumentSession, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{
        SketchSplineHandleEdit, SketchSplineHandleEditError, SketchSplineHandleReport,
        SketchSplinePropertyEdit,
    },
    sketch::SketchEntityId,
};

impl<O: TransactionObserver> DocumentSession<O> {
    /// Activate, move, or deactivate a fit-spline handle as one history step.
    pub fn edit_spline_handle(
        &mut self,
        sketch: DocumentSketchId,
        edit: SketchSplineHandleEdit,
    ) -> Result<SketchSplineHandleReport, CommandError<SketchSplineHandleEditError>> {
        self.run("Edit spline handle", |snapshot, reservations| {
            snapshot.edit_spline_handle(sketch, edit, reservations)
        })
    }

    /// Apply a spline property or fit-point edit as one history step.
    pub fn edit_sketch_spline(
        &mut self,
        sketch: DocumentSketchId,
        label: &str,
        edit: SketchSplinePropertyEdit,
    ) -> Result<Option<SketchEntityId>, CommandError<SketchSplineHandleEditError>> {
        self.run(label, |snapshot, reservations| {
            snapshot.edit_sketch_spline(sketch, edit, reservations)
        })
    }
}
