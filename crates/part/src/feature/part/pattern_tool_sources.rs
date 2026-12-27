// SPDX-License-Identifier: GPL-2.0-only
//! Unified recursive tool-source resolution for feature patterns and mirrors (#4367).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    body_resolution::resolve_body_face, extrusion_pattern::evaluate_pattern_backend,
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::{
            ExtrusionPatternOccurrence, PatternFeatureSource, PatternToolKind, PatternToolSource,
            ResolvedPatternBoundary,
        },
        mirror::{MirrorDefinition, MirrorMode},
        move_body::ResolvedBodyMotion,
        sketch_prism::SketchPrismDefinition,
        sketch_revolve::SketchRevolveDefinition,
        sketch_sweep::SketchSweepDefinition,
        work_geometry::DatumFaceResolver,
        work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
};
use std::collections::BTreeSet;

const MAX_MIRROR_RECURSION_DEPTH: usize = 16;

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
    pub backend: &'b crate::kernel::PartKernelEvaluator<'b>,
    pub slot: &'b mut Option<BodySlot>,
    pub target_keys: &'b mut Vec<&'a [u8]>,
    pub solid_mode: bool,
}

pub(super) struct ToolPatternEvalRequest<'a> {
    pub feature: FeatureId,
    pub source_ids: &'a [FeatureId],
    pub occurrences: &'a [ExtrusionPatternOccurrence],
    pub boundary: Option<&'a ResolvedPatternBoundary>,
    pub solid_mode: bool,
}

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn tool_slot_acc<'a, 'b>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &'b crate::kernel::PartKernelEvaluator<'b>,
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
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        match definition {
            PartFeatureDefinition::SketchRevolve(r) => {
                self.resolve_revolve_pattern_source(acc, source, r, out)
            }
            PartFeatureDefinition::SketchSweep(s) => {
                self.resolve_sweep_pattern_source(acc, source, s, out)
            }
            PartFeatureDefinition::Mirror(m) => {
                self.resolve_mirror_pattern_source(acc, source, m, out)
            }
            other => Err(PartFeatureFailure::Unsupported(format!(
                "pattern source {source:?} ({}): expected a revolve, sweep, or feature mirror",
                other.kind()
            ))),
        }
    }

    pub(super) fn evaluate_mixed_mirror_tool(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        (source_id, definition): (FeatureId, &PartFeatureDefinition),
        active_body: &crate::kernel::NamedSolid,
        occurrence: ExtrusionPatternOccurrence,
    ) -> Result<crate::kernel::NamedSolid, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let mut slot = None;
        let mut keys = Vec::new();
        let mut sources = Vec::new();
        let mut acc = self.tool_slot_acc(snapshot, backend, &mut slot, &mut keys, false);
        self.resolve_non_prism_tool_source(&mut acc, source_id, definition, &mut sources)?;
        evaluate_pattern_backend(backend, feature, active_body, sources, &[occurrence], None)
    }

    pub(super) fn evaluate_tool_pattern_sources(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        req: ToolPatternEvalRequest<'_>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let (slot, sources, target_keys) =
            self.resolve_pattern_sources(snapshot, backend, req.source_ids, req.solid_mode)?;
        let body = &self.bodies[&slot];
        let result = evaluate_pattern_backend(
            backend,
            req.feature,
            body,
            sources,
            req.occurrences,
            req.boundary,
        )?;
        for key in target_keys {
            backend
                .verify_body_reference(&result, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.commit_replaced_body(slot, req.feature, result)
    }

    pub(super) fn resolve_revolve_pattern_source<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        revolve: &'a SketchRevolveDefinition,
        out: &mut Vec<PatternFeatureSource<'a>>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        if mirror.mode() != MirrorMode::Features {
            return self.fallback_solid_or_refuse(acc, source, "Features-mode mirror", out);
        }
        let mut visited = BTreeSet::new();
        let tools = self.collect_mirror_tools(acc, source, mirror, 0, &mut visited)?;
        for tool in tools {
            out.push(PatternFeatureSource::Tool(Box::new(tool)));
        }
        Ok(())
    }

    fn collect_mirror_tools<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        mirror_id: FeatureId,
        mirror: &'a MirrorDefinition,
        depth: usize,
        visited: &mut BTreeSet<FeatureId>,
    ) -> Result<Vec<PatternToolSource<'a>>, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        check_mirror_recursion(mirror_id, depth, visited)?;
        let plane = self.resolve_mirror_plane(mirror)?;
        let refl = ResolvedBodyMotion::Reflection {
            origin: plane.origin,
            normal: plane.normal,
        };
        let mut collected = Vec::new();
        for &child in &mirror.recipe().sources {
            for mut tool in self.resolve_mirror_child_tools(acc, child, depth + 1, visited)? {
                tool.pre_motions.push(refl);
                collected.push(tool);
            }
        }
        visited.remove(&mirror_id);
        self.verify_mirror_lineage(acc.slot, mirror_id)?;
        Ok(collected)
    }

    fn resolve_mirror_child_tools<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        child: FeatureId,
        depth: usize,
        visited: &mut BTreeSet<FeatureId>,
    ) -> Result<Vec<PatternToolSource<'a>>, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let authored = acc
            .snapshot
            .work_geometry
            .get(child)
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
        match authored.definition() {
            PartFeatureDefinition::SketchPrism(p) => {
                self.resolve_prism_as_tool(acc, child, p).map(|t| vec![t])
            }
            PartFeatureDefinition::SketchRevolve(r) => {
                self.resolve_revolve_as_tool(acc, child, r).map(|t| vec![t])
            }
            PartFeatureDefinition::SketchSweep(s) => {
                self.resolve_sweep_as_tool(acc, child, s).map(|t| vec![t])
            }
            PartFeatureDefinition::Mirror(n) if n.mode() == MirrorMode::Features => {
                self.collect_mirror_tools(acc, child, n, depth, visited)
            }
            other => Err(PartFeatureFailure::Unsupported(format!(
                "mirror child source {child:?} ({}): expected an extrusion, revolve, sweep, or feature mirror",
                other.kind()
            ))),
        }
    }

    fn resolve_prism_as_tool<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        prism: &'a SketchPrismDefinition,
    ) -> Result<PatternToolSource<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let target = prism.boolean_target().ok_or_else(|| {
            PartFeatureFailure::Unsupported(format!(
                "mirror child source {source:?}: expected a Join, Cut, or Intersect extrusion"
            ))
        })?;
        let current =
            self.require_common_slot(acc.backend, acc.slot, source, target.source(), target.key())?;
        let input = self.resolve_prism_tool_input(acc, &self.bodies[&current], prism)?;
        acc.target_keys.push(target.key());
        Ok(tool_source(
            source,
            PatternToolKind::Prism(Box::new(input)),
            target.operation(),
        ))
    }

    fn resolve_prism_tool_input<'a>(
        &self,
        acc: &ToolSlotAccumulator<'a, '_>,
        body: &crate::kernel::NamedSolid,
        prism: &'a SketchPrismDefinition,
    ) -> Result<
        crate::feature::sketch_prism::ResolvedSketchPrism<'a>,
        PartFeatureFailure<crate::kernel::EvaluationFailure>,
    > {
        let resolve_face = |r: &WorkPlaneFaceReference| {
            resolve_body_face(&self.bodies, &self.body_lineage, acc.backend, r)
        };
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &resolve_face,
        };
        prism
            .resolve_with_datums(acc.snapshot, &self.datums, &resolver, |plane, dir| {
                acc.backend.prism_through_all_span(body, plane, dir)
            })
            .map_err(PartFeatureFailure::Inputs)
    }

    fn resolve_revolve_as_tool<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        revolve: &'a SketchRevolveDefinition,
    ) -> Result<PatternToolSource<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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

    fn resolve_sweep_as_tool<'a>(
        &self,
        acc: &mut ToolSlotAccumulator<'a, '_>,
        source: FeatureId,
        sweep: &'a SketchSweepDefinition,
    ) -> Result<PatternToolSource<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        if acc.solid_mode {
            self.require_source_owner(acc.slot, source)?;
            out.push(PatternFeatureSource::SolidBody { source });
            return Ok(());
        }
        Err(PartFeatureFailure::Unsupported(format!(
            "pattern source {source:?}: expected a Join, Cut, or Intersect {label}"
        )))
    }

    fn verify_mirror_lineage(
        &self,
        slot: &Option<BodySlot>,
        mirror_id: FeatureId,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let Some(current) = *slot else {
            return Err(PartFeatureFailure::BodyReference(format!(
                "mirror source {mirror_id:?}: expected at least one source body"
            )));
        };
        if !self
            .body_lineage
            .candidates(mirror_id)
            .any(|id| id == current)
        {
            return Err(PartFeatureFailure::BodyReference(format!(
                "mirror source {mirror_id:?}: expected a healthy mirror on the common current body"
            )));
        }
        Ok(())
    }
}

