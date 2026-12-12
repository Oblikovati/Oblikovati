// SPDX-License-Identifier: GPL-2.0-only
use crate::{CommandError, DocumentSession, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::DocumentSnapshot,
    sketch::{Sketch2D, SketchConstraintId, SketchEntityId, SketchError, SketchSelectionTransform},
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
/// Solved private geometry and the selected entities for a transform preview.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchTransformPreview {
    pub geometry: Sketch2D,
    pub members: Vec<SketchEntityId>,
}
/// Authored defining points or an input decline before adoption.
/// Example: `let reply: SketchTransformProjectionInput = Ok(points);`.
pub type SketchTransformProjectionInput = Result<Vec<SketchEntityId>, SketchError>;
impl<O: TransactionObserver> DocumentSession<O> {
    /// Preview a transform with the same recompute as commit, without changing history.
    /// Example: `session.preview_sketch_transform(sketch, &[line], transform)?`.
    ///
    /// # Example
    /// ```no_run
    /// // session.preview_sketch_transform(sketch, &[line], transform)?;
    /// ```
    pub fn preview_sketch_transform(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        transform: SketchSelectionTransform,
    ) -> Result<SketchTransformPreview, CommandError<SketchError>> {
        self.preview_sketch_transform_without_constraints(sketch, entities, &[], transform)
    }
    /// Preview a transform after dropping blocking constraints, without changing history.
    ///
    /// # Example
    /// ```no_run
    /// // let preview = session.preview_sketch_transform_without_constraints(sketch, &[line], &[lock], transform)?;
    /// ```
    pub fn preview_sketch_transform_without_constraints(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        remove_constraints: &[SketchConstraintId],
        transform: SketchSelectionTransform,
    ) -> Result<SketchTransformPreview, CommandError<SketchError>> {
        self.preview_transform_impl(sketch, entities, remove_constraints, transform, false)
    }

