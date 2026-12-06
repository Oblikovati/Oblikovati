// SPDX-License-Identifier: GPL-2.0-only
//! Part evaluation snapshot, trait seam (`PartEvalSource`), and sketch solve limits.

use crate::{
    feature::{
        FeatureId, FeatureSequence, FeatureSequenceError, work_geometry::WorkGeometryDefinition,
    },
    ipart_factory::IpartFactory,
    model_state::ModelStateMembers,
};
use oblikovati_foundation::{EvaluationScope, EvaluationTransition, HasEvaluationScope};
use oblikovati_parameters::ParameterCollection;
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchError};

/// Numerical solver limits forwarded into `oblikovati-sketch` without exposing `oblikovati-solve`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchSolveLimits {
    pub max_iterations: usize,
    pub max_trial_steps: usize,
    pub relative_tolerance: f64,
    pub rank_tolerance: f64,
}

impl Default for SketchSolveLimits {
    fn default() -> Self {
        Self {
            max_iterations: 100,
            max_trial_steps: 24,
            relative_tolerance: crate::tolerances::SOLVER_RELATIVE_TOL,
            rank_tolerance: crate::tolerances::DIRECTION_TOL,
        }
    }
}

/// Owned immutable Part evaluation inputs (parameters, sketches, feature graph, members).
#[derive(Clone, Debug)]
pub struct PartEvalSnapshot {
    pub parameters: ParameterCollection<u64>,
    pub sketches: DocumentSketches,
    pub work_geometry: FeatureSequence<WorkGeometryDefinition>,
    pub model_states: Option<ModelStateMembers>,
    pub ipart_factory: Option<IpartFactory>,
}

impl Default for PartEvalSnapshot {
    fn default() -> Self {
        Self {
            parameters: ParameterCollection::new(oblikovati_foundation::UnitsOfMeasure::default()),
            sketches: DocumentSketches::default(),
            work_geometry: FeatureSequence::default(),
            model_states: None,
            ipart_factory: None,
        }
    }
}

/// Read-only Part input projection implemented by both `PartDocument` and legacy `DocumentSnapshot`.
pub trait PartEvalSource {
    /// Borrow the active parameter sheet.
    fn parameters(&self) -> &ParameterCollection<u64>;
    /// Borrow the placed planar and spatial sketches.
    fn sketches(&self) -> &DocumentSketches;
    /// Borrow the authored feature sequence.
    fn work_geometry(&self) -> &FeatureSequence<WorkGeometryDefinition>;
    /// Borrow optional model-state member overrides.
    fn model_states(&self) -> Option<&ModelStateMembers>;
    /// Borrow optional iPart factory overrides.
    fn ipart_factory(&self) -> Option<&IpartFactory>;

    /// Project into an owned `PartEvalSnapshot` for checkpointing and freshness evidence.
    fn to_part_eval_snapshot(&self) -> PartEvalSnapshot {
        PartEvalSnapshot {
            parameters: self.parameters().clone(),
            sketches: self.sketches().clone(),
            work_geometry: self.work_geometry().clone(),
            model_states: self.model_states().cloned(),
            ipart_factory: self.ipart_factory().cloned(),
        }
    }
}

/// Document history owner providing both an `EvaluationScope` and a current `PartEvalSnapshot`.
pub trait PartHistoryOwner: HasEvaluationScope {
    /// Project the owner's current committed inputs into a `PartEvalSnapshot`.
    fn current_part_snapshot(&self) -> PartEvalSnapshot;
}

/// Private edit or dependent refresh candidate carrying a seal, source scope, and candidate Part snapshot.
pub trait PartPreparedCandidate: oblikovati_foundation::SealedCandidate {
    /// Project the candidate's staged Part evaluation snapshot.
    fn candidate_part_snapshot(&self) -> PartEvalSnapshot;
}

/// Standalone immutable snapshot replay owner providing a live `EvaluationScope` without history mutation.
pub struct SnapshotReplay {
    generation: std::sync::Arc<std::sync::atomic::AtomicU64>,
    snapshot: PartEvalSnapshot,
}

impl SnapshotReplay {
    /// Bind an immutable `PartEvalSnapshot` to a fresh live evaluation scope.
    pub fn new(snapshot: &PartEvalSnapshot) -> Result<Self, String> {
        Ok(Self {
            generation: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1)),
            snapshot: snapshot.clone(),
        })
    }

    /// Borrow self as a `HasEvaluationScope` owner.
    pub fn history(&self) -> &Self {
        self
    }

    /// Borrow the immutable replay snapshot.
    pub fn snapshot(&self) -> &PartEvalSnapshot {
        &self.snapshot
    }
}

impl HasEvaluationScope for SnapshotReplay {
    fn evaluation_scope(&self) -> EvaluationScope {
        EvaluationScope::new(&self.generation, 1)
    }
}

impl PartHistoryOwner for SnapshotReplay {
    fn current_part_snapshot(&self) -> PartEvalSnapshot {
        self.snapshot.clone()
    }
}

