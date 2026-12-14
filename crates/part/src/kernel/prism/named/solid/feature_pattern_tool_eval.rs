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
        let operation = source.operation;
        let source_id = source.source;
        let pre_motions = source.pre_motions;
        let seed = self.evaluate_pattern_tool_seed(feature, source_id, source.kind)?;
        let tools = self.build_tool_source_occurrences(
            feature,
            &seed,
            source_id,
            source_idx,
            &pre_motions,
            occurrences,
        )?;
        let allow_unchanged = all_reflections(occurrences);
        self.apply_pattern_tools_with_mode(
            feature,
            body,
            tools,
            operation,
            body_parent,
            allow_unchanged,
        )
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
        feature: FeatureId,
        seed: &NamedSolid,
        source_id: FeatureId,
        source_idx: usize,
        pre_motions: &[crate::feature::move_body::ResolvedBodyMotion],
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<BooleanTool>, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause| pattern_failure(feature, cause);
        let seed_shape = seed
            .native_shape(self.history, self.document)
            .map_err(failure)?;
        let resolution = self.resolution.map(policy_resolution);
        let mut tools = Vec::with_capacity(occurrences.len());
        for &occ in occurrences {
            let marker =
                occurrence_name(self.document, feature, source_id, occ).map_err(failure)?;
            let mut motions = Vec::with_capacity(pre_motions.len() + 1);
            motions.extend_from_slice(pre_motions);
            motions.push(occ.motion);
            let tool = transform_shape_with_motions_to_tool(
                self.document,
                feature,
                seed_shape,
                &motions,
                &marker,
                source_idx,
                resolution,
            )
            .map_err(failure)?;
            tools.push(tool);
        }
        Ok(tools)
    }
}
