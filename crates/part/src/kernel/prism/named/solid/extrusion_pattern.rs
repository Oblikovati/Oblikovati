// SPDX-License-Identifier: GPL-2.0-only
use super::{
    pattern_flip_cut::{
        FlippedCutTarget, FlippedOccurrenceApply, PatternPrismSeed, SeedToolRequest, is_flipped_cut,
    },
    *,
};
use crate::kernel::prism::named::blend::{
    BlendCandidate,
    extrusion_boolean::{BooleanFailure, BooleanTool},
};
use crate::{
    feature::{
        extrusion_pattern::{ExtrusionPatternOccurrence, PatternPrismSource},
        move_body::ResolvedBodyMotion,
        sketch_prism::PrismBoolean,
    },
    identity::SemanticReferenceName,
};

struct ExtrusionPatternBatch<'a> {
    feature: FeatureId,
    body_parent: &'a [u8],
    allow_unchanged_cut: bool,
    current: NamedSolid,
    extra_bodies: Vec<NamedSolid>,
    tools: Vec<BooleanTool>,
    operation: PrismBoolean,
}

impl<'a> ExtrusionPatternBatch<'a> {
    fn flipped_target(&self) -> FlippedCutTarget<'_> {
        FlippedCutTarget {
            feature: self.feature,
            body: &self.current,
            body_parent: self.body_parent,
            allow_unchanged_cut: self.allow_unchanged_cut,
        }
    }
}

