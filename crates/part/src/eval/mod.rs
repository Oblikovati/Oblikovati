// SPDX-License-Identifier: GPL-2.0-only
//! Single checkpointed `PartEvaluationService` backed directly by Martensite Shared Kernel.
//!
//! Caches clean feature checkpoints by `(FeatureId, input_digest)` and replays strictly from
//! the earliest dirty feature, serving preview, commit, suppression, body queries, tessellation,
//! Drawing HLR, and Assembly consumers without duplicate full-part replays.

mod dispatch;
pub mod state;

pub use state::{AssemblyBodySummary, EvaluatedPart, EvaluationStats, FeatureHealth};

use crate::document::PartDocument;
use oblikovati_foundation::{DomainError, FeatureId};
use state::ReplayState;

#[derive(Clone)]
struct FeatureCheckpoint {
    feature_id: FeatureId,
    input_digest: [u8; 32],
    state: ReplayState,
}

/// Single authoritative Part evaluation service with per-feature checkpoint caching.
#[derive(Default)]
pub struct PartEvaluationService {
    checkpoints: Vec<FeatureCheckpoint>,
    published_generation: Option<u64>,
    published_result: Option<EvaluatedPart>,
    total_feature_evaluations: u64,
}

impl PartEvaluationService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cumulative count of individual feature evaluations executed by this service.
    pub const fn total_feature_evaluations(&self) -> u64 {
        self.total_feature_evaluations
    }

    /// Number of retained per-feature prefix checkpoints currently cached.
    pub fn checkpoint_count(&self) -> usize {
        self.checkpoints.len()
    }

    /// Return the latest published evaluation if it still matches `generation`.
    pub fn cached_for_generation(&self, generation: u64) -> Option<&EvaluatedPart> {
        (self.published_generation == Some(generation))
            .then_some(self.published_result.as_ref())
            .flatten()
    }

    /// Clear all cached checkpoints and published evaluation results.
    pub fn clear(&mut self) {
        self.checkpoints.clear();
        self.published_generation = None;
        self.published_result = None;
    }

    /// Evaluate `doc`, reusing clean prefix checkpoints and updating the published cache.
    pub fn evaluate(&mut self, doc: &PartDocument) -> Result<EvaluatedPart, DomainError> {
        let digests = compute_effective_digests(doc);
        if self.is_exact_cache_hit(doc.generation(), &digests)
            && let Some(cached) = &self.published_result
        {
            return Ok(cached.with_stats(EvaluationStats {
                evaluated_features: 0,
                reused_prefix_features: digests.len(),
                cache_hit: true,
                total_service_evaluations: self.total_feature_evaluations,
            }));
        }
        let prefix = self.matching_prefix_len(&digests);
        let (state, new_cps, evaluated) = self.replay_suffix(doc, &digests, prefix);
        self.checkpoints.truncate(prefix);
        self.checkpoints.extend(new_cps);
        let stats = EvaluationStats {
            evaluated_features: evaluated,
            reused_prefix_features: prefix,
            cache_hit: false,
            total_service_evaluations: self.total_feature_evaluations,
        };
        let result = EvaluatedPart::from_state(doc.generation(), &state, stats)?;
        self.published_generation = Some(doc.generation());
        self.published_result = Some(result.clone());
        Ok(result)
    }

    /// Preview a candidate edit by reusing clean prefix checkpoints WITHOUT modifying the
    /// committed checkpoint cache (cancelled previews leave zero cache corruption).
    pub fn preview_edit(&mut self, candidate: &PartDocument) -> Result<EvaluatedPart, DomainError> {
        let digests = compute_effective_digests(candidate);
        let prefix = self.matching_prefix_len(&digests);
        let (state, _, evaluated) = self.replay_suffix(candidate, &digests, prefix);
        let stats = EvaluationStats {
            evaluated_features: evaluated,
            reused_prefix_features: prefix,
            cache_hit: evaluated == 0,
            total_service_evaluations: self.total_feature_evaluations,
        };
        EvaluatedPart::from_state(candidate.generation(), &state, stats)
    }

    fn is_exact_cache_hit(&self, generation: u64, digests: &[(FeatureId, [u8; 32])]) -> bool {
        self.published_generation == Some(generation)
            && self.checkpoints.len() == digests.len()
            && self.matching_prefix_len(digests) == digests.len()
    }

    fn matching_prefix_len(&self, digests: &[(FeatureId, [u8; 32])]) -> usize {
        self.checkpoints
            .iter()
            .zip(digests.iter())
            .take_while(|(cp, (id, dig))| cp.feature_id == *id && cp.input_digest == *dig)
            .count()
    }

    fn replay_suffix(
        &mut self,
        doc: &PartDocument,
        digests: &[(FeatureId, [u8; 32])],
        prefix: usize,
    ) -> (ReplayState, Vec<FeatureCheckpoint>, usize) {
        let mut state = prefix
            .checked_sub(1)
            .and_then(|i| self.checkpoints.get(i))
            .map(|cp| cp.state.clone())
            .unwrap_or_default();
        let nodes = doc.features().effective_features();
        let mut added = Vec::with_capacity(nodes.len().saturating_sub(prefix));
        for idx in prefix..nodes.len() {
            dispatch::evaluate_node(&nodes[idx], &mut state, doc.sketches(), doc.parameters());
            self.total_feature_evaluations += 1;
            added.push(FeatureCheckpoint {
                feature_id: digests[idx].0,
                input_digest: digests[idx].1,
                state: state.clone(),
            });
        }
        let evaluated = nodes.len().saturating_sub(prefix);
        (state, added, evaluated)
    }
}

fn compute_effective_digests(doc: &PartDocument) -> Vec<(FeatureId, [u8; 32])> {
    let features = doc.features();
    (0..features.effective_len())
        .map(|idx| {
            let id = features.features()[idx].id();
            let digest = features.feature_input_digest(idx, doc.parameters(), doc.sketches());
            (id, digest)
        })
        .collect()
}