fn tool_source<'a>(
    source: FeatureId,
    kind: PatternToolKind<'a>,
    operation: crate::feature::sketch_prism::PrismBoolean,
) -> PatternToolSource<'a> {
    PatternToolSource {
        source,
        kind,
        operation,
        pre_motions: Vec::new(),
    }
}

fn missing_boolean_child(
    source: FeatureId,
    label: &str,
) -> PartFeatureFailure<crate::kernel::EvaluationFailure> {
    PartFeatureFailure::Unsupported(format!(
        "mirror child source {source:?}: expected a Join, Cut, or Intersect {label}"
    ))
}

fn check_mirror_recursion(
    mirror_id: FeatureId,
    depth: usize,
    visited: &mut BTreeSet<FeatureId>,
) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
    if depth >= MAX_MIRROR_RECURSION_DEPTH {
        return Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {mirror_id:?}: recursion depth {depth} exceeds limit {MAX_MIRROR_RECURSION_DEPTH}"
        )));
    }
    if !visited.insert(mirror_id) {
        return Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {mirror_id:?}: cyclic mirror feature reference"
        )));
    }
    Ok(())
}

/// Find the target body `(source_feature, key)` for a Features-mode mirror recursively (#4367).
pub(super) fn mirror_target_body_ref(
    snapshot: &DocumentSnapshot,
    mirror_id: FeatureId,
    mirror: &MirrorDefinition,
    depth: usize,
) -> Result<(FeatureId, Vec<u8>), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
    if depth >= MAX_MIRROR_RECURSION_DEPTH {
        return Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {mirror_id:?}: recursion depth {depth} exceeds limit {MAX_MIRROR_RECURSION_DEPTH}"
        )));
    }
    let first = *mirror.recipe().sources.first().ok_or_else(|| {
        PartFeatureFailure::Unsupported(format!("mirror source {mirror_id:?}: expected sources"))
    })?;
    let authored = snapshot
        .work_geometry
        .get(first)
        .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
    target_body_ref_for_def(snapshot, first, authored.definition(), depth + 1)
}