struct PatternStep<'a> {
    source: &'a PatternPrismSource<'a>,
    seed: &'a PatternPrismSeed,
    occ_idx: usize,
    occ: ExtrusionPatternOccurrence,
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_extrusion_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: &[PatternPrismSource<'_>],
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let mut solids =
            self.evaluate_named_extrusion_pattern_multi(feature, body, sources, occurrences)?;
        Ok(solids.remove(0))
    }

    pub(crate) fn evaluate_extrusion_pattern_multi(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: &[PatternPrismSource<'_>],
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        self.record_evaluation();
        self.evaluate_named_extrusion_pattern_multi(feature, body, sources, occurrences)
    }

    pub(super) fn evaluate_named_extrusion_pattern_multi(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: &[PatternPrismSource<'_>],
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        if occurrences.is_empty() {
            return Ok(vec![body.clone()]);
        }
        let body_parent = self.body_parent_key(body)?;
        let seeds = self.evaluate_extrusion_pattern_seeds(feature, sources)?;
        let mut batch = start_pattern_batch(feature, body, sources, occurrences, &body_parent)?;
        self.run_pattern_occurrences(&mut batch, sources, &seeds, occurrences)?;
        self.finalize_pattern_batch(body, batch)
    }

    fn finalize_pattern_batch(
        &self,
        body: &NamedSolid,
        batch: ExtrusionPatternBatch<'_>,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        if batch.extra_bodies.is_empty() {
            return Ok(vec![self.verify_and_return(body, batch.current)?]);
        }
        let mut out = vec![batch.current];
        out.extend(batch.extra_bodies);
        Ok(out)
    }

    pub(super) fn body_parent_key(
        &self,
        body: &NamedSolid,
    ) -> Result<Vec<u8>, PartFeatureFailure<EvaluationFailure>> {
        body.body_reference_key(self.history, self.document)
            .map(<[u8]>::to_vec)
            .map_err(PartFeatureFailure::BodyReference)
    }

    fn run_pattern_occurrences(
        &self,
        batch: &mut ExtrusionPatternBatch<'_>,
        sources: &[PatternPrismSource<'_>],
        seeds: &[PatternPrismSeed],
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        for (occ_idx, &occ) in occurrences.iter().enumerate() {
            self.apply_occurrence_sources(batch, sources, seeds, occ_idx, occ)?;
        }
        self.flush_extrusion_pattern_batch(batch)
    }

    fn evaluate_extrusion_pattern_seeds(
        &mut self,
        feature: FeatureId,
        sources: &[PatternPrismSource<'_>],
    ) -> Result<Vec<PatternPrismSeed>, PartFeatureFailure<EvaluationFailure>> {
        sources
            .iter()
            .map(|source| self.evaluate_pattern_prism_seed(feature, source))
            .collect()
    }

    fn apply_occurrence_sources(
        &self,
        batch: &mut ExtrusionPatternBatch<'_>,
        sources: &[PatternPrismSource<'_>],
        seeds: &[PatternPrismSeed],
        occ_idx: usize,
        occ: ExtrusionPatternOccurrence,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        for (source, seed) in sources.iter().zip(seeds) {
            let step = PatternStep {
                source,
                seed,
                occ_idx,
                occ,
            };
            self.apply_extrusion_pattern_step(batch, step)?;
        }
        Ok(())
    }

    fn apply_extrusion_pattern_step(
        &self,
        batch: &mut ExtrusionPatternBatch<'_>,
        step: PatternStep<'_>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let marker = occurrence_name(self.document, batch.feature, step.source.source, step.occ)
            .map_err(|cause| pattern_failure(batch.feature, cause))?;
        if is_flipped_cut(step.source) {
            return self.apply_flipped_pattern_step(batch, step, &marker);
        }
        self.switch_batch_operation(batch, step.source.operation)?;
        self.append_pattern_step_tools(batch, step, &marker)
    }

    fn switch_batch_operation(
        &self,
        batch: &mut ExtrusionPatternBatch<'_>,
        operation: PrismBoolean,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if operation == batch.operation {
            return Ok(());
        }
        self.flush_extrusion_pattern_batch(batch)?;
        batch.operation = operation;
        Ok(())
    }

    fn append_pattern_step_tools(
        &self,
        batch: &mut ExtrusionPatternBatch<'_>,
        step: PatternStep<'_>,
        marker: &[u8],
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let req = SeedToolRequest::new(
            batch.feature,
            step.source,
            step.seed,
            &step.occ.motion,
            marker,
            step.occ_idx,
        );
        self.append_transformed_seed_tools(&req, &mut batch.tools)
            .map_err(|cause| cell_failure(batch.feature, step.source.source, step.occ, cause))
    }

    fn apply_flipped_pattern_step(
        &self,
        batch: &mut ExtrusionPatternBatch<'_>,
        step: PatternStep<'_>,
        marker: &[u8],
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        self.flush_extrusion_pattern_batch(batch)?;
        batch.operation = step.source.operation;
        let tag = format!("flip-cut-s{}-o{}", step.source.source.0, step.occ_idx + 1);
        let req = FlippedOccurrenceApply::new(
            batch.flipped_target(),
            step.source,
            step.seed,
            &step.occ.motion,
            marker,
            &tag,
        );
        batch.current = self.apply_flipped_pattern_cut_occurrence(req)?;
        Ok(())
    }

    fn flush_extrusion_pattern_batch(
        &self,
        batch: &mut ExtrusionPatternBatch<'_>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if batch.tools.is_empty() {
            return Ok(());
        }
        let tools = std::mem::take(&mut batch.tools);
        if batch.operation == PrismBoolean::Cut && batch.allow_unchanged_cut {
            let (f, cur, par) = (batch.feature, &batch.current, batch.body_parent);
            batch.current = self.apply_tolerant_cut_tools(f, cur, tools, par)?;
            return Ok(());
        }
        self.flush_split_boolean_batch(batch, tools)
    }

    fn flush_split_boolean_batch(
        &self,
        batch: &mut ExtrusionPatternBatch<'_>,
        tools: Vec<BooleanTool>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let (f, cur, op, par) = (
            batch.feature,
            &batch.current,
            batch.operation,
            batch.body_parent,
        );
        let mut solids = self.apply_batch_boolean_tools_multi(f, cur, tools, op, par)?;
        batch.current = solids.remove(0);
        batch.extra_bodies.extend(solids);
        Ok(())
    }

    pub(super) fn apply_pattern_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: Vec<BooleanTool>,
        operation: PrismBoolean,
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.apply_pattern_tools_with_mode(feature, body, tools, operation, body_parent, false)
    }

    pub(super) fn apply_pattern_tools_with_mode(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: Vec<BooleanTool>,
        operation: PrismBoolean,
        body_parent: &[u8],
        allow_unchanged_cut: bool,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if tools.is_empty() {
            return Ok(body.clone());
        }
        if operation == PrismBoolean::Cut && allow_unchanged_cut {
            return self.apply_tolerant_cut_tools(feature, body, tools, body_parent);
        }
        self.apply_batch_boolean_tools(feature, body, tools, operation, body_parent)
    }

    fn apply_batch_boolean_tools_multi(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: Vec<BooleanTool>,
        operation: PrismBoolean,
        body_parent: &[u8],
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let size = tools.len();
        let fail = |cause| pattern_failure(feature, format!("{size} {operation} tools: {cause}"));
        let named = body
            .pattern_boolean_tools(self.history, self.document, tools, operation)
            .map_err(fail)?
            .with_body_parent(body_parent)
            .name_boolean_topologies(self.history, self.document, feature)
            .map_err(fail)?;
        self.finalize_pattern_topologies(body, named)
    }

    fn finalize_pattern_topologies(
        &self,
        body: &NamedSolid,
        mut named: Vec<BlendNamedTopology>,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        if named.len() == 1 {
            let one = NamedSolid::Derived(Box::new(named.remove(0)));
            return Ok(vec![self.verify_and_return(body, one)?]);
        }
        Ok(named
            .into_iter()
            .map(|n| NamedSolid::Derived(Box::new(n)))
            .collect())
    }

    fn apply_batch_boolean_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: Vec<BooleanTool>,
        operation: PrismBoolean,
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let size = tools.len();
        let fail = |cause| pattern_failure(feature, format!("{size} {operation} tools: {cause}"));
        let result = body
            .extrusion_boolean_tools(self.history, self.document, tools, operation)
            .map_err(fail)?
            .with_body_parent(body_parent)
            .name_topology(self.history, self.document, feature)
            .map_err(fail)?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(result)))
    }

    fn apply_tolerant_cut_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: Vec<BooleanTool>,
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let size = tools.len();
        let mut current = body.clone();
        for tool in tools {
            current = self.apply_one_tolerant_cut(feature, &current, tool, size, body_parent)?;
        }
        Ok(current)
    }

    fn apply_one_tolerant_cut(
        &self,
        feature: FeatureId,
        current: &NamedSolid,
        tool: BooleanTool,
        size: usize,
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let op = PrismBoolean::Cut;
        let label = format!("extrude {op}");
        let res = current.boolean_tools(self.history, self.document, vec![tool], op, &label);
        match res {
            Ok(cand) => self.finalize_tolerant_cut(feature, current, cand, size, body_parent),
            Err(BooleanFailure::UnchangedCut { .. }) => Ok(current.clone()),
            Err(BooleanFailure::Refused(cause)) => Err(pattern_failure(
                feature,
                format!("{size} {op} tools: {cause}"),
            )),
        }
    }

    fn finalize_tolerant_cut(
        &self,
        feature: FeatureId,
        current: &NamedSolid,
        candidate: BlendCandidate,
        size: usize,
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let op = PrismBoolean::Cut;
        let named = candidate
            .with_body_parent(body_parent)
            .name_topology(self.history, self.document, feature)
            .map_err(|cause| pattern_failure(feature, format!("{size} {op} tools: {cause}")))?;
        let next = NamedSolid::Derived(Box::new(named));
        self.verify_result_lineage(current, &next)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(next)
    }
}

