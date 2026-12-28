// SPDX-License-Identifier: GPL-2.0-only
//! Unified recursive tool-source resolution for feature patterns and mirrors (#4367).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure,
    body_lineage::BodySlot,
    extrusion_pattern::{evaluate_pattern_backend, evaluate_pattern_backend_multi},
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::{
            ExtrusionPatternOccurrence, PatternFeatureSource, PatternToolKind, PatternToolSource,
            ResolvedPatternBoundary,
        },
        mirror::{MirrorDefinition, MirrorMode},
        sketch_prism::{PrismBoolean, SketchPrismDefinition},
        sketch_revolve::SketchRevolveDefinition,
        sketch_sweep::SketchSweepDefinition,
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::collections::BTreeSet;

type EvalFail = PartFeatureFailure<EvaluationFailure>;

/// True when a feature definition can be resolved as a boolean tool source (#4367).
pub(super) fn is_tool_pattern_source(definition: &PartFeatureDefinition) -> bool {
    matches!(
        definition,
        PartFeatureDefinition::SketchPrism(_)
            | PartFeatureDefinition::SketchRevolve(_)
            | PartFeatureDefinition::SketchSweep(_)
    ) || matches!(
        definition,
        PartFeatureDefinition::Mirror(mirror) if mirror.mode() == MirrorMode::Features
    )
}

pub(super) struct ToolSlotAccumulator<'a, 'b> {
    pub snapshot: &'a DocumentSnapshot,
    pub backend: &'b PartKernelEvaluator<'b>,
    pub slot: &'b mut Option<BodySlot>,
    pub target_keys: &'b mut Vec<&'a [u8]>,
    pub solid_mode: bool,
}

