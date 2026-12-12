// SPDX-License-Identifier: GPL-2.0-only
use crate::{CommandError, DocumentSession, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchCopyError, SketchCopyOperation, SketchCopyReport, SketchEntityId},
};
/// A complete geometry copy or a typed decline before publication.
/// Example: `let reply: SketchCopyProjectionInput = Ok(report);`.
pub type SketchCopyProjectionInput = Result<SketchCopyReport, SketchCopyError>;
/// A complete batch of copies or a typed decline before publication.
/// Example: `let reply: SketchCopyBatchProjectionInput = Ok(reports);`.
pub type SketchCopyBatchProjectionInput = Result<Vec<SketchCopyReport>, SketchCopyError>;
fn transform_preview(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    sketch: DocumentSketchId,
    members: Vec<SketchEntityId>,
) -> Result<crate::SketchTransformPreview, SketchCopyError> {
    Ok(crate::SketchTransformPreview {
        geometry: snapshot
            .sketches
            .get(sketch)
            .map_err(SketchCopyError::Sketch)?
            .geometry()
            .clone(),
        members,
    })
}

fn pattern_member_ids(
    pattern: oblikovati_model::sketch::SketchRectangularPattern,
) -> Vec<SketchEntityId> {
    pattern
        .members
        .into_iter()
        .flat_map(|member| member.entities)
        .collect()
}

fn report_copy_ids(reports: Vec<SketchCopyReport>) -> Vec<SketchEntityId> {
    reports
        .into_iter()
        .flat_map(|report| report.copies)
        .collect()
}

