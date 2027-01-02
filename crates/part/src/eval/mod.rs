// SPDX-License-Identifier: GPL-2.0-only
//! Single authoritative checkpointed `PartEvaluationService` backed by the concrete
//! `PartKernelEvaluator` and `PartReplayCheckpoints` (zero `PartFeatureEvaluator` shims).

pub(crate) mod body_display;
mod body_outline;
#[cfg(test)]
mod body_outline_tests;
mod body_pick;
pub(crate) mod body_wire;
mod datum_pick;
mod datum_shapes;
mod dress_up;
#[cfg(test)]
mod dress_up_tests;
mod edge_groups;
#[cfg(test)]
mod edge_groups_tests;
mod entity_places;
mod evaluated;
#[cfg(test)]
mod evaluated_tests;
mod export;
#[cfg(test)]
mod export_tests;
mod face_chains;
#[cfg(test)]
mod face_chains_tests;
mod face_curves;
mod face_wire;
mod health_text;
mod hlr_curves;
mod iso_pick;
mod item_outline;
mod item_pick;
#[cfg(test)]
mod item_pick_tests;
mod item_plane;
mod key_strokes;
mod keypoint_pick;
mod machining;
#[cfg(test)]
mod machining_tests;
mod mass;
mod mesh_export;
mod mixed_pick;
mod named_edge_curves;
mod only_profile;
mod origin_shapes;
mod overlap;
#[cfg(test)]
mod overlap_tests;
mod part_pattern;
mod profile_side;
mod projected_curves;
mod reference_mesh;
mod reference_shape;
#[cfg(test)]
mod reference_shape_tests;
mod row_item;
mod section_pick;
mod seen_edges;
mod silhouette;
mod sketch_overlay;
mod spatial_item;
mod surface_pick;
#[cfg(test)]
mod surface_pick_tests;
mod text_item;
mod vertex_point;
mod view_cut_curves;
#[cfg(test)]
mod view_edges_tests;
mod wrapped_cylinder;

pub(crate) use entity_places::EntityPlace;
pub use evaluated::{AssemblyBodySummary, EvaluatedPart, EvaluationStats};
pub(crate) use face_wire::to_wire_edge_geometry;

use crate::{
    document::{DerivedSources, PartDocument},
    eval_source::{PartEvalSnapshot, SketchSolveLimits},
    feature::part::PartReplayCheckpoints,
    kernel::{
        EvaluationFailure, NamedSolid, PartKernelEvaluator, PrismResolution, PrismResolutionPolicy,
    },
    locators::LocatorCache,
};
use oblikovati_api::wire::{FacetSetResult, StrokeSetResult};
use oblikovati_foundation::{DocumentGuid, DomainError, EvaluationScope};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

/// Single authoritative Part evaluation service owning per-feature checkpoints and replay counts.
pub struct PartEvaluationService {
    policy: PrismResolutionPolicy,
    scope_owner: Arc<AtomicU64>,
    scope_epoch: u64,
    document_guid: Option<DocumentGuid>,
    checkpoints: Option<PartReplayCheckpoints<NamedSolid, EvaluationFailure>>,
    published_revision: Option<Arc<()>>,
    published_sources: Option<Arc<DerivedSources>>,
    published_result: Option<EvaluatedPart>,
    total_feature_evaluations: u64,
    transient_brep: crate::kernel::TransientBrepRegistry,
    facet_cache: BTreeMap<(usize, u64), FacetSetResult>,
    stroke_cache: BTreeMap<(usize, u64), StrokeSetResult>,
    locators: Arc<Mutex<LocatorCache>>,
}

pub(crate) fn default_part_policy() -> PrismResolutionPolicy {
    let reference = PrismResolution {
        version: 1,
        weld: crate::tolerances::COARSE_SOLVER_TOL,
        sew: crate::tolerances::PLANARITY_SEW_TOL,
        angular: crate::tolerances::PART_POLICY_ANGULAR_TOL,
        display_chordal: crate::tolerances::DEFAULT_DISPLAY_CHORDAL_TOL_CM,
        display_angular: 0.25,
        maximum_tolerance: crate::tolerances::DEFAULT_MAX_TOL_CM,
    };
    PrismResolutionPolicy::ModelRelative {
        reference,
        reference_size: 10.0,
        minimum_size: crate::tolerances::PART_POLICY_MIN_MODEL_SIZE_CM,
    }
}

impl Default for PartEvaluationService {
    fn default() -> Self {
        Self::with_policy(default_part_policy())
    }
}

/// A replay finds the body places itself; the places of the last evaluation can be wrong now.
fn replay_snapshot(doc: &PartDocument) -> PartEvalSnapshot {
    PartEvalSnapshot {
        sketch_frames: Default::default(),
        ..doc.to_eval_snapshot()
    }
}

impl PartEvaluationService {
    /// Construct a service with the default certified Martensite resolution policy.
    pub fn new() -> Self {
        Self::default()
    }

