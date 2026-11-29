// SPDX-License-Identifier: GPL-2.0-only
use super::SessionCommands;
use crate::{CommandError, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityEditError, SketchTrimEdit, SketchTrimReport},
};

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Trim a sketch curve in the owning document without changing workspace focus.
    /// Example: `commands.trim_sketch_curve(sketch, &edit)?;`.
    pub fn trim_sketch_curve(
        &mut self,
        sketch: DocumentSketchId,
        edit: &SketchTrimEdit,
    ) -> Result<SketchTrimReport, CommandError<SketchEntityEditError>> {
        self.session.trim_sketch_curve(sketch, edit)
    }
}