impl<O: TransactionObserver> DocumentSession<O> {
    /// Preview a pattern edit with expression inputs without changing the document.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, pat: oblikovati_model::sketch::SketchEntityId, req: oblikovati_model::history::SketchRectangularPatternRequest) { let _ = s.preview_pattern_edit_from_expressions(sk, pat, req); }
    /// ```
    pub fn preview_pattern_edit_from_expressions(
        &self,
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_projected(
            |snapshot, ids| {
                snapshot.preview_edit_pattern_from_expressions(sketch, pattern, request, ids)
            },
            |snapshot, edit| transform_preview(snapshot, sketch, pattern_member_ids(edit.pattern)),
        )
    }
    /// Edit a pattern and its expressions as one undoable command.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &mut oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, pat: oblikovati_model::sketch::SketchEntityId, req: oblikovati_model::history::SketchRectangularPatternRequest) { let _ = s.edit_pattern_from_expressions_projected(sk, pat, req, |r| r); }
    /// ```
    pub fn edit_pattern_from_expressions_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
        project: impl FnOnce(
            Result<oblikovati_model::sketch::SketchRectangularPatternEdit, SketchCopyError>,
        ) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run("Edit rectangular sketch pattern", |snapshot, ids| {
            project(snapshot.edit_pattern_from_expressions(sketch, pattern, request, ids))
        })
    }
    /// Preview a pattern with expression inputs without reserving live identities.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, req: oblikovati_model::history::SketchRectangularPatternRequest) { let _ = s.preview_pattern_from_expressions(sk, req); }
    /// ```
    pub fn preview_pattern_from_expressions(
        &self,
        sketch: DocumentSketchId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_projected(
            |snapshot, reservations| {
                snapshot.preview_create_pattern_from_expressions(sketch, request, reservations)
            },
            |snapshot, pattern| transform_preview(snapshot, sketch, pattern_member_ids(pattern)),
        )
    }
    /// Create a pattern with expression inputs as one undoable command.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &mut oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, req: oblikovati_model::history::SketchRectangularPatternRequest) { let _ = s.create_pattern_from_expressions_projected(sk, req, |r| r); }
    /// ```
    pub fn create_pattern_from_expressions_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
        project: impl FnOnce(
            Result<oblikovati_model::sketch::SketchRectangularPattern, SketchCopyError>,
        ) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run(
            "Create rectangular sketch pattern",
            |snapshot, reservations| {
                project(snapshot.create_pattern_from_expressions(sketch, request, reservations))
            },
        )
    }
    /// Preview a rectangular pattern edit without changing the document.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, pat: oblikovati_model::sketch::SketchEntityId, def: oblikovati_model::sketch::SketchRectangularPatternDefinition) { let _ = s.preview_rectangular_pattern_edit(sk, pat, def); }
    /// ```
    pub fn preview_rectangular_pattern_edit(
        &self,
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
        definition: oblikovati_model::sketch::SketchRectangularPatternDefinition,
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_projected(
            |snapshot, reservations| {
                snapshot.edit_rectangular_pattern(sketch, pattern, definition, reservations)
            },
            |snapshot, edit| transform_preview(snapshot, sketch, pattern_member_ids(edit.pattern)),
        )
    }
    /// Publish a rectangular pattern edit as one undoable command.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &mut oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, pat: oblikovati_model::sketch::SketchEntityId, def: oblikovati_model::sketch::SketchRectangularPatternDefinition) { let _ = s.edit_rectangular_pattern_projected(sk, pat, def, |r| r); }
    /// ```
    pub fn edit_rectangular_pattern_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
        definition: oblikovati_model::sketch::SketchRectangularPatternDefinition,
        project: impl FnOnce(
            Result<oblikovati_model::sketch::SketchRectangularPatternEdit, SketchCopyError>,
        ) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run(
            "Edit rectangular sketch pattern",
            |snapshot, reservations| {
                project(snapshot.edit_rectangular_pattern(
                    sketch,
                    pattern,
                    definition,
                    reservations,
                ))
            },
        )
    }
    /// Preview a recorded rectangular pattern without reserving live identities.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, def: oblikovati_model::sketch::SketchRectangularPatternDefinition) { let _ = s.preview_rectangular_pattern(sk, def); }
    /// ```
    pub fn preview_rectangular_pattern(
        &self,
        sketch: DocumentSketchId,
        definition: oblikovati_model::sketch::SketchRectangularPatternDefinition,
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_projected(
            |snapshot, reservations| {
                snapshot.create_rectangular_pattern(sketch, definition, reservations)
            },
            |snapshot, pattern| transform_preview(snapshot, sketch, pattern_member_ids(pattern)),
        )
    }
    /// Create a recorded rectangular pattern as one undoable command.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &mut oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, def: oblikovati_model::sketch::SketchRectangularPatternDefinition) { let _ = s.create_rectangular_pattern_projected(sk, def, |r| r); }
    /// ```
    pub fn create_rectangular_pattern_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        definition: oblikovati_model::sketch::SketchRectangularPatternDefinition,
        project: impl FnOnce(
            Result<oblikovati_model::sketch::SketchRectangularPattern, SketchCopyError>,
        ) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run(
            "Create rectangular sketch pattern",
            |snapshot, reservations| {
                project(snapshot.create_rectangular_pattern(sketch, definition, reservations))
            },
        )
    }
    /// Preview parameter-driven linked copies without changing the document.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, e: &[oblikovati_model::sketch::SketchEntityId]) { let _ = s.preview_parametric_translations(sk, e, &[]); }
    /// ```
    pub fn preview_parametric_translations(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        occurrences: &[Vec<oblikovati_model::sketch::SketchPatternOffsetTerm>],
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_projected(
            |snapshot, reservations| {
                snapshot.copy_parametric_translations(sketch, entities, occurrences, reservations)
            },
            |snapshot, reports| transform_preview(snapshot, sketch, report_copy_ids(reports)),
        )
    }
    /// Publish parameter-driven linked copies as one undoable command.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &mut oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, e: &[oblikovati_model::sketch::SketchEntityId]) { let _ = s.copy_parametric_translations_projected(sk, e, &[], |r| r); }
    /// ```
    pub fn copy_parametric_translations_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        occurrences: &[Vec<oblikovati_model::sketch::SketchPatternOffsetTerm>],
        project: impl FnOnce(SketchCopyBatchProjectionInput) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run(
            "Copy parameter-driven sketch instances",
            |snapshot, reservations| {
                project(snapshot.copy_parametric_translations(
                    sketch,
                    entities,
                    occurrences,
                    reservations,
                ))
            },
        )
    }
    /// Preview linked translations without changing live history or identities.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, e: &[oblikovati_model::sketch::SketchEntityId]) { let _ = s.preview_associative_translations(sk, e, &[]); }
    /// ```
    pub fn preview_associative_translations(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        offsets: &[[f64; 2]],
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_projected(
            |snapshot, reservations| {
                snapshot.copy_associative_translations(sketch, entities, offsets, reservations)
            },
            |snapshot, reports| transform_preview(snapshot, sketch, report_copy_ids(reports)),
        )
    }
    /// Publish linked translations as one undoable command after preparing its reply.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &mut oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, e: &[oblikovati_model::sketch::SketchEntityId]) { let _ = s.copy_associative_translations_projected(sk, e, &[], |r| r); }
    /// ```
    pub fn copy_associative_translations_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        offsets: &[[f64; 2]],
        project: impl FnOnce(SketchCopyBatchProjectionInput) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run("Copy linked sketch instances", |snapshot, reservations| {
            project(snapshot.copy_associative_translations(sketch, entities, offsets, reservations))
        })
    }
    /// Preview a batch without changing live geometry, history, or identity reservations.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver>(s: &oblikovati_session::DocumentSession<O>, sk: oblikovati_model::document_sketch::DocumentSketchId, e: &[oblikovati_model::sketch::SketchEntityId]) { let _ = s.preview_selected_sketch_copies(sk, e, &[]); }
    /// ```
    pub fn preview_selected_sketch_copies(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        operations: &[SketchCopyOperation],
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_projected(
            |snapshot, reservations| {
                snapshot.copy_selected_sketch_entities_batch(
                    sketch,
                    entities,
                    operations,
                    reservations,
                )
            },
            |snapshot, reports| transform_preview(snapshot, sketch, report_copy_ids(reports)),
        )
    }
    /// Publish all copies in one history transaction after preparing the response.
    /// Example: `session.copy_selected_sketch_entities_batch_projected(sketch, &[line], &[operation], |result| result)?;`.
    pub fn copy_selected_sketch_entities_batch_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        operations: &[SketchCopyOperation],
        project: impl FnOnce(SketchCopyBatchProjectionInput) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run("Copy sketch instances", |snapshot, reservations| {
            project(snapshot.copy_selected_sketch_entities_batch(
                sketch,
                entities,
                operations,
                reservations,
            ))
        })
    }
    /// Preview a solved copy without changing the live sketch or reserving its identities.
    /// Example: `session.preview_sketch_copy(sketch, &[line], [2.0, 0.0])?;`.
    pub fn preview_sketch_copy(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_selected_sketch_copy(sketch, entities, SketchCopyOperation::Translate(vector))
    }
    /// Preview any supported copy transform without changing history or reserving live identities.
    /// Example: `session.preview_selected_sketch_copy(sketch, &[line], SketchCopyOperation::Rotate { center: [0.0; 2], radians: 1.0 })?;`.
    pub fn preview_selected_sketch_copy(
        &self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        operation: SketchCopyOperation,
    ) -> Result<crate::SketchTransformPreview, CommandError<SketchCopyError>> {
        self.preview_projected(
            |snapshot, reservations| {
                snapshot.copy_selected_sketch_entities(sketch, entities, operation, reservations)
            },
            |snapshot, report| {
                Ok(crate::SketchTransformPreview {
                    geometry: snapshot
                        .sketches
                        .get(sketch)
                        .map_err(SketchCopyError::Sketch)?
                        .geometry()
                        .clone(),
                    members: report.copies,
                })
            },
        )
    }
    /// Copy geometry through history and recompute, retaining consumed identity reservations.
    /// Example: `session.copy_sketch_entities(sketch, &[line], [2.0, 0.0])?;`.
    pub fn copy_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
    ) -> Result<SketchCopyReport, CommandError<SketchCopyError>> {
        self.copy_sketch_entities_projected(sketch, entities, vector, |result| result)
    }
    /// Prepare a response before adoption; response errors discard geometry, never reservations.
    /// Example: `session.copy_sketch_entities_projected(sketch, &[line], [2.0, 0.0], |result| encode(result?))?;`.
    pub fn copy_sketch_entities_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        vector: [f64; 2],
        project: impl FnOnce(SketchCopyProjectionInput) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.copy_selected_sketch_entities_projected(
            sketch,
            entities,
            SketchCopyOperation::Translate(vector),
            project,
        )
    }
    /// Prepare a transformed copy response before publication; example: `session.copy_selected_sketch_entities_projected(sketch, &[arc], SketchCopyOperation::Mirror(line), |result| result)?;`.
    pub fn copy_selected_sketch_entities_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        operation: SketchCopyOperation,
        project: impl FnOnce(SketchCopyProjectionInput) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.run(operation.label(), |snapshot, reservations| {
            project(snapshot.copy_selected_sketch_entities(
                sketch,
                entities,
                operation,
                reservations,
            ))
        })
    }
}
