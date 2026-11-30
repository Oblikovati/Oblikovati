// SPDX-License-Identifier: GPL-2.0-only
use crate::{CommandError, DocumentSession, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityEditError, SketchExtendEdit},
};

impl<O: TransactionObserver> DocumentSession<O> {
    /// Apply a planned sketch extend edit as one undoable history entry.
    /// Example: `session.extend_sketch_curve(sketch, &edit)?;`.
    pub fn extend_sketch_curve(
        &mut self,
        sketch: DocumentSketchId,
        edit: &SketchExtendEdit,
    ) -> Result<(), CommandError<SketchEntityEditError>> {
        self.run("Extend sketch curve", |snapshot, reservations| {
            snapshot.extend_sketch_curve(sketch, edit, reservations)
        })
    }
}
