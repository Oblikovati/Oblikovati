// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Mirror features (individual feature mirror and solid/surface mirror, #3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    pattern_tool_sources::ToolPatternEvalRequest,
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::ExtrusionPatternOccurrence,
        mirror::{
            MirrorComputeMethod, MirrorDefinition, MirrorMode, MirrorPlaneRef,
            ResolvedMirrorFeature, ResolvedMirrorPlane,
        },
        work_plane::WorkPlaneResolver,
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type EvalFail = PartFeatureFailure<EvaluationFailure>;

#[derive(Clone, Copy)]
struct MixedMirrorStep {
    feature: FeatureId,
    source_id: FeatureId,
    plane: ResolvedMirrorPlane,
    compute_method: MirrorComputeMethod,
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_mirror(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
    ) -> Result<(), EvalFail> {
        let plane = self.resolve_mirror_plane(definition)?;
        match definition.mode() {
            MirrorMode::Features => {
                self.evaluate_mirror_features(snapshot, backend, feature, definition, plane)
            }
            MirrorMode::Solid => self.evaluate_mirror_solid(backend, feature, definition, plane),
        }
    }

    pub(super) fn resolve_mirror_plane(
        &self,
        definition: &MirrorDefinition,
    ) -> Result<ResolvedMirrorPlane, EvalFail> {
        let recipe = definition.recipe();
        let own_frame = MirrorPlaneRef::Custom {
            origin: recipe.origin,
            normal: recipe.normal,
        };
        self.resolve_plane_ref(recipe.plane_ref.unwrap_or(own_frame))
            .map_err(PartFeatureFailure::Unsupported)
    }

    /// The place of a mirror plane at this moment of the replay. A work plane can move.
    pub(super) fn resolve_plane_ref(
        &self,
        plane: MirrorPlaneRef,
    ) -> Result<ResolvedMirrorPlane, String> {
        let (origin, normal) = match plane {
            MirrorPlaneRef::Origin(plane) => ([0.0; 3], plane.normal()),
            MirrorPlaneRef::Custom { origin, normal } => (origin, normal),
            MirrorPlaneRef::WorkPlane(plane) => {
                let frame = self
                    .datums
                    .plane(plane)
                    .map_err(|cause| cause.to_string())?;
                (frame.recipe().origin, frame.normal())
            }
        };
        Ok(ResolvedMirrorPlane { origin, normal })
    }

    fn evaluate_mirror_features(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        def: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), EvalFail> {
        let srcs = &def.recipe().sources;
        if srcs.is_empty() {
            return Err(mirror_empty_err());
        }
        use MirrorSourceGroup as G;
        match classify_mirror_sources(snapshot, srcs) {
            G::Prisms => self.evaluate_mirror_prisms(snapshot, backend, feature, srcs, plane),
            G::Surfacing => self.evaluate_mirror_surfacing(backend, feature, def, plane),
            G::Tools => self.evaluate_mirror_tools(snapshot, backend, feature, srcs, plane),
            G::Mixed => self.evaluate_mirror_mixed_features(snapshot, backend, feature, def, plane),
        }
    }

    fn evaluate_mirror_tools(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        source_ids: &[FeatureId],
        plane: ResolvedMirrorPlane,
    ) -> Result<(), EvalFail> {
        let occurrences = [reflection_occurrence(plane)];
        let req = ToolPatternEvalRequest {
            feature,
            source_ids,
            occurrences: &occurrences,
            boundary: None,
            solid_mode: false,
        };
        self.evaluate_tool_pattern_sources(snapshot, backend, req)
    }

    fn evaluate_mirror_mixed_features(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), EvalFail> {
        let state = self.run_mixed_mirror_loop(snapshot, backend, feature, definition, plane)?;
        let slot = state.slot.ok_or_else(|| mirror_body_err("source"))?;
        let res = state
            .working
            .ok_or_else(|| mirror_body_err("mirrored result"))?;
        self.commit_mirror_feature_result(backend, feature, slot, &state.keys, res)
    }

