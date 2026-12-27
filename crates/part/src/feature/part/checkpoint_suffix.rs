// SPDX-License-Identifier: GPL-2.0-only
//! Build a new checkpoint set from an unchanged prefix and a replayed tail.
use super::{PartReplayCheckpoints, checkpoints::copy_state};
use crate::kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator};
use crate::{
    feature::{FeatureReplayController, FeatureReplayRange},
    history::DocumentSnapshot,
};
use std::{borrow::Cow, sync::Arc};

type EvalState = super::PartFeatureEvaluation<NamedSolid, EvaluationFailure>;
type EvalController<'a> = FeatureReplayController<
    'a,
    super::PartFeatureDefinition,
    super::PartFeatureFailure<EvaluationFailure>,
>;

impl PartReplayCheckpoints<NamedSolid, EvaluationFailure> {
    /// Replay a changed tail and retain its new feature boundaries.
    /// Example: `old.replay_with_checkpoints(&edited, &mut backend, || false)?`.
    /// The caller must validate the source generation, policy, and sketch inputs.
    pub fn replay_with_checkpoints(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Self, String> {
        self.replay_with_checkpoints_rebound(candidate, backend, |body| Ok(body.clone()), cancelled)
    }

    /// Replay a changed tail after rebinding only the starting boundary's bodies.
    #[allow(clippy::arc_with_non_send_sync)]
    pub fn replay_with_checkpoints_rebound(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        mut rebind: impl FnMut(&NamedSolid) -> Result<NamedSolid, String>,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Self, String> {
        let (start, prefix, range) = self.checkpoint_replay_prefix(candidate)?;
        let seq = replacement_sequence(candidate)?;
        let ctrl = build_suffix_controller(&seq, start, range.end, prefix, candidate)?;
        let source = Arc::new(candidate.clone());
        let mut states = self.states[..=start].to_vec();
        let result = prefix.try_map_bodies(|_, body| rebind(body))?;
        let input = SuffixInput::new(result, candidate, &source);
        let ctx = SuffixContext::new(backend, ctrl, &mut states);
        let final_state = run_checkpoint_suffix(input, ctx, &mut cancelled)?;
        *states.last_mut().expect("prefix boundary exists") = Arc::new(final_state);
        Ok(Self { states })
    }

    fn checkpoint_replay_prefix(
        &self,
        candidate: &DocumentSnapshot,
    ) -> Result<(usize, &Arc<EvalState>, FeatureReplayRange), String> {
        let change = self
            .result()
            .replay_change(candidate)
            .ok_or("part checkpoints: expected changed evaluated inputs")?;
        let prefix = self.states.get(change.start).ok_or_else(|| {
            format!(
                "part checkpoint {}: expected a retained prefix boundary",
                change.start
            )
        })?;
        let range = candidate.part_replay_range().map_err(|e| e.to_string())?;
        validate_checkpoint_range(change.start, range.end)?;
        Ok((change.start, prefix, range))
    }
}

fn replacement_sequence(
    candidate: &DocumentSnapshot,
) -> Result<crate::feature::FeatureSequence<super::PartFeatureDefinition>, String> {
    super::body_dependencies::with_replacement_reads(candidate.effective_work_geometry())
        .map_err(|e| e.to_string())
}

fn validate_checkpoint_range(start: usize, end: usize) -> Result<(), String> {
    if start > end {
        return Err(format!(
            "part checkpoint {start}, end {end}: expected a valid replay range"
        ));
    }
    Ok(())
}

fn build_suffix_controller<'a>(
    seq: &'a crate::feature::FeatureSequence<super::PartFeatureDefinition>,
    start: usize,
    end: usize,
    prefix: &EvalState,
    candidate: &'a DocumentSnapshot,
) -> Result<EvalController<'a>, String> {
    FeatureReplayController::new_with_parameters(
        seq,
        FeatureReplayRange { start, end },
        prefix.health.clone(),
        &candidate.parameters,
    )
    .map_err(|error| error.to_string())
}

struct SuffixInput<'a> {
    result: EvalState,
    candidate: &'a DocumentSnapshot,
    source: &'a Arc<DocumentSnapshot>,
}

impl<'a> SuffixInput<'a> {
    fn new(
        result: EvalState,
        candidate: &'a DocumentSnapshot,
        source: &'a Arc<DocumentSnapshot>,
    ) -> Self {
        Self {
            result,
            candidate,
            source,
        }
    }
}

struct SuffixContext<'a, 'b> {
    backend: &'a mut PartKernelEvaluator<'b>,
    ctrl: EvalController<'a>,
    states: &'a mut Vec<Arc<EvalState>>,
}

impl<'a, 'b> SuffixContext<'a, 'b> {
    fn new(
        backend: &'a mut PartKernelEvaluator<'b>,
        ctrl: EvalController<'a>,
        states: &'a mut Vec<Arc<EvalState>>,
    ) -> Self {
        Self {
            backend,
            ctrl,
            states,
        }
    }
}

#[allow(clippy::arc_with_non_send_sync)]
fn run_checkpoint_suffix(
    mut input: SuffixInput<'_>,
    mut ctx: SuffixContext<'_, '_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<EvalState, String> {
    let mut cow = Cow::Borrowed(input.candidate);
    let src = input.source;
    let mut rec = |s: &EvalState, h: &[_]| ctx.states.push(Arc::new(copy_state(s, h, src)));
    let (res, b, c) = (&mut input.result, &mut *ctx.backend, &mut ctx.ctrl);
    res.replay_observed(&mut cow, b, c, None, cancelled, &mut rec)
        .map_err(|e| e.to_string())?;
    finalize_checkpoint_suffix(input.result, &cow, ctx.backend, ctx.ctrl, src, cancelled)
}

#[allow(clippy::arc_with_non_send_sync)]
fn finalize_checkpoint_suffix(
    mut result: EvalState,
    candidate: &DocumentSnapshot,
    backend: &mut PartKernelEvaluator<'_>,
    ctrl: EvalController<'_>,
    source: &Arc<DocumentSnapshot>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<EvalState, String> {
    result.refresh_sketch_references(candidate, backend);
    result.health = ctrl.finish().map_err(|e| e.to_string())?;
    if cancelled() {
        return Err(format!(
            "part checkpoint replay after {} features: expected a current generation",
            result.health.len()
        ));
    }
    result.source = Some(Arc::clone(source));
    Ok(result)
}