    /// Construct a service with an explicit Martensite resolution policy.
    pub fn with_policy(policy: PrismResolutionPolicy) -> Self {
        Self {
            policy,
            scope_owner: Arc::new(AtomicU64::new(1)),
            scope_epoch: 1,
            document_guid: None,
            checkpoints: None,
            published_revision: None,
            published_sources: None,
            published_result: None,
            total_feature_evaluations: 0,
            transient_brep: crate::kernel::TransientBrepRegistry::new(),
            facet_cache: BTreeMap::new(),
            stroke_cache: BTreeMap::new(),
            locators: Default::default(),
        }
    }

    /// Cumulative count of kernel feature evaluations executed by this service.
    pub const fn total_feature_evaluations(&self) -> u64 {
        self.total_feature_evaluations
    }

    /// Number of retained per-feature prefix checkpoints currently cached.
    pub fn checkpoint_count(&self) -> usize {
        self.checkpoints
            .as_ref()
            .map_or(0, PartReplayCheckpoints::len)
    }

    /// Borrow the session-scoped transient B-Rep handle registry owned by this evaluation service.
    pub(crate) fn transient_brep(&self) -> &crate::kernel::TransientBrepRegistry {
        &self.transient_brep
    }

    /// Mutably borrow the session-scoped transient B-Rep handle registry.
    pub(crate) fn transient_brep_mut(&mut self) -> &mut crate::kernel::TransientBrepRegistry {
        &mut self.transient_brep
    }

    pub(crate) fn cached_facets(&self, body: usize, tolerance: f64) -> Option<&FacetSetResult> {
        self.facet_cache.get(&(body, tolerance.to_bits()))
    }

    pub(crate) fn store_facets(&mut self, body: usize, tolerance: f64, res: FacetSetResult) {
        self.facet_cache.insert((body, tolerance.to_bits()), res);
    }

    pub(crate) fn facet_tolerances(&self, body: usize) -> Vec<f64> {
        let mut tols: Vec<f64> = self
            .facet_cache
            .keys()
            .filter(|(b, _)| *b == body)
            .map(|(_, bits)| f64::from_bits(*bits))
            .collect();
        tols.sort_by(f64::total_cmp);
        tols
    }

    pub(crate) fn cached_strokes(&self, body: usize, tolerance: f64) -> Option<&StrokeSetResult> {
        self.stroke_cache.get(&(body, tolerance.to_bits()))
    }

    pub(crate) fn store_strokes(&mut self, body: usize, tolerance: f64, res: StrokeSetResult) {
        self.stroke_cache.insert((body, tolerance.to_bits()), res);
    }

    pub(crate) fn stroke_tolerances(&self, body: usize) -> Vec<f64> {
        let mut tols: Vec<f64> = self
            .stroke_cache
            .keys()
            .filter(|(b, _)| *b == body)
            .map(|(_, bits)| f64::from_bits(*bits))
            .collect();
        tols.sort_by(f64::total_cmp);
        tols
    }

    /// Clear all cached checkpoints and published results.
    pub fn clear(&mut self) {
        self.scope_epoch = self.scope_epoch.saturating_add(1);
        self.scope_owner.store(self.scope_epoch, Ordering::Release);
        self.document_guid = None;
        self.checkpoints = None;
        self.published_revision = None;
        self.published_sources = None;
        self.published_result = None;
        self.facet_cache.clear();
        self.stroke_cache.clear();
    }

    /// Evaluate `doc` incrementally, solving dirty parameterized sketches first so
    /// checkpoint digests are never stale, and updating the published cache.
    pub fn evaluate(&mut self, doc: &mut PartDocument) -> Result<EvaluatedPart, DomainError> {
        doc.solve_dirty_sketches()?;
        if self.is_exact_cache_hit(doc)
            && let Some(cached) = &self.published_result
        {
            let result = self.cache_hit_result(doc, cached);
            doc.keep_sketch_frames(result.evaluation().sketch_frames());
            return Ok(result);
        }
        self.reset_if_foreign_document(doc.guid());
        let snapshot = replay_snapshot(doc);
        let (checkpoints, solved_sketches, kernel_evals, evaluated_features) =
            self.run_incremental(doc.guid(), doc.derived_sources(), &snapshot)?;
        doc.adopt_solved_sketches(solved_sketches);
        self.total_feature_evaluations += kernel_evals;
        let result = self.build_result(doc, &checkpoints, evaluated_features);
        self.publish_evaluation(doc, checkpoints, &result);
        doc.keep_evaluated_places(&result);
        Ok(result)
    }

    fn publish_evaluation(
        &mut self,
        doc: &PartDocument,
        checkpoints: PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
        result: &EvaluatedPart,
    ) {
        self.checkpoints = Some(checkpoints);
        self.published_revision = Some(doc.revision().clone());
        self.published_sources = Some(Arc::clone(doc.derived_sources()));
        self.published_result = Some(result.clone());
        self.facet_cache.clear();
        self.stroke_cache.clear();
    }