    fn run_mixed_mirror_loop(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<MixedMirrorState, EvalFail> {
        let recipe = definition.recipe();
        let mut state = MixedMirrorState::default();
        for source_id in order_mirror_sources(snapshot, &recipe.sources) {
            let step = mixed_mirror_step(feature, source_id, plane, recipe.compute_method);
            state.working =
                Some(self.apply_mixed_mirror_step(snapshot, backend, step, &mut state)?);
        }
        Ok(state)
    }

    fn apply_mixed_mirror_step(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        step: MixedMirrorStep,
        state: &mut MixedMirrorState,
    ) -> Result<NamedSolid, EvalFail> {
        let authored = snapshot
            .work_geometry
            .get(step.source_id)
            .map_err(|c| PartFeatureFailure::Unsupported(c.to_string()))?;
        let def = authored.definition();
        let src_slot =
            self.record_mixed_mirror_slot(snapshot, backend, step.source_id, def, state)?;
        let active = match state.working.as_ref() {
            Some(body) => body,
            None => self.require_body(src_slot, "mirror feature target slot")?,
        };
        self.evaluate_one_mixed_mirror(snapshot, backend, step, def, active)
    }

    fn record_mixed_mirror_slot(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        source_id: FeatureId,
        definition: &PartFeatureDefinition,
        state: &mut MixedMirrorState,
    ) -> Result<BodySlot, EvalFail> {
        let (src_slot, key) = self.mirror_source_slot(snapshot, backend, source_id, definition)?;
        if state.slot.is_some_and(|existing| existing != src_slot) {
            return Err(PartFeatureFailure::BodyReference(format!(
                "mirror source {source_id:?}: expected all mirrored features on the same body"
            )));
        }
        state.slot = Some(src_slot);
        state.keys.push(key);
        Ok(src_slot)
    }

    fn evaluate_one_mixed_mirror(
        &self,
        snap: &DocumentSnapshot,
        b: &mut PartKernelEvaluator<'_>,
        step: MixedMirrorStep,
        def: &PartFeatureDefinition,
        body: &NamedSolid,
    ) -> Result<NamedSolid, EvalFail> {
        let occ = reflection_occurrence(step.plane);
        use PartFeatureDefinition as D;
        match def {
            D::SketchPrism(p) => self.eval_mixed_mirror_prism(snap, b, step, p, body, occ),
            D::SketchRevolve(_) | D::SketchSweep(_) | D::Mirror(_) => {
                self.eval_mixed_mirror_tool_step(snap, b, step, def, body, occ)
            }
            other => self.evaluate_non_prism_mixed_mirror(snap, b, step, other, body),
        }
    }

    fn eval_mixed_mirror_tool_step(
        &self,
        snap: &DocumentSnapshot,
        b: &mut PartKernelEvaluator<'_>,
        step: MixedMirrorStep,
        def: &PartFeatureDefinition,
        body: &NamedSolid,
        occ: ExtrusionPatternOccurrence,
    ) -> Result<NamedSolid, EvalFail> {
        self.evaluate_mixed_mirror_tool(snap, b, step.feature, (step.source_id, def), body, occ)
    }

    fn eval_mixed_mirror_prism(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        step: MixedMirrorStep,
        prism: &crate::feature::sketch_prism::SketchPrismDefinition,
        body: &NamedSolid,
        occ: ExtrusionPatternOccurrence,
    ) -> Result<NamedSolid, EvalFail> {
        let s = self.resolve_mirror_prism_source(snapshot, backend, step.source_id, prism, body)?;
        backend.evaluate_extrusion_pattern(step.feature, body, &[s], &[occ])
    }

    fn evaluate_non_prism_mixed_mirror(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        step: MixedMirrorStep,
        definition: &PartFeatureDefinition,
        body: &NamedSolid,
    ) -> Result<NamedSolid, EvalFail> {
        let target = self.resolve_non_prism_mirror_kind(snapshot, step.source_id, definition)?;
        let input = ResolvedMirrorFeature {
            plane: step.plane,
            compute_method: step.compute_method,
            target,
        };
        backend.evaluate_mirror_feature(step.feature, body, input)
    }

    fn commit_mirror_feature_result(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        feature: FeatureId,
        slot: BodySlot,
        target_keys: &[Vec<u8>],
        result: NamedSolid,
    ) -> Result<(), EvalFail> {
        for key in target_keys {
            backend
                .verify_body_reference(&result, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.commit_replaced_body(slot, feature, result)
    }

    fn evaluate_mirror_prisms(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        source_ids: &[FeatureId],
        plane: ResolvedMirrorPlane,
    ) -> Result<(), EvalFail> {
        let occ = [reflection_occurrence(plane)];
        if super::extrusion_pattern::has_multibody_prism_source(snapshot, source_ids) {
            let req = mirror_tool_req(feature, source_ids, &occ);
            return self.evaluate_multibody_prism_pattern(snapshot, backend, req);
        }
        self.evaluate_single_body_mirror_prisms(snapshot, backend, feature, source_ids, &occ)
    }

    fn evaluate_single_body_mirror_prisms(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        sources: &[FeatureId],
        occ: &[ExtrusionPatternOccurrence],
    ) -> Result<(), EvalFail> {
        let (slot, target_keys, prisms) = self.resolve_pattern_prism_sources(
            snapshot,
            backend,
            sources,
            "extrusion pattern",
            "mirror",
        )?;
        let res = backend.evaluate_extrusion_pattern(feature, &self.bodies[&slot], &prisms, occ)?;
        let keys: Vec<Vec<u8>> = target_keys.into_iter().map(<[u8]>::to_vec).collect();
        self.commit_mirror_feature_result(backend, feature, slot, &keys, res)
    }
}

#[derive(Default)]
struct MixedMirrorState {
    slot: Option<BodySlot>,
    keys: Vec<Vec<u8>>,
    working: Option<NamedSolid>,
}

enum MirrorSourceGroup {
    Prisms,
    Surfacing,
    Tools,
    Mixed,
}

fn classify_mirror_sources(
    snapshot: &DocumentSnapshot,
    sources: &[FeatureId],
) -> MirrorSourceGroup {
    let is_prism = |d: &PartFeatureDefinition| matches!(d, PartFeatureDefinition::SketchPrism(_));
    let is_surf = |d: &PartFeatureDefinition| matches!(d, PartFeatureDefinition::Surfacing(_));
    if all_sources_are(snapshot, sources, is_prism) {
        MirrorSourceGroup::Prisms
    } else if all_sources_are(snapshot, sources, is_surf) {
        MirrorSourceGroup::Surfacing
    } else if all_sources_are(
        snapshot,
        sources,
        super::pattern_tool_sources::is_tool_pattern_source,
    ) {
        MirrorSourceGroup::Tools
    } else {
        MirrorSourceGroup::Mixed
    }
}

fn mirror_empty_err() -> EvalFail {
    PartFeatureFailure::Unsupported("mirror: expected at least one source feature".into())
}

fn mixed_mirror_step(
    feature: FeatureId,
    source_id: FeatureId,
    plane: ResolvedMirrorPlane,
    compute_method: crate::feature::mirror::MirrorComputeMethod,
) -> MixedMirrorStep {
    MixedMirrorStep {
        feature,
        source_id,
        plane,
        compute_method,
    }
}

fn mirror_tool_req<'a>(
    feature: FeatureId,
    source_ids: &'a [FeatureId],
    occurrences: &'a [ExtrusionPatternOccurrence],
) -> ToolPatternEvalRequest<'a> {
    ToolPatternEvalRequest {
        feature,
        source_ids,
        occurrences,
        boundary: None,
        solid_mode: false,
    }
}

fn mirror_body_err(label: &str) -> EvalFail {
    PartFeatureFailure::BodyReference(format!("mirror: expected a {label} body"))
}

fn all_sources_are(
    snapshot: &DocumentSnapshot,
    sources: &[FeatureId],
    predicate: fn(&PartFeatureDefinition) -> bool,
) -> bool {
    sources.iter().all(|id| {
        snapshot
            .work_geometry
            .get(*id)
            .is_ok_and(|f| predicate(f.definition()))
    })
}

fn order_mirror_sources(snapshot: &DocumentSnapshot, sources: &[FeatureId]) -> Vec<FeatureId> {
    let features = snapshot.work_geometry.features();
    let mut ordered: Vec<_> = sources
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            let pos = features
                .iter()
                .position(|f| f.id() == id)
                .unwrap_or(usize::MAX - sources.len() + i);
            (pos, id)
        })
        .collect();
    ordered.sort_by_key(|(pos, _)| *pos);
    ordered.into_iter().map(|(_, id)| id).collect()
}

fn reflection_occurrence(plane: ResolvedMirrorPlane) -> ExtrusionPatternOccurrence {
    ExtrusionPatternOccurrence {
        offset: [1, 0],
        motion: crate::feature::move_body::ResolvedBodyMotion::Reflection {
            origin: plane.origin,
            normal: plane.normal,
        },
    }
}
