// SPDX-License-Identifier: GPL-2.0-only
//! Certified constraint-preserving 2D sketch drag with affine + nonlinear KKT/SOSC parity (#4171).
use crate::{CommandError, DocumentSession, MutationError, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{DocumentSnapshot, EditError},
    sketch::{
        CertifiedConstrainedDrag, ConstrainedDragOutcome, DEFAULT_AFFINE_DRAG_LIMITS, Sketch2D,
        SketchDragDecline, SketchEntityId, SketchError, SketchPoint2D,
    },
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

/// Certified preview geometry and certificate for an active 2D sketch point drag.
#[derive(Clone, Debug)]
pub struct SketchDragPreview {
    pub geometry: Sketch2D,
    pub dragged: Vec<SketchEntityId>,
    pub certificate: CertifiedConstrainedDrag,
}

/// Preview outcome: either a certified preview or an explicit decline without mutating state.
#[derive(Clone, Debug)]
pub enum SessionSketchDragPreview {
    Certified(Box<SketchDragPreview>),
    Declined(SketchDragDecline),
}

/// Commit outcome: either a certified drag (possibly unchanged) or an explicit decline without mutating history.
#[derive(Clone, Debug)]
pub enum SessionSketchDragCommit {
    Certified {
        dragged: Vec<SketchEntityId>,
        changed: bool,
        certificate: Box<CertifiedConstrainedDrag>,
    },
    Declined(SketchDragDecline),
}

impl<O: TransactionObserver> DocumentSession<O> {
    /// Preview a certified constraint-preserving 2D sketch drag without mutating history.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchPoint2D};
    /// use oblikovati_session::{DocumentSession, TransactionObserver};
    /// fn preview<O: TransactionObserver>(
    ///     session: &DocumentSession<O>,
    ///     sketch: DocumentSketchId,
    ///     target: SketchPoint2D,
    /// ) {
    ///     let _ = session.preview_certified_sketch_drag(sketch, &[target]);
    /// }
    /// ```
    pub fn preview_certified_sketch_drag(
        &self,
        sketch: DocumentSketchId,
        targets: &[SketchPoint2D],
    ) -> Result<SessionSketchDragPreview, CommandError<SketchError>> {
        self.preview_certified_sketch_drag_cancellable(sketch, targets, || false)
    }

    /// Preview a certified affine or nonlinear 2D sketch drag with cancellation polling.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchPoint2D};
    /// use oblikovati_session::{DocumentSession, TransactionObserver};
    /// fn preview<O: TransactionObserver>(
    ///     session: &DocumentSession<O>,
    ///     sketch: DocumentSketchId,
    ///     target: SketchPoint2D,
    /// ) {
    ///     let _ = session.preview_certified_sketch_drag_cancellable(sketch, &[target], || false);
    /// }
    /// ```
    pub fn preview_certified_sketch_drag_cancellable(
        &self,
        sketch: DocumentSketchId,
        targets: &[SketchPoint2D],
        cancelled: impl FnMut() -> bool,
    ) -> Result<SessionSketchDragPreview, CommandError<SketchError>> {
        let options = self.sketch_options;
        match certify_on_snapshot(self.snapshot(), sketch, targets, options, cancelled)
            .map_err(sketch_err)?
        {
            ConstrainedDragOutcome::Declined(decline) => {
                Ok(SessionSketchDragPreview::Declined(decline))
            }
            ConstrainedDragOutcome::Certified(certificate) => {
                let preview =
                    build_preview(self.snapshot(), sketch, targets, *certificate, options)
                        .map_err(sketch_err)?;
                Ok(SessionSketchDragPreview::Certified(Box::new(preview)))
            }
        }
    }

    /// Commit a certified constraint-preserving 2D sketch drag as one undoable history command.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchPoint2D};
    /// use oblikovati_session::{DocumentSession, TransactionObserver};
    /// fn commit<O: TransactionObserver>(
    ///     session: &mut DocumentSession<O>,
    ///     sketch: DocumentSketchId,
    ///     target: SketchPoint2D,
    /// ) {
    ///     let _ = session.commit_certified_sketch_drag(sketch, &[target]);
    /// }
    /// ```
    pub fn commit_certified_sketch_drag(
        &mut self,
        sketch: DocumentSketchId,
        targets: &[SketchPoint2D],
    ) -> Result<SessionSketchDragCommit, CommandError<SketchError>> {
        self.commit_certified_sketch_drag_cancellable(sketch, targets, || false)
    }

    /// Commit a certified affine or nonlinear 2D sketch drag with cancellation polling.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchPoint2D};
    /// use oblikovati_session::{DocumentSession, TransactionObserver};
    /// fn commit<O: TransactionObserver>(
    ///     session: &mut DocumentSession<O>,
    ///     sketch: DocumentSketchId,
    ///     target: SketchPoint2D,
    /// ) {
    ///     let _ = session.commit_certified_sketch_drag_cancellable(sketch, &[target], || false);
    /// }
    /// ```
    pub fn commit_certified_sketch_drag_cancellable(
        &mut self,
        sketch: DocumentSketchId,
        targets: &[SketchPoint2D],
        cancelled: impl FnMut() -> bool,
    ) -> Result<SessionSketchDragCommit, CommandError<SketchError>> {
        let options = self.sketch_options;
        match certify_on_snapshot(self.snapshot(), sketch, targets, options, cancelled)
            .map_err(sketch_err)?
        {
            ConstrainedDragOutcome::Declined(decline) => {
                Ok(SessionSketchDragCommit::Declined(decline))
            }
            ConstrainedDragOutcome::Certified(certificate) => {
                self.apply_certified_commit(sketch, targets, certificate, options)
            }
        }
    }

    fn apply_certified_commit(
        &mut self,
        sketch: DocumentSketchId,
        targets: &[SketchPoint2D],
        certificate: Box<CertifiedConstrainedDrag>,
        options: SolveOptions,
    ) -> Result<SessionSketchDragCommit, CommandError<SketchError>> {
        let dragged: Vec<SketchEntityId> = targets.iter().map(|target| target.id).collect();
        let current = self.snapshot().sketches.get(sketch).map_err(sketch_err)?;
        if current.geometry().same_recipe(certificate.candidate()) {
            return Ok(SessionSketchDragCommit::Certified {
                dragged,
                changed: false,
                certificate,
            });
        }
        let candidate_geometry = certificate.candidate().clone();
        self.run("Drag Sketch Point", |snapshot, _| {
            apply_certified_candidate(snapshot, sketch, candidate_geometry, options)
        })?;
        Ok(SessionSketchDragCommit::Certified {
            dragged,
            changed: true,
            certificate,
        })
    }
}

fn build_preview(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    targets: &[SketchPoint2D],
    certificate: CertifiedConstrainedDrag,
    options: SolveOptions,
) -> Result<SketchDragPreview, SketchError> {
    let mut candidate = snapshot.clone();
    apply_certified_candidate(
        &mut candidate,
        sketch,
        certificate.candidate().clone(),
        options,
    )?;
    let geometry = candidate.sketches.get(sketch)?.geometry().clone();
    Ok(SketchDragPreview {
        geometry,
        dragged: targets.iter().map(|target| target.id).collect(),
        certificate,
    })
}

fn certify_on_snapshot(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    targets: &[SketchPoint2D],
    options: SolveOptions,
    cancelled: impl FnMut() -> bool,
) -> Result<ConstrainedDragOutcome, SketchError> {
    let geometry = snapshot.sketches.get(sketch)?.geometry();
    let anchors = snapshot.resolve_sketch_projected_points(sketch)?;
    geometry.certify_constrained_point_drag(
        &snapshot.parameters,
        &anchors,
        targets,
        options,
        DEFAULT_AFFINE_DRAG_LIMITS,
        cancelled,
    )
}

fn apply_certified_candidate(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    candidate: Sketch2D,
    options: SolveOptions,
) -> Result<(), SketchError> {
    snapshot.sketches.replace_geometry(sketch, candidate)?;
    let solved = snapshot.solve_one_document_sketch(sketch, options, || false)?;
    let report = find_sketch_report(&solved.report.reports, sketch)?;
    let outcome = report.result.as_ref().map_err(Clone::clone)?;
    if outcome.numerical().termination != SolveTermination::Converged {
        return Err(SketchError::Definition(format!(
            "certified sketch drag {}: expected converged sketch health, got {:?}",
            sketch.0,
            outcome.numerical().termination
        )));
    }
    snapshot.sketches = solved.candidate;
    Ok(())
}

fn find_sketch_report(
    reports: &[oblikovati_model::document_sketch::DocumentSketchSolveReport],
    sketch: DocumentSketchId,
) -> Result<&oblikovati_model::document_sketch::DocumentSketchSolveReport, SketchError> {
    reports
        .iter()
        .find(|report| report.sketch == sketch)
        .ok_or_else(|| {
            SketchError::Definition(format!(
                "certified sketch drag {}: expected solve report",
                sketch.0
            ))
        })
}

fn sketch_err(error: SketchError) -> CommandError<SketchError> {
    CommandError::Edit(EditError::Mutation(MutationError::Command(error)))
}