    fn preview_transform_impl(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        remove_constraints: &[SketchConstraintId],
        transform: SketchSelectionTransform,
        detach: bool,
    ) -> Result<SketchTransformPreview, CommandError<SketchError>> {
        let options = self.sketch_options;
        self.preview_projected(
            |snapshot, reservations| {
                apply_pinned_transform_detaching(
                    snapshot,
                    sketch,
                    entities,
                    remove_constraints,
                    transform,
                    options,
                    detach.then_some(reservations),
                )
            },
            |snapshot, _| crate::sketch_scale::sketch_transform_preview(snapshot, sketch, entities),
        )
    }
    /// Move selected defining points through history and current constraint/projection recompute.
    /// Example: `session.translate_sketch_entities(sketch, &[line], [2.0, 3.0])?;`.
    ///
    /// # Example
    /// ```no_run
    /// // session.translate_sketch_entities(sketch, &[line], [2.0, 3.0])?;
    /// ```
    pub fn translate_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        self.translate_sketch_entities_projected(sketch, entities, vector, |result| result)
    }
    /// Prepare the response before adopting coordinates; reply errors discard the candidate.
    /// Example: `session.translate_sketch_entities_projected(sketch, &[line], [2.0, 3.0], |result| encode(result?))?;`.
    ///
    /// # Example
    /// ```no_run
    /// // session.translate_sketch_entities_projected(sketch, &[line], [2.0, 3.0], |result| encode(result?))?;
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// // session.transform_sketch_entities_projected(sketch, &entities, transform, |result| result)?;
    /// ```
    pub fn transform_sketch_entities_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        transform: SketchSelectionTransform,
        project: impl FnOnce(SketchTransformProjectionInput) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        let options = self.sketch_options;
        self.run(transform.label(), |snapshot, _| {
            project(apply_pinned_transform(
                snapshot,
                sketch,
                entities,
                &[],
                transform,
                options,
            ))
        })
    }
    /// Remove blocking constraints and apply a rigid edit in one history step.
    /// Example: `session.transform_sketch_entities_without_constraints(sketch, &entities, &locks, transform)?;`.
    ///
    /// # Example
    /// ```no_run
    /// // session.transform_sketch_entities_without_constraints(sketch, &entities, &locks, transform)?;
    /// ```
    pub fn transform_sketch_entities_without_constraints(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        remove_constraints: &[SketchConstraintId],
        transform: SketchSelectionTransform,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        let options = self.sketch_options;
        self.run(transform.label(), |snapshot, _| {
            apply_pinned_transform(
                snapshot,
                sketch,
                entities,
                remove_constraints,
                transform,
                options,
            )
        })
    }
    /// Preview a transform after dropping blocking constraints and detaching shared points.
    ///
    /// # Example
    /// ```no_run
    /// // let preview = session.preview_sketch_transform_detaching(sketch, &[line], &[lock], transform)?;
    /// ```
    pub fn preview_sketch_transform_detaching(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        remove_constraints: &[SketchConstraintId],
        transform: SketchSelectionTransform,
    ) -> Result<SketchTransformPreview, CommandError<SketchError>> {
        self.preview_transform_impl(sketch, entities, remove_constraints, transform, true)
    }
    /// Remove blocking constraints, detach shared points, and apply a rigid edit in one history step.
    /// Example: `session.transform_sketch_entities_detaching(sketch, &entities, &locks, transform)?;`.
    ///
    /// # Example
    /// ```no_run
    /// // session.transform_sketch_entities_detaching(sketch, &entities, &locks, transform)?;
    /// ```
    pub fn transform_sketch_entities_detaching(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        remove_constraints: &[SketchConstraintId],
        transform: SketchSelectionTransform,
    ) -> Result<Vec<SketchEntityId>, CommandError<SketchError>> {
        let options = self.sketch_options;
        self.run(transform.label(), |snapshot, reservations| {
            apply_pinned_transform_detaching(
                snapshot,
                sketch,
                entities,
                remove_constraints,
                transform,
                options,
                Some(reservations),
            )
        })
    }
}

fn apply_pinned_transform(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    entities: &[SketchEntityId],
    remove_constraints: &[SketchConstraintId],
    transform: SketchSelectionTransform,
    options: SolveOptions,
) -> Result<Vec<SketchEntityId>, SketchError> {
    apply_pinned_transform_detaching(
        snapshot,
        sketch,
        entities,
        remove_constraints,
        transform,
        options,
        None,
    )
}

fn apply_pinned_transform_detaching(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    entities: &[SketchEntityId],
    remove_constraints: &[SketchConstraintId],
    transform: SketchSelectionTransform,
    options: SolveOptions,
    reservations: Option<&mut oblikovati_model::history::RecipeReservations<'_>>,
) -> Result<Vec<SketchEntityId>, SketchError> {
    let mut geometry = snapshot.sketches.get(sketch)?.geometry().clone();
    for id in remove_constraints {
        geometry.remove_geometric_constraint(*id)?;
    }
    if let Some(ids) = reservations {
        geometry.detach_shared_points(entities, &mut || ids.allocate_sketch_entity())?;
    }
    let selected = geometry.transform_entities(entities, transform)?;
    let projected = snapshot.resolve_sketch_projected_points(sketch)?;
    let anchors = crate::sketch_scale::pinned_anchors(
        &projected,
        &geometry,
        &selected,
        transform,
        "transform",
    )?;
    let solved =
        geometry.solve_with_grounded_points(&snapshot.parameters, &anchors, options, || false)?;
    if solved.numerical().termination != SolveTermination::Converged {
        return Err(SketchError::Definition(format!(
            "transform {transform:?} selection {entities:?}: expected a converged move under the current constraints; solver returned {:?}",
            solved.numerical().termination
        )));
    }
    snapshot
        .sketches
        .replace_geometry(sketch, solved.into_candidate())?;
    Ok(selected)
}
