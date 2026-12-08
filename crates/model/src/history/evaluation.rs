// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentEditHistory, DocumentSnapshot};
pub use oblikovati_foundation::{EvaluationScope, EvaluationTransition, HasEvaluationScope};

/// Candidate inputs and their original history, retained across one accepted edit.
/// This guard checks freshness only; it does not authorize native name restoration.
pub struct PartCandidateGuard {
    source: EvaluationScope,
    candidate: DocumentSnapshot,
}

impl PartCandidateGuard {
    /// Capture the candidate while its source is current.
    /// Example: `PartCandidateGuard::capture(&scope, &candidate, &history)?`.
    pub fn capture(
        source: &EvaluationScope,
        candidate: &DocumentSnapshot,
        history: &DocumentEditHistory,
    ) -> Result<Self, String> {
        if !source.is_current(history) {
            return Err("part candidate guard: expected its current source history".into());
        }
        Ok(Self {
            source: source.clone(),
            candidate: candidate.clone(),
        })
    }

    /// Check the accepted transition and all replay inputs.
    /// Example: `guard.matches(&transition, &history)` before restoring bodies.
    pub fn matches(
        &self,
        transition: &EvaluationTransition,
        history: &DocumentEditHistory,
    ) -> bool {
        transition_matches_part_candidate(transition, &self.source, &self.candidate, history)
    }
}

/// Check both source ownership and the committed candidate replay inputs.
pub fn transition_matches_part_candidate(
    transition: &EvaluationTransition,
    source: &EvaluationScope,
    candidate: &DocumentSnapshot,
    history: &DocumentEditHistory,
) -> bool {
    transition.matches(source, history)
        && candidate.part_replay_change(history.snapshot()).is_none()
}

/// An owned immutable evaluation recipe, separate from live history and its reservation state.
pub struct HistoryEvaluationSnapshot {
    snapshot: DocumentSnapshot,
    scope: EvaluationScope,
}

impl HistoryEvaluationSnapshot {
    /// Borrow the captured inputs; example: `job.snapshot().parameters.ids()` cannot edit live history.
    pub fn snapshot(&self) -> &DocumentSnapshot {
        &self.snapshot
    }

    /// Borrow the sealed ownership proof; example: `job.scope().is_superseded()` after an edit.
    pub fn scope(&self) -> &EvaluationScope {
        &self.scope
    }
}

impl HasEvaluationScope for DocumentEditHistory {
    fn evaluation_scope(&self) -> EvaluationScope {
        EvaluationScope::new(&self.generation, self.generation())
    }
}

impl DocumentEditHistory {
    /// Capture a sealed ownership proof without copying recipe inputs; example: `history.evaluation_scope()` for derived names.
    pub fn evaluation_scope(&self) -> EvaluationScope {
        <Self as HasEvaluationScope>::evaluation_scope(self)
    }

    /// Capture immutable recipe inputs and one authoritative generation counter.
    /// Example: `let job = history.evaluation_snapshot();` before releasing the owner borrow.
    pub fn evaluation_snapshot(&self) -> HistoryEvaluationSnapshot {
        HistoryEvaluationSnapshot {
            snapshot: self.current.clone(),
            scope: self.evaluation_scope(),
        }
    }
}
