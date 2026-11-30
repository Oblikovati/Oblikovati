// SPDX-License-Identifier: GPL-2.0-only
use super::SessionCommands;
use crate::{CommandError, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityEditError, SketchExtendEdit},
};

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Extend a sketch curve in the owning document without changing workspace focus.
    /// Example: `commands.extend_sketch_curve(sketch, &edit)?;`.
    pub fn extend_sketch_curve(
        &mut self,
        sketch: DocumentSketchId,
        edit: &SketchExtendEdit,
    ) -> Result<(), CommandError<SketchEntityEditError>> {
        self.session.extend_sketch_curve(sketch, edit)
    }
}