fn target_body_ref_for_def(
    snapshot: &DocumentSnapshot,
    source_id: FeatureId,
    definition: &PartFeatureDefinition,
    depth: usize,
) -> Result<(FeatureId, Vec<u8>), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
    let err = |label| {
        PartFeatureFailure::Unsupported(format!(
            "mirror source {source_id:?}: expected a boolean {label}"
        ))
    };
    match definition {
        PartFeatureDefinition::SketchPrism(p) => p
            .boolean_target()
            .map(|t| (t.source(), t.key().to_vec()))
            .ok_or_else(|| err("extrusion")),
        PartFeatureDefinition::SketchRevolve(r) => r
            .boolean_target()
            .map(|(_, k, s)| (s, k.to_vec()))
            .ok_or_else(|| err("revolve")),
        PartFeatureDefinition::SketchSweep(s) => s
            .boolean_target()
            .map(|(_, k, src)| (src, k.to_vec()))
            .ok_or_else(|| err("sweep")),
        PartFeatureDefinition::Mirror(m) if m.mode() == MirrorMode::Features => {
            mirror_target_body_ref(snapshot, source_id, m, depth)
        }
        other => Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {source_id:?} ({}): expected a boolean extrusion, revolve, sweep, or mirror",
            other.kind()
        ))),
    }
}
