// SPDX-License-Identifier: GPL-2.0-only
//! Run and adopt named-part recomputes on the document owner.
use crate::{DocumentSession, TransactionObserver};
use oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, EvaluationFailure, NamedSolid, PrismResolutionPolicy,
};
use oblikovati_model::feature::work_geometry::WorkGeometryEvaluation;
use oblikovati_model::identity::DocumentGuid;

type SketchRecompute =
    crate::part_evaluation::CompletedPartSketchRecompute<NamedSolid, EvaluationFailure>;

impl<O: TransactionObserver> DocumentSession<O> {
    pub(crate) fn recompute_owned_part(
        &mut self,
        document: DocumentGuid,
        policy: Option<PrismResolutionPolicy>,
        attempts: &mut u64,
    ) -> Result<(), String> {
        if self.recompute_owned_incremental(document, policy, attempts)? {
            return Ok(());
        }
        if self.snapshot().requires_named_part_replay() {
            *attempts = attempts.saturating_add(1);
            let mut evaluator = CertifiedNamedSolidEvaluator::with_optional_policy(
                self.history(),
                document,
                policy,
            )
            .with_derived_sources(&self.derived_sources);
            let request = self.prepare_part_evaluation();
            let solve_options = self.sketch_solve_options();
            let completed = match policy {
                Some(policy) => oblikovati_martensite::with_prewarmed_sketch_regions(
                    self.snapshot(),
                    policy,
                    || request.recompute_sketches_with_checkpoints(&mut evaluator, solve_options),
                ),
                None => request.recompute_sketches_with_checkpoints(&mut evaluator, solve_options),
            }
            .map_err(|error| error.to_string())?;
            if self.adopt_owned_sketch_checkpoints(policy, completed)? {
                return Ok(());
            }
        }
        self.recompute_owned_full_part(document, policy, attempts)
    }

    fn recompute_owned_incremental(
        &mut self,
        document: DocumentGuid,
        policy: Option<PrismResolutionPolicy>,
        attempts: &mut u64,
    ) -> Result<bool, String> {
        let Some(previous) = self
            .owned_checkpoint_slot(policy)
            .and_then(|slot| slot.previous_checkpoints(self))
        else {
            return Ok(false);
        };
        let previous =
            previous.try_map_bodies(|_, body| body.rebind_scope(self.history(), document))?;
        let options = self
            .snapshot()
            .requires_named_part_replay()
            .then(|| self.sketch_solve_options());
        let scope = self.history.evaluation_scope();
        let mut evaluator =
            CertifiedNamedSolidEvaluator::with_optional_policy(self.history(), document, policy)
                .with_derived_sources(&self.derived_sources);
        let replayed = previous
            .replay_incremental(
                &self.snapshot().part_eval_snapshot(),
                &mut evaluator,
                options.map(oblikovati_model::history::DocumentSnapshot::part_solve_limits),
                || scope.is_superseded(),
            )
            .map_err(|error| error.to_string())?;
        if replayed.evaluated_features > 0 {
            *attempts = attempts.saturating_add(1);
        }
        if options.is_some()
            && !self
                .snapshot()
                .sketches
                .same_evaluated_state(&replayed.sketches)
        {
            self.recompute_sketches(self.sketch_solve_options(), || false)
                .map_err(|error| error.to_string())?;
            return Ok(false);
        }
        self.install_incremental_named_replay(
            policy,
            replayed.checkpoints,
            replayed.evaluated_features,
        );
        Ok(true)
    }

    pub(crate) fn inspect_owned_sketch_datums(
        &self,
        document: DocumentGuid,
        policy: Option<PrismResolutionPolicy>,
    ) -> Result<WorkGeometryEvaluation, String> {
        self.recompute_owned_sketches(document, policy)?
            .inspection_datums(self)
            .map_err(|error| error.to_string())
    }

    fn recompute_owned_sketches(
        &self,
        document: DocumentGuid,
        policy: Option<PrismResolutionPolicy>,
    ) -> Result<SketchRecompute, String> {
        let mut evaluator =
            CertifiedNamedSolidEvaluator::with_optional_policy(self.history(), document, policy)
                .with_derived_sources(&self.derived_sources);
        self.prepare_part_evaluation()
            .recompute_sketches(&mut evaluator, self.sketch_solve_options())
            .map_err(|error| error.to_string())
    }

    fn recompute_owned_full_part(
        &mut self,
        document: DocumentGuid,
        policy: Option<PrismResolutionPolicy>,
        attempts: &mut u64,
    ) -> Result<(), String> {
        let mut evaluator =
            CertifiedNamedSolidEvaluator::with_optional_policy(self.history(), document, policy)
                .with_derived_sources(&self.derived_sources);
        *attempts = attempts.saturating_add(1);
        let request = self.prepare_part_evaluation();
        let completed = match policy {
            Some(policy) => oblikovati_martensite::with_prewarmed_sketch_regions(
                self.snapshot(),
                policy,
                || request.evaluate_checkpoints(&mut evaluator),
            ),
            None => request.evaluate_checkpoints(&mut evaluator),
        }
        .map_err(|error| error.to_string())?;
        self.adopt_owned_full_checkpoints(policy, completed)
    }
}
