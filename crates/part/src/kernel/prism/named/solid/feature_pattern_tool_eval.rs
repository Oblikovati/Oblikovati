// SPDX-License-Identifier: GPL-2.0-only
//! Generalized B-rep tool-source evaluation for revolve, sweep, and recursive mirror patterns (#4367).
use super::{
    extrusion_pattern::{all_reflections, occurrence_name, pattern_failure},
    feature_pattern::tools::{policy_resolution, transform_shape_with_motions_to_tool},
    *,
};
use crate::{
    feature::extrusion_pattern::{ExtrusionPatternOccurrence, PatternToolKind, PatternToolSource},
    kernel::prism::named::blend::extrusion_boolean::BooleanTool,
};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn apply_tool_source_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: PatternToolSource<'_>,
        source_idx: usize,
        occurrences: &[ExtrusionPatternOccurrence],
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let (op, src_id, pre) = (source.operation, source.source, source.pre_motions);
        let seed = self.evaluate_pattern_tool_seed(feature, src_id, source.kind)?;
        let tools = self.build_tool_source_occurrences(
            (feature, src_id, source_idx),
            &seed,
            &pre,
            occurrences,
        )?;
        let allow_unchanged = all_reflections(occurrences);
        self.apply_pattern_tools_with_mode(feature, body, tools, op, body_parent, allow_unchanged)
    }

    fn evaluate_pattern_tool_seed(
        &mut self,
        feature: FeatureId,
        source_id: FeatureId,
        kind: PatternToolKind<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        match kind {
            PatternToolKind::Prism(prism) => self
                .evaluate_prism(source_id, *prism)
                .map_err(|cause| PartFeatureFailure::Kernel(cause.for_feature(feature))),
            PatternToolKind::Revolve(revolve) => self.evaluate_named_revolve(source_id, *revolve),
            PatternToolKind::Sweep(sweep) => self.evaluate_named_sweep(source_id, *sweep),
        }
    }

    fn build_tool_source_occurrences(
        &self,
        ctx: (FeatureId, FeatureId, usize),
        seed: &NamedSolid,
        pre_motions: &[crate::feature::move_body::ResolvedBodyMotion],
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<BooleanTool>, PartFeatureFailure<EvaluationFailure>> {
        let seed_shape = seed
            .native_shape(self.history, self.document)
            .map_err(|c| pattern_failure(ctx.0, c))?;
        let res = self.resolution.map(policy_resolution);
        occurrences
            .iter()
            .map(|&occ| self.build_one_tool_occurrence(ctx, seed_shape, pre_motions, occ, res))
            .collect()
    }

    fn build_one_tool_occurrence(
        &self,
        (feature, source_id, source_idx): (FeatureId, FeatureId, usize),
        seed_shape: &Shape,
        pre_motions: &[crate::feature::move_body::ResolvedBodyMotion],
        occ: ExtrusionPatternOccurrence,
        resolution: Option<PrismResolution>,
    ) -> Result<BooleanTool, PartFeatureFailure<EvaluationFailure>> {
        let fail = |c| pattern_failure(feature, c);
        let marker = occurrence_name(self.document, feature, source_id, occ).map_err(fail)?;
        let mut motions = pre_motions.to_vec();
        motions.push(occ.motion);
        let ctx = (self.document, feature, source_idx, resolution);
        transform_motions_tool(ctx, seed_shape, &motions, &marker).map_err(fail)
    }
}

fn transform_motions_tool(
    (doc, feature, idx, res): (DocumentGuid, FeatureId, usize, Option<PrismResolution>),
    seed: &Shape,
    motions: &[crate::feature::move_body::ResolvedBodyMotion],
    marker: &[u8],
) -> Result<BooleanTool, String> {
    transform_shape_with_motions_to_tool(doc, feature, seed, motions, marker, idx, res)
}
