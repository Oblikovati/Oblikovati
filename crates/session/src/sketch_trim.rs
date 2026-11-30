// SPDX-License-Identifier: GPL-2.0-only
use crate::{CommandError, DocumentSession, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityEditError, SketchTrimEdit, SketchTrimReport},
};

impl<O: TransactionObserver> DocumentSession<O> {
    /// Apply a planned sketch trim edit as one undoable history entry.
    /// Example: `session.trim_sketch_curve(sketch, &edit)?;`.
    pub fn trim_sketch_curve(
        &mut self,
        sketch: DocumentSketchId,
        edit: &SketchTrimEdit,
    ) -> Result<SketchTrimReport, CommandError<SketchEntityEditError>> {
        self.run("Trim sketch curve", |snapshot, reservations| {
            snapshot.trim_sketch_curve(sketch, edit, reservations)
        })
    }
}
