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
}
