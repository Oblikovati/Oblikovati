// SPDX-License-Identifier: GPL-2.0-only
use super::{PartFeatureDefinition, PartFeatureProgramError, body_resolution::resolve_body_face};
use crate::{
    feature::{
        FeatureHealthRecord, FeatureId, FeatureReplayController,
        sketch_prism::SketchPrismError,
        surfacing_feature::LiveInputs,
        work_geometry::{WorkGeometryError, WorkGeometryEvaluation},
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::{borrow::Cow, collections::BTreeMap};

trait ReplayObserver:
    FnMut(
    &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>],
)
{
}

impl<
    F: FnMut(
        &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
        &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>],
    ),
> ReplayObserver for F
{
}
/// One blend operation selected before construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartBlendKind {
    Fillet,
    Chamfer,
}
/// Current ordered diagnostics; these errors are not stored in authored recipes.
#[derive(Clone, Debug, PartialEq)]
pub enum PartFeatureFailure<Failure> {
    Datum(Box<WorkGeometryError>),
    Metadata(Box<WorkGeometryError>),
    Inputs(SketchPrismError),
    SweepInput(Box<crate::feature::sketch_sweep::SketchSweepError>),
    RevolveInput(Box<crate::feature::sketch_revolve::SketchRevolveError>),
    CoilInput(String),
    EmbossInput(String),
    RibInput(String),
    DecalInput(String),
    DerivedPartInput(String),
    ImportedModelInput(String),
    UnwrapInput(String),
    LoftInput(String),
    Kernel(Failure),
    BodyReference(String),
    FilletInput(String),
    ChamferInput(String),
    HoleInput(String),
    DraftInput(String),
    ThreadInput(String),
    DeleteFaceInput(String),
    ReplaceFaceInput(String),
    DirectEditInput(String),
    SplitInput(String),
    StitchInput(String),
    SculptInput(String),
    SurfaceTrimInput(String),
    MarkInput(String),
    FinishInput(String),
    IMateInput(String),
    RuledSurfaceInput(String),
    ShellInput(String),
    SimplifyInput(String),
    MoveBodyInput(String),
    Unsupported(String),
}
/// Derived results from a fresh replay. This does not implement the complete extrude operation or a prefix cache.
#[derive(Clone)]
pub struct PartFeatureEvaluation<Body, Failure> {
    pub(super) datums: WorkGeometryEvaluation,
    pub(super) bodies: BTreeMap<super::body_lineage::BodySlot, Body>,
    pub(super) body_lineage: super::body_lineage::BodyLineageIndex,
    pub(super) deleted: BTreeMap<FeatureId, Vec<u8>>,
    pub(super) patterns: BTreeMap<FeatureId, super::PatternTrace>,
    /// The names of bodies in the file of an import, by the reference key of the body.
    pub(super) file_names: BTreeMap<FeatureId, BTreeMap<String, String>>,
    /// The body geometry that surfacing features read; a later body does not change it.
    pub(super) live_inputs: LiveInputs,
    pub(super) health: Vec<FeatureHealthRecord<PartFeatureFailure<Failure>>>,
    pub(super) perf: BTreeMap<FeatureId, super::FeaturePerfRecord>,
    pub(super) source: Option<std::sync::Arc<DocumentSnapshot>>,
}
/// One ordered part result and the solved sketches that produced it.
pub type RecomputedPart<Body, Failure> = (
    PartFeatureEvaluation<Body, Failure>,
    crate::document_sketch::DocumentSketches,
);
pub(super) type PartReplayCandidate<'a, Body, Failure> = (
    PartFeatureEvaluation<Body, Failure>,
    Cow<'a, DocumentSnapshot>,
);
impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    /// Copy the body places that the sketches of this replay read.
    /// Example: `document.keep_sketch_frames(replay.sketch_frames())`
    pub(crate) fn sketch_frames(&self) -> crate::feature::work_geometry::EvaluatedSketchFrames {
        self.datums.sketch_frames()
    }

    /// Copy the datum results and their ordered health from this replay.
    /// Example: `let datums = replay.datum_evaluation();` for datum queries.
    pub fn datum_evaluation(&self) -> WorkGeometryEvaluation {
        let mut datums = self.datums.clone();
        datums.health = self.health.iter().filter_map(datum_health).collect();
        if let Some(source) = &self.source
            && !datums.has_part_source_for(source)
        {
            datums.bind_part_source(std::sync::Arc::clone(source));
        }
        datums
    }
    /// Where an attached point is on its parent, without a copy of the datums.
    /// Example: `replay.attached_place(id)` for the flags of a point.
    pub(crate) fn attached_place(
        &self,
        id: FeatureId,
    ) -> Option<crate::kernel::body_queries::attached_place::AttachedPlace> {
        self.datums.attached_place(id).copied()
    }
    pub(super) fn empty() -> Self {
        Self {
            datums: WorkGeometryEvaluation::default(),
            bodies: BTreeMap::new(),
            body_lineage: super::body_lineage::BodyLineageIndex::default(),
            deleted: BTreeMap::new(),
            patterns: BTreeMap::new(),
            file_names: BTreeMap::new(),
            live_inputs: LiveInputs::default(),
            health: Vec::new(),
            perf: BTreeMap::new(),
            source: None,
        }
    }
    /// Inspect the exact body consumed by a successful deletion. Example: `evaluation.deleted_body(delete_id)`.
    pub fn deleted_body(&self, feature: FeatureId) -> Option<&[u8]> {
        self.deleted.get(&feature).map(Vec::as_slice)
    }
    /// Inspect a feature's current primary body; example: `evaluation.body(feature_id)` returns none for a failed feature.
    pub fn body(&self, feature: FeatureId) -> Option<&Body> {
        self.bodies.get(&feature.into())
    }
    /// Find the current body descended from a producer; example: `evaluation.body_from_source(feature)?`.
    pub fn body_from_source(&self, source: FeatureId) -> Result<&Body, String> {
        let owners: Vec<_> = self.body_lineage.candidates(source).collect();
        let [owner] = owners.as_slice() else {
            return Err(format!(
                "body source {source:?}, owners {owners:?}: expected one current body"
            ));
        };
        self.bodies.get(owner).ok_or_else(|| {
            format!("body source {source:?}, owner {owner:?}: expected a current body")
        })
    }
    /// Borrow successful bodies in replay order; example: `evaluation.ordered_bodies().collect::<Vec<_>>()`.
    pub fn ordered_bodies(&self) -> impl Iterator<Item = &Body> {
        self.ordered_body_outputs().map(|(_, body)| body)
    }
    /// Enumerate each live body with its producer, in Part replay and output order.
    /// Example: `evaluation.ordered_body_outputs().collect::<Vec<_>>()`.
    pub fn ordered_body_outputs(&self) -> impl Iterator<Item = (FeatureId, &Body)> {
        self.health.iter().flat_map(|record| {
            self.bodies_for_feature(record.feature)
                .map(|body| (record.feature, body))
        })
    }
    /// Enumerate the current outputs produced by one feature.
    /// Example: `evaluation.bodies_for_feature(feature).count()`.
    pub fn bodies_for_feature(&self, feature: FeatureId) -> impl Iterator<Item = &Body> {
        self.bodies
            .range(super::body_lineage::BodySlot::feature_range(feature))
            .map(|(_, body)| body)
    }
    /// Inspect complete ordered health; example: `evaluation.health()` includes failures and their blocked readers.
    pub fn health(&self) -> &[FeatureHealthRecord<PartFeatureFailure<Failure>>] {
        &self.health
    }
    /// Transfer the primary output without cloning native state; example: `evaluation.into_body(feature_id)`.
    pub fn into_body(mut self, feature: FeatureId) -> Option<Body> {
        self.bodies.remove(&feature.into())
    }
}
impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    /// Resolve a prospective sketch support against this part result.
    /// Example: `part.datum_evaluation_for_face(&backend, &reference)?` before sketch creation.
    pub fn datum_evaluation_for_face(
        &self,
        backend: &PartKernelEvaluator<'_>,
        reference: &crate::feature::work_plane::WorkPlaneFaceReference,
    ) -> Result<WorkGeometryEvaluation, WorkGeometryError> {
        let plane = resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)?;
        let mut datums = self.datum_evaluation();
        datums.insert_sketch_face(reference, plane);
        Ok(datums)
    }
}
impl DocumentSnapshot {
    /// Replay every active datum and prism input with local failure quarantine.
    /// Example: `let result = snapshot.evaluate_part_features(&mut backend)?;` never reuses last-good outputs.
    pub fn evaluate_part_features(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
    ) -> Result<PartFeatureEvaluation<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        self.evaluate_part_features_cancellable(backend, || false)
    }
    /// Poll cancellation between entries and discard an incomplete report.
    /// Example: `snapshot.evaluate_part_features_cancellable(&mut backend, || scope.is_superseded())?`.
    pub fn evaluate_part_features_cancellable(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<PartFeatureEvaluation<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        self.replay_part_with_sketches(backend, None, &mut cancelled)
            .map(|(result, _)| result)
    }
    /// Recompute sketches in feature order using each current datum prefix.
    /// Example: `let (part, sketches) = snapshot.recompute_part_with_sketches(&mut backend, options)?`.
    pub fn recompute_part_with_sketches(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
        options: crate::eval_source::SketchSolveLimits,
    ) -> Result<RecomputedPart<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        self.recompute_part_with_sketches_cancellable(backend, options, || false)
    }
    /// Recompute an ordered part and discard all results on cancellation.
    /// Example: `snapshot.recompute_part_with_sketches_cancellable(&mut backend, options, || false)?`.
    pub fn recompute_part_with_sketches_cancellable(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
        options: crate::eval_source::SketchSolveLimits,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<RecomputedPart<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        let (part, candidate) =
            self.replay_part_with_sketches(backend, Some(options), &mut cancelled)?;
        Ok((part, candidate.into_owned().sketches))
    }
    fn replay_part_with_sketches<'a>(
        &'a self,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<PartReplayCandidate<'a, NamedSolid, EvaluationFailure>, PartFeatureProgramError>
    {
        self.replay_part_with_sketches_observed(backend, options, cancelled, &mut |_, _| {})
    }
    pub(super) fn replay_part_with_sketches_observed<'a>(
        &'a self,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
        observe: &mut impl FnMut(
            &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
            &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>],
        ),
    ) -> Result<PartReplayCandidate<'a, NamedSolid, EvaluationFailure>, PartFeatureProgramError>
    {
        let (mut evaluation, mut candidate) =
            self.run_observed_replay(backend, options, cancelled, observe)?;
        finalize_part_replay(self, &mut evaluation, &mut candidate, options, cancelled)?;
        Ok((evaluation, candidate))
    }

    fn run_observed_replay<'a, O: ReplayObserver>(
        &'a self,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
        observe: &mut O,
    ) -> Result<PartReplayCandidate<'a, NamedSolid, EvaluationFailure>, PartFeatureProgramError>
    {
        let (range, seq) = self.prepare_replay_sequence()?;
        let mut ctrl =
            FeatureReplayController::new_with_parameters(&seq, range, vec![], &self.parameters)
                .map_err(PartFeatureProgramError::Reads)?;
        let (mut eval, mut cand) = (PartFeatureEvaluation::empty(), Cow::Borrowed(self));
        eval.replay_observed(&mut cand, backend, &mut ctrl, options, cancelled, observe)?;
        finish_observed_replay(eval, cand, backend, ctrl)
    }

    fn prepare_replay_sequence(
        &self,
    ) -> Result<
        (
            crate::feature::FeatureReplayRange,
            crate::feature::FeatureSequence<PartFeatureDefinition>,
        ),
        PartFeatureProgramError,
    > {
        let range = self.part_replay_range()?;
        let seq = super::body_dependencies::with_replacement_reads(self.effective_work_geometry())?;
        Ok((range, seq))
    }
}