#[derive(Clone, Copy)]
pub(super) struct ToolPatternEvalRequest<'a> {
    pub feature: FeatureId,
    pub source_ids: &'a [FeatureId],
    pub occurrences: &'a [ExtrusionPatternOccurrence],
    pub boundary: Option<&'a ResolvedPatternBoundary>,
    pub solid_mode: bool,
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn tool_slot_acc<'a, 'b>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &'b PartKernelEvaluator<'b>,
        slot: &'b mut Option<BodySlot>,
        target_keys: &'b mut Vec<&'a [u8]>,
        solid_mode: bool,
    ) -> ToolSlotAccumulator<'a, 'b> {
        ToolSlotAccumulator {
            snapshot,
            backend,
            slot,
            target_keys,
            solid_mode,
        }
    }

    pub(super) fn resolve_non_prism_tool_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        definition: &'a PartFeatureDefinition,
        out: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        use PartFeatureDefinition as D;
        match definition {
            D::SketchRevolve(r) => self.resolve_revolve_pattern_source(acc, source, r, out),
            D::SketchSweep(s) => self.resolve_sweep_pattern_source(acc, source, s, out),
            D::Mirror(m) => self.resolve_mirror_pattern_source(acc, source, m, out),
            other => Err(PartFeatureFailure::Unsupported(format!(
                "pattern source {source:?} ({}): expected a revolve, sweep, or feature mirror",
                other.kind()
            ))),
        }
    }

    pub(super) fn evaluate_mixed_mirror_tool(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        (source_id, definition): (FeatureId, &PartFeatureDefinition),
        active_body: &NamedSolid,
        occurrence: ExtrusionPatternOccurrence,
    ) -> Result<NamedSolid, EvalFail> {
        let (mut slot, mut keys, mut sources) = (None, Vec::new(), Vec::new());
        let mut acc = self.tool_slot_acc(snapshot, backend, &mut slot, &mut keys, false);
        self.resolve_non_prism_tool_source(&mut acc, source_id, definition, &mut sources)?;
        evaluate_pattern_backend(backend, feature, active_body, sources, &[occurrence], None)
    }

    pub(super) fn evaluate_tool_pattern_sources(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        req: ToolPatternEvalRequest<'_>,
    ) -> Result<(), EvalFail> {
        let (slot, sources, keys) =
            self.resolve_pattern_sources(snapshot, backend, req.source_ids, req.solid_mode)?;
        let body = &self.bodies[&slot];
        let res = evaluate_pattern_backend_multi(
            backend,
            req.feature,
            body,
            sources,
            req.occurrences,
            req.boundary,
        )?;
        self.verify_and_commit_many(backend, slot, req.feature, &keys, res)
    }

    fn verify_and_commit_many(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        slot: BodySlot,
        feature: FeatureId,
        keys: &[&[u8]],
        mut res: Vec<NamedSolid>,
    ) -> Result<(), EvalFail> {
        if res.len() > 1 {
            return self.commit_split_replaced_body(slot, feature, res);
        }
        let one = res.remove(0);
        for key in keys {
            backend
                .verify_body_reference(&one, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.commit_replaced_body(slot, feature, one)
    }

    pub(super) fn resolve_revolve_pattern_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        revolve: &'a SketchRevolveDefinition,
        out: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        if revolve.boolean_target().is_none() {
            return self.fallback_solid_or_refuse(acc, source, "revolve", out);
        }
        let tool = self.resolve_revolve_as_tool(acc, source, revolve)?;
        out.push(PatternFeatureSource::Tool(Box::new(tool)));
        Ok(())
    }

    pub(super) fn resolve_sweep_pattern_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        sweep: &'a SketchSweepDefinition,
        out: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        if sweep.boolean_target().is_none() {
            return self.fallback_solid_or_refuse(acc, source, "sweep", out);
        }
        let tool = self.resolve_sweep_as_tool(acc, source, sweep)?;
        out.push(PatternFeatureSource::Tool(Box::new(tool)));
        Ok(())
    }

    pub(super) fn resolve_mirror_pattern_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        mirror: &'a MirrorDefinition,
        out: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        if mirror.mode() != MirrorMode::Features {
            return self.fallback_solid_or_refuse(acc, source, "Features-mode mirror", out);
        }
        let mut visited = BTreeSet::new();
        for tool in self.collect_mirror_tools(acc, source, mirror, 0, &mut visited)? {
            out.push(PatternFeatureSource::Tool(Box::new(tool)));
        }
        Ok(())
    }

    pub(super) fn resolve_prism_as_tool<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        prism: &'a SketchPrismDefinition,
    ) -> Result<PatternToolSource<'a>, EvalFail> {
        let target = prism
            .boolean_target()
            .ok_or_else(|| missing_boolean_child(source, "extrusion"))?;
        let current =
            self.require_common_slot(acc.backend, acc.slot, source, target.source(), target.key())?;
        let body = &self.bodies[&current];
        let input = self.resolve_prism_for_pattern_body(acc.snapshot, acc.backend, prism, body)?;
        acc.target_keys.push(target.key());
        Ok(tool_source(
            source,
            PatternToolKind::Prism(Box::new(input)),
            target.operation(),
        ))
    }

    pub(super) fn resolve_revolve_as_tool<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        revolve: &'a SketchRevolveDefinition,
    ) -> Result<PatternToolSource<'a>, EvalFail> {
        let Some((op, key, target_source)) = revolve.boolean_target() else {
            return Err(missing_boolean_child(source, "revolve"));
        };
        self.require_common_slot(acc.backend, acc.slot, source, target_source, key)?;
        let resolved = revolve
            .resolve_for_replay(acc.snapshot, &self.datums)
            .map_err(|c| PartFeatureFailure::RevolveInput(Box::new(c)))?;
        acc.target_keys.push(key);
        Ok(tool_source(
            source,
            PatternToolKind::Revolve(Box::new(resolved)),
            op,
        ))
    }

    pub(super) fn resolve_sweep_as_tool<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        sweep: &'a SketchSweepDefinition,
    ) -> Result<PatternToolSource<'a>, EvalFail> {
        let Some((op, key, target_source)) = sweep.boolean_target() else {
            return Err(missing_boolean_child(source, "sweep"));
        };
        self.require_common_slot(acc.backend, acc.slot, source, target_source, key)?;
        let resolved = sweep
            .resolve_for_replay(acc.snapshot, &self.datums)
            .map_err(|c| PartFeatureFailure::SweepInput(Box::new(c)))?;
        acc.target_keys.push(key);
        Ok(tool_source(
            source,
            PatternToolKind::Sweep(Box::new(resolved)),
            op,
        ))
    }

    fn fallback_solid_or_refuse<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        label: &str,
        out: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), EvalFail> {
        if acc.solid_mode {
            self.require_source_owner(acc.slot, source)?;
            out.push(PatternFeatureSource::SolidBody { source });
            return Ok(());
        }
        Err(PartFeatureFailure::Unsupported(format!(
            "pattern source {source:?}: expected a Join, Cut, or Intersect {label}"
        )))
    }
}

fn tool_source<'a>(
    source: FeatureId,
    kind: PatternToolKind<'a>,
    operation: PrismBoolean,
) -> PatternToolSource<'a> {
    PatternToolSource {
        source,
        kind,
        operation,
        pre_motions: Vec::new(),
    }
}

fn missing_boolean_child(source: FeatureId, label: &str) -> EvalFail {
    PartFeatureFailure::Unsupported(format!(
        "mirror child source {source:?}: expected a Join, Cut, or Intersect {label}"
    ))
}