    /// Preview a candidate edit by reusing clean prefix checkpoints WITHOUT mutating the
    /// committed checkpoint cache (cancelled previews leave zero cache corruption).
    pub fn preview_edit(
        &mut self,
        candidate: &mut PartDocument,
    ) -> Result<EvaluatedPart, DomainError> {
        candidate.solve_dirty_sketches()?;
        let snapshot = replay_snapshot(candidate);
        let (checkpoints, _, kernel_evals, evaluated_features) =
            self.run_incremental(candidate.guid(), candidate.derived_sources(), &snapshot)?;
        self.total_feature_evaluations += kernel_evals;
        Ok(self.build_result(candidate, &checkpoints, evaluated_features))
    }

    fn is_exact_cache_hit(&self, doc: &PartDocument) -> bool {
        self.document_guid == Some(doc.guid())
            && self
                .published_revision
                .as_ref()
                .is_some_and(|revision| Arc::ptr_eq(revision, doc.revision()))
            && self.checkpoints.is_some()
    }

    fn cache_hit_result(&self, doc: &PartDocument, cached: &EvaluatedPart) -> EvaluatedPart {
        let total_features = doc.features().effective_end();
        cached.with_stats(EvaluationStats {
            evaluated_features: 0,
            reused_prefix_features: total_features,
            cache_hit: true,
            total_service_evaluations: self.total_feature_evaluations,
        })
    }

    fn reset_if_foreign_document(&mut self, guid: DocumentGuid) {
        if self.document_guid.is_some_and(|current| current != guid) {
            self.clear();
        }
        self.document_guid = Some(guid);
    }

    fn current_scope(&self) -> EvaluationScope {
        EvaluationScope::new(&self.scope_owner, self.scope_epoch)
    }

    fn run_incremental(
        &self,
        guid: DocumentGuid,
        derived: &Arc<DerivedSources>,
        snapshot: &PartEvalSnapshot,
    ) -> Result<ReplayOutput, DomainError> {
        let scope = self.current_scope();
        let kernel = PartKernelEvaluator::with_policy(&scope, guid, self.policy);
        let mut kernel = kernel.with_derived_sources(derived);
        if let Some(prev) = self
            .checkpoints
            .as_ref()
            .filter(|_| self.document_guid == Some(guid) && self.has_checkpoints_of(derived))
        {
            return replay_from_checkpoints(prev, snapshot, &mut kernel);
        }
        replay_full(snapshot, &mut kernel)
    }

    /// A checkpoint keeps the body of its source, so another source needs a full evaluation.
    fn has_checkpoints_of(&self, derived: &Arc<DerivedSources>) -> bool {
        let evaluated = self.published_sources.as_ref();
        evaluated.is_some_and(|sources| {
            Arc::ptr_eq(sources, derived) || (sources.is_empty() && derived.is_empty())
        })
    }

    fn build_result(
        &self,
        doc: &PartDocument,
        checkpoints: &PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
        evaluated_features: usize,
    ) -> EvaluatedPart {
        let stats = self.make_stats(checkpoints.result().health().len(), evaluated_features);
        let mut result = EvaluatedPart::new(
            doc.generation(),
            doc.guid(),
            Arc::clone(&self.scope_owner),
            self.current_scope(),
            checkpoints.result().clone(),
            stats,
        );
        result.locators = Arc::clone(&self.locators);
        result.with_names_of(doc)
    }

    fn make_stats(&self, total: usize, evaluated_features: usize) -> EvaluationStats {
        EvaluationStats {
            evaluated_features,
            reused_prefix_features: total.saturating_sub(evaluated_features),
            cache_hit: evaluated_features == 0,
            total_service_evaluations: self.total_feature_evaluations,
        }
    }
}

type ReplayOutput = (
    PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
    oblikovati_sketch::DocumentSketches,
    u64,
    usize,
);

fn replay_from_checkpoints(
    prev: &PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
    snapshot: &PartEvalSnapshot,
    kernel: &mut PartKernelEvaluator<'_>,
) -> Result<ReplayOutput, DomainError> {
    let inc = prev
        .replay_incremental(snapshot, kernel, Some(SketchSolveLimits::default()), || {
            false
        })
        .map_err(|e| replay_err("incremental part replay", e))?;
    Ok((
        inc.checkpoints,
        inc.sketches,
        kernel.eval_counts().total as u64,
        inc.evaluated_features,
    ))
}

fn replay_full(
    snapshot: &PartEvalSnapshot,
    kernel: &mut PartKernelEvaluator<'_>,
) -> Result<ReplayOutput, DomainError> {
    let limits = SketchSolveLimits::default();
    let (checkpoints, sketches) = snapshot
        .recompute_part_with_checkpoints_cancellable(kernel, limits, || false)
        .map_err(|e| replay_err("part replay", e))?;
    let evaluated = checkpoints.result().health().len();
    Ok((
        checkpoints,
        sketches,
        kernel.eval_counts().total as u64,
        evaluated,
    ))
}

fn replay_err(subject: &str, err: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: err.to_string(),
    }
}
