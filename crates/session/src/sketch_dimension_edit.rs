// SPDX-License-Identifier: GPL-2.0-only
use crate::{CommandError, DocumentSession, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::SketchDimensionEdit,
    sketch::{SketchConstraintId, SketchError},
};
impl<O: TransactionObserver> DocumentSession<O> {
    /// Edit a dimension and recompute current driving sources through history.
    /// Example: `session.edit_sketch_dimension(sketch, dimension, &edit)?;`.
    pub fn edit_sketch_dimension(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        edit: &SketchDimensionEdit,
    ) -> Result<(), CommandError<SketchError>> {
        self.edit_sketch_dimension_projected(sketch, dimension, edit, |reply| reply)
    }
    /// Edit a dimension, optionally scaling ungrounded sketch geometry when it is the initial driving dimension.
    pub fn edit_sketch_dimension_auto_scale(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        edit: &SketchDimensionEdit,
        auto_scale_initial: bool,
    ) -> Result<(), CommandError<SketchError>> {
        self.run("Edit sketch dimension", |snapshot, _| {
            snapshot.edit_sketch_dimension_auto_scale(sketch, dimension, edit, auto_scale_initial)
        })
    }
    /// Confirm a dimension value edit, recording an explicit history step even when unchanged.
    pub fn edit_sketch_dimension_confirm(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        edit: &SketchDimensionEdit,
        auto_scale_initial: bool,
    ) -> Result<(), CommandError<SketchError>> {
        self.begin("Edit sketch dimension")
            .map_err(CommandError::Session)?;
        if let Some(group) = &mut self.group {
            group.record_unchanged = true;
        }
        let outcome = self.edit(|snapshot, _| {
            snapshot.edit_sketch_dimension_auto_scale(sketch, dimension, edit, auto_scale_initial)
        });
        match outcome {
            Ok(()) => {
                self.end().map_err(CommandError::Session)?;
                Ok(())
            }
            Err(error) => {
                let _ = self.abort();
                Err(error)
            }
        }
    }
    /// Prepare the response before candidate adoption; rejected replies preserve all dimension state.
    /// Example: `session.edit_sketch_dimension_projected(sketch, dimension, &edit, |reply| encode(reply?))?;`.
    pub fn edit_sketch_dimension_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        dimension: SketchConstraintId,
        edit: &SketchDimensionEdit,
        project: impl FnOnce(Result<(), SketchError>) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run("Edit sketch dimension", |snapshot, _| {
            project(snapshot.edit_sketch_dimension(sketch, dimension, edit))
        })
    }
}