fn start_pattern_batch<'a>(
    feature: FeatureId,
    body: &NamedSolid,
    sources: &[PatternPrismSource<'_>],
    occurrences: &[ExtrusionPatternOccurrence],
    body_parent: &'a [u8],
) -> Result<ExtrusionPatternBatch<'a>, PartFeatureFailure<EvaluationFailure>> {
    let first = sources
        .first()
        .ok_or_else(|| pattern_failure(feature, "expected a source extrusion".into()))?;
    Ok(ExtrusionPatternBatch {
        feature,
        body_parent,
        allow_unchanged_cut: all_reflections(occurrences),
        current: body.clone(),
        extra_bodies: Vec::new(),
        tools: Vec::new(),
        operation: first.operation,
    })
}

pub(super) fn all_reflections(occurrences: &[ExtrusionPatternOccurrence]) -> bool {
    occurrences
        .iter()
        .all(|occ| matches!(occ.motion, ResolvedBodyMotion::Reflection { .. }))
}

fn cell_failure(
    feature: FeatureId,
    source: FeatureId,
    occ: ExtrusionPatternOccurrence,
    cause: String,
) -> PartFeatureFailure<EvaluationFailure> {
    pattern_failure(
        feature,
        format!("source {source:?}, cell {:?}: {cause}", occ.offset),
    )
}

pub(super) fn pattern_failure(
    feature: FeatureId,
    cause: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(
                Kind::InvalidResult,
                Entity::Body,
                format!("extrusion pattern: {cause}"),
            )
            .for_feature(feature),
    )
}

pub(super) fn occurrence_name(
    document: DocumentGuid,
    feature: FeatureId,
    source: FeatureId,
    occurrence: ExtrusionPatternOccurrence,
) -> Result<Vec<u8>, String> {
    let [col, row] = occurrence
        .offset
        .map(|o| (o + i64::from(u32::MAX) + 1) as u64);
    let kind = pattern_motion_kind(occurrence.motion);
    let ids = [source.0, col, row];
    SemanticReferenceName::new(document, feature.0, 4, kind, "occurrence", &ids)?.encode()
}

fn pattern_motion_kind(motion: ResolvedBodyMotion) -> &'static str {
    match motion {
        ResolvedBodyMotion::Translation(_) => "rectangular-pattern",
        ResolvedBodyMotion::Rotation { .. } => "circular-pattern",
        ResolvedBodyMotion::Reflection { .. } => "mirror",
    }
}
