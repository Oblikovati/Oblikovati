// SPDX-License-Identifier: GPL-2.0-only
use super::SessionCommands;
use crate::{CommandError, SketchTransformProjectionInput, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchConstraintId, SketchEntityId, SketchError, SketchSelectionTransform},
};
impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Move geometry on this document without changing focus.
    /// Example: `commands.translate_sketch_entities(sketch, &[line], [2.0, 3.0])?;`.
    pub fn translate_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        self.session
            .translate_sketch_entities(sketch, entities, vector)
    }
    /// Prepare the canonical response before adopting the shared command's candidate.
    /// Example: `commands.translate_sketch_entities_projected(sketch, &[line], [2.0, 3.0], |result| encode(result?))?;`.
    pub fn translate_sketch_entities_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
        project: impl FnOnce(SketchTransformProjectionInput) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.transform_sketch_entities_projected(
            sketch,
            entities,
            SketchSelectionTransform::Move(vector),
            project,
        )
    }
    /// Prepare a rigid edit response before adoption; example: `session.transform_sketch_entities_projected(sketch, &entities, transform, |result| result)?;`.
    pub fn transform_sketch_entities_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        transform: SketchSelectionTransform,
        project: impl FnOnce(SketchTransformProjectionInput) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.session
            .transform_sketch_entities_projected(sketch, entities, transform, project)
    }
    /// Remove blocking constraints and apply a rigid edit in one history step.
    /// Example: `commands.transform_sketch_entities_without_constraints(sketch, &entities, &locks, transform)?;`.
    pub fn transform_sketch_entities_without_constraints(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        remove_constraints: &[SketchConstraintId],
        transform: SketchSelectionTransform,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        self.session.transform_sketch_entities_without_constraints(
            sketch,
            entities,
            remove_constraints,
            transform,
        )
    }
    /// Remove blocking constraints, detach shared points, and apply a rigid edit in one history step.
    /// Example: `commands.transform_sketch_entities_detaching(sketch, &entities, &locks, transform)?;`.
    pub fn transform_sketch_entities_detaching(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        remove_constraints: &[SketchConstraintId],
        transform: SketchSelectionTransform,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        self.session.transform_sketch_entities_detaching(
            sketch,
            entities,
            remove_constraints,
            transform,
        )
    }
    /// Scale sketch entities with optional constraint removal and dimension relaxation in one history step.
    /// Example: `commands.scale_sketch_entities(sketch, &[circle], [0.0, 0.0], 2.0, &crate::SketchScaleOptions::default())?;`.
    pub fn scale_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        base: [f64; 2],
        factor: f64,
        options: &crate::SketchScaleOptions,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        self.session
            .scale_sketch_entities(sketch, entities, base, factor, options)
    }
    /// Stretch sketch entities with optional constraint removal and dimension relaxation in one history step.
    /// Example: `commands.stretch_sketch_entities(sketch, &[line], [0.5, 0.0], &crate::SketchStretchOptions::default())?;`.
    pub fn stretch_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
        options: &crate::SketchStretchOptions,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        self.session
            .stretch_sketch_entities(sketch, entities, vector, options)
    }
    /// Move sketch entities with optional constraint removal and dimension relaxation in one history step.
    /// Example: `commands.move_sketch_entities_with_options(sketch, &[line], [0.5, 0.0], &crate::SketchStretchOptions::default())?;`.
    pub fn move_sketch_entities_with_options(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
        options: &crate::SketchStretchOptions,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        self.session
            .move_sketch_entities_with_options(sketch, entities, vector, options)
    }
    /// Commit a certified constraint-preserving 2D sketch drag in one history step.
    /// Example: `commands.commit_certified_sketch_drag(sketch, &[target])?;`.
    pub fn commit_certified_sketch_drag(
        &mut self,
        sketch: DocumentSketchId,
        targets: &[oblikovati_model::sketch::SketchPoint2D],
    ) -> Result<crate::SessionSketchDragCommit, CommandError<SketchError>> {
        self.session.commit_certified_sketch_drag(sketch, targets)
    }
    /// Offset sketch curves in one atomic history step.
    pub fn offset_sketch_curves(
        &mut self,
        sketch: DocumentSketchId,
        curves: &[SketchEntityId],
        distance_cm: f64,
        side_point: [f64; 2],
        options: crate::SketchOffsetOptions,
    ) -> Result<Option<crate::SketchOffsetOutcome>, CommandError<SketchError>> {
        self.session
            .offset_sketch_curves(sketch, curves, distance_cm, side_point, options)
    }
    /// Mirror selected 2D sketch entities across `mirror_line` in one atomic history step.
    pub fn mirror_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        mirror_line: SketchEntityId,
        self_symmetric: bool,
    ) -> Result<crate::SketchMirrorOutcome, CommandError<SketchError>> {
        self.session
            .mirror_sketch_entities(sketch, entities, mirror_line, self_symmetric)
    }
}