fn finalize_part_replay(
    original: &DocumentSnapshot,
    evaluation: &mut PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    candidate: &mut Cow<'_, DocumentSnapshot>,
    options: Option<crate::eval_source::SketchSolveLimits>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<(), PartFeatureProgramError> {
    if let Some(opts) = options {
        solve_pending_replay_sketches(candidate, evaluation, opts, cancelled)?;
    }
    bind_replay_sources(original, candidate, evaluation);
    Ok(())
}

fn solve_pending_replay_sketches(
    candidate: &mut Cow<'_, DocumentSnapshot>,
    evaluation: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    opts: crate::eval_source::SketchSolveLimits,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<(), PartFeatureProgramError> {
    let owned = candidate.to_mut();
    let solved = owned.solve_pending_document_sketches_with_datums(
        opts,
        &mut *cancelled,
        &evaluation.datums,
    );
    require_replay_current(
        solved.report.cancelled || cancelled(),
        evaluation.health.len(),
    )?;
    owned.sketches = solved.candidate;
    Ok(())
}

fn bind_replay_sources(
    original: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    evaluation: &mut PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) {
    let output = std::sync::Arc::new(candidate.clone());
    let input = if original.sketches.same_recipe(&candidate.sketches) {
        std::sync::Arc::clone(&output)
    } else {
        std::sync::Arc::new(original.clone())
    };
    evaluation
        .datums
        .bind_part_sources(input, std::sync::Arc::clone(&output));
    evaluation.source = Some(output);
}

type EvalReplayCtrl<'a> =
    FeatureReplayController<'a, PartFeatureDefinition, PartFeatureFailure<EvaluationFailure>>;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn replay(
        &mut self,
        snapshot: &mut Cow<'_, DocumentSnapshot>,
        backend: &mut PartKernelEvaluator<'_>,
        controller: &mut EvalReplayCtrl<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PartFeatureProgramError> {
        self.replay_observed(
            snapshot,
            backend,
            controller,
            options,
            cancelled,
            &mut |_, _| {},
        )
    }

    pub(super) fn refresh_sketch_references(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
    ) {
        let (mut faces, mut origins) = (BTreeMap::new(), BTreeMap::new());
        for sketch in snapshot.sketches.sketches() {
            let origin = sketch.frame_edit().and_then(|e| e.origin.as_ref());
            self.collect_sketch_origin(backend, origin, &mut origins);
            self.collect_sketch_face(backend, sketch.placement(), &mut faces);
        }
        self.datums.replace_sketch_faces(faces);
        self.datums.replace_sketch_frame_origins(origins);
    }

    fn collect_sketch_origin(
        &self,
        backend: &PartKernelEvaluator<'_>,
        origin: Option<&crate::document_sketch::SketchFrameOrigin>,
        origins: &mut BTreeMap<Vec<u8>, Result<[f64; 3], WorkGeometryError>>,
    ) {
        if let Some(crate::document_sketch::SketchFrameOrigin::Topology(r)) = origin {
            origins.entry(r.key().to_vec()).or_insert_with(|| {
                super::body_resolution::resolve_body_frame_origin(
                    &self.bodies,
                    &self.body_lineage,
                    backend,
                    r,
                )
            });
        }
    }

    fn collect_sketch_face(
        &self,
        backend: &PartKernelEvaluator<'_>,
        placement: crate::document_sketch::SketchPlacement,
        faces: &mut BTreeMap<Vec<u8>, Result<crate::sketch::SketchPlane, WorkGeometryError>>,
    ) {
        if let crate::document_sketch::SketchPlacement::Face(r) = placement {
            faces.entry(r.key().to_vec()).or_insert_with(|| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, &r)
            });
        }
    }

    pub(super) fn evaluate_entry(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        id: FeatureId,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let feature = snapshot.work_geometry.get(id).map_err(|_| {
            PartFeatureFailure::Datum(Box::new(WorkGeometryError::Unavailable {
                feature: id,
                expected: "existing part feature",
            }))
        })?;
        if feature.definition().requires_plain_plane_metadata() {
            feature
                .validate_plane_metadata()
                .map_err(|cause| PartFeatureFailure::Metadata(Box::new(cause)))?;
        }
        self.dispatch_feature_entry(snapshot, backend, feature)
    }
}

fn finish_observed_replay<'a>(
    mut eval: PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    candidate: Cow<'a, DocumentSnapshot>,
    backend: &PartKernelEvaluator<'_>,
    ctrl: FeatureReplayController<'_, PartFeatureDefinition, PartFeatureFailure<EvaluationFailure>>,
) -> Result<PartReplayCandidate<'a, NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
    eval.refresh_sketch_references(&candidate, backend);
    eval.health = ctrl.finish().map_err(PartFeatureProgramError::Reads)?;
    Ok((eval, candidate))
}
pub(super) use super::delete::require_replay_current;
#[path = "datum_health.rs"]
mod datum_health_projection;
use datum_health_projection::datum_health;
