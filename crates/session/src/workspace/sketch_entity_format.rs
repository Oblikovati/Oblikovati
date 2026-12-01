// SPDX-License-Identifier: GPL-2.0-only
use super::SessionCommands;
use crate::{CommandError, SketchEntityFormatPatch, TransactionObserver};
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchError};

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Apply one entity format override patch to the selected sketch entities.
    /// Example: `commands.apply_editor_entity_format(sketch, SketchEntityFormatPatch::LineWeight(0.61))?;`.
    pub fn apply_editor_entity_format(
        &mut self,
        sketch: DocumentSketchId,
        patch: SketchEntityFormatPatch,
    ) -> Result<usize, CommandError<SketchError>> {
        self.session.apply_editor_entity_format(sketch, patch)
    }
}