impl PartEvalSource for PartEvalSnapshot {
    fn parameters(&self) -> &ParameterCollection<u64> {
        &self.parameters
    }
    fn sketches(&self) -> &DocumentSketches {
        &self.sketches
    }
    fn work_geometry(&self) -> &FeatureSequence<WorkGeometryDefinition> {
        &self.work_geometry
    }
    fn model_states(&self) -> Option<&ModelStateMembers> {
        self.model_states.as_ref()
    }
    fn ipart_factory(&self) -> Option<&IpartFactory> {
        self.ipart_factory.as_ref()
    }
    fn to_part_eval_snapshot(&self) -> PartEvalSnapshot {
        self.clone()
    }
}

/// Candidate inputs and their original owner, retained across one accepted edit.
pub struct PartCandidateGuard {
    source: EvaluationScope,
    candidate: PartEvalSnapshot,
}

impl PartCandidateGuard {
    /// Capture the candidate while its source owner remains current.
    pub fn capture<H: PartHistoryOwner + ?Sized>(
        source: &EvaluationScope,
        candidate: &PartEvalSnapshot,
        owner: &H,
    ) -> Result<Self, String> {
        if !source.is_current(owner) {
            return Err("part candidate guard: expected its current source history".into());
        }
        Ok(Self {
            source: source.clone(),
            candidate: candidate.clone(),
        })
    }

    /// Check the accepted transition and all replay inputs.
    pub fn matches<H: PartHistoryOwner + ?Sized>(
        &self,
        transition: &EvaluationTransition,
        owner: &H,
    ) -> bool {
        transition.matches(&self.source, owner)
            && self
                .candidate
                .part_replay_change(&owner.current_part_snapshot())
                .is_none()
    }
}

/// Report summary for a batch sketch solve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartSketchSolveReport {
    pub cancelled: bool,
}

/// Result of solving one or more sketches against current part datums.
pub struct PartSketchSolveOutcome {
    pub candidate: DocumentSketches,
    pub report: PartSketchSolveReport,
}

impl PartEvalSnapshot {
    /// Compare member/factory metadata fields carried by this evaluation snapshot.
    pub fn same_metadata_recipe(&self, other: &Self) -> bool {
        self.model_states == other.model_states && self.ipart_factory == other.ipart_factory
    }
    /// Build the current member's effective feature sequence applying model-state and iPart overrides.
    pub fn effective_work_geometry(&self) -> FeatureSequence<WorkGeometryDefinition> {
        if self.model_states.is_none() && self.ipart_factory.is_none() {
            return self.work_geometry.clone();
        }
        self.work_geometry
            .with_effective_suppression(|id, authored| {
                let state = self
                    .model_states
                    .as_ref()
                    .map_or(authored, |states| states.suppressed(id.0, authored));
                self.ipart_factory
                    .as_ref()
                    .map_or(state, |factory| factory.suppressed(id.0, state))
            })
    }

    /// Read effective suppression in the active member.
    pub fn feature_suppressed(&self, id: FeatureId) -> Result<bool, FeatureSequenceError> {
        let authored = self.work_geometry.get(id)?.suppressed();
        let state = self
            .model_states
            .as_ref()
            .map_or(authored, |states| states.suppressed(id.0, authored));
        Ok(self
            .ipart_factory
            .as_ref()
            .map_or(state, |factory| factory.suppressed(id.0, state)))
    }

    /// Solve one sketch using evaluated part datums for projected point anchors.
    pub fn solve_one_document_sketch_with_datums(
        &self,
        id: DocumentSketchId,
        opt: SketchSolveLimits,
        cancelled: impl FnMut() -> bool,
        datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    ) -> Result<PartSketchSolveOutcome, SketchError> {
        let (candidate, cancelled) =
            solve_one_with_project(&self.sketches, &self.parameters, id, opt, cancelled, |p| {
                crate::sketch_projection::project_placed_points_with_datums(p, datums)
            })?;
        Ok(PartSketchSolveOutcome {
            candidate,
            report: PartSketchSolveReport { cancelled },
        })
    }

    /// Solve pending sketches using evaluated part datums for projected point anchors.
    pub fn solve_pending_document_sketches_with_datums(
        &self,
        options: SketchSolveLimits,
        cancelled: impl FnMut() -> bool,
        datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    ) -> PartSketchSolveOutcome {
        let (sketches, cancelled) = self.sketches.solve_pending_with_limits(
            &self.parameters,
            options.max_iterations,
            options.max_trial_steps,
            options.relative_tolerance,
            options.rank_tolerance,
            cancelled,
            |placed| crate::sketch_projection::project_placed_points_with_datums(placed, datums),
        );
        PartSketchSolveOutcome {
            candidate: sketches,
            report: PartSketchSolveReport { cancelled },
        }
    }
}

fn solve_one_with_project(
    sketches: &DocumentSketches,
    params: &oblikovati_parameters::ParameterSheet,
    id: DocumentSketchId,
    o: SketchSolveLimits,
    cancelled: impl FnMut() -> bool,
    project: impl Fn(
        &oblikovati_sketch::PlacedSketch,
    ) -> Result<Vec<oblikovati_sketch::SketchPoint2D>, SketchError>,
) -> Result<(DocumentSketches, bool), SketchError> {
    sketches.solve_one_with_limits(
        id,
        params,
        o.max_iterations,
        o.max_trial_steps,
        o.relative_tolerance,
        o.rank_tolerance,
        cancelled,
        project,
    )
}
