// SPDX-License-Identifier: GPL-2.0-only
use super::{blend::extrusion_boolean::BooleanTool, extrude_trim_helpers::*, *};
use crate::feature::sketch_prism::PrismBoolean;

type FlipCutCtx = (
    crate::sketch::SketchPlane,
    f64,
    crate::document_sketch::DocumentSketchId,
);

impl CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_named_prism_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        if input.neutral.is_some() {
            return self.evaluate_two_sided_tapered_boolean(feature, body, input, kind);
        }
        let (multi, flip) = (!input.additional_outputs.is_empty(), input.flip_side_to_cut);
        if !multi && !flip {
            return self.evaluate_single_prism_boolean(feature, body, input, kind);
        }
        self.evaluate_multi_or_flip_prism_boolean(feature, body, input, kind)
    }

    fn evaluate_single_prism_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let fail = |msg| boolean_failure(feature, msg);
        let policy = self.require_prism_policy(kind)?;
        let tool = self
            .evaluate_certified_prism(feature, policy, input)
            .map_err(PartFeatureFailure::Kernel)?;
        let (candidate, props) = body
            .extrusion_boolean_candidate_with_properties(self.history, self.document, &tool, kind)
            .map_err(fail)?;
        self.finalize_boolean_candidate(feature, body, candidate, Some(props), fail)
    }

    fn evaluate_multi_or_flip_prism_boolean(
        &mut self,
        f: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let (multi, flip) = (!input.additional_outputs.is_empty(), input.flip_side_to_cut);
        let ctx = (
            input.sweep_start,
            input.displacement[2],
            input.sketch.sketch.id(),
        );
        let snaps = self.evaluate_boolean_snapshots(f, input, kind, multi)?;
        self.apply_multi_or_flip_tools(f, body, &snaps, (ctx, flip, kind))
    }

    fn apply_multi_or_flip_tools(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        snaps: &[NamedPrismSnapshot],
        (ctx, flip, kind): (FlipCutCtx, bool, PrismBoolean),
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let fail = |msg| boolean_failure(f, msg);
        let tools = self
            .collect_boolean_tools(f, body, snaps, ctx, flip)
            .map_err(fail)?;
        let cand = body
            .extrusion_boolean_tools(self.history, self.document, tools, kind)
            .map_err(fail)?;
        self.finalize_boolean_candidate(f, body, cand, None, fail)
    }

    fn collect_boolean_tools(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        snaps: &[NamedPrismSnapshot],
        ctx: FlipCutCtx,
        flip: bool,
    ) -> Result<Vec<BooleanTool>, String> {
        if flip {
            return Ok(vec![self.build_flip_cut_tool(f, body, snaps, ctx)?]);
        }
        snaps
            .iter()
            .map(|s| s.boolean_tool(self.history, self.document))
            .collect()
    }

    fn evaluate_boolean_snapshots(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
        multi: bool,
    ) -> Result<Vec<NamedPrismSnapshot>, PartFeatureFailure<EvaluationFailure>> {
        let policy = self.require_prism_policy(kind)?;
        if multi {
            self.evaluate_certified_prism_outputs(feature, policy, input)
                .map_err(PartFeatureFailure::Kernel)
        } else {
            Ok(vec![
                self.evaluate_certified_prism(feature, policy, input)
                    .map_err(PartFeatureFailure::Kernel)?,
            ])
        }
    }

    fn build_flip_cut_tool(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        snaps: &[NamedPrismSnapshot],
        (start, dz, sk): FlipCutCtx,
    ) -> Result<BooleanTool, String> {
        let s = body.native_shape(self.history, self.document)?;
        let profs: Vec<_> = snaps.iter().map(|p| p.snapshot.shape.clone()).collect();
        let shape = build_flip_side_cut_shape(s, start, dz.min(0.0), dz.max(0.0), &profs)?;
        let (_, sources) = name_solid_faces(self.document, f, sk, "flip-cut-face", &shape)?;
        let resolution = snaps
            .first()
            .and_then(|p| p.certification.as_ref().map(|e| e.resolution));
        Ok(BooleanTool {
            shape,
            sources,
            resolution,
        })
    }

    fn require_prism_policy(
        &self,
        kind: PrismBoolean,
    ) -> Result<crate::kernel::PrismResolutionPolicy, PartFeatureFailure<EvaluationFailure>> {
        self.resolution.ok_or_else(|| {
            PartFeatureFailure::Unsupported(format!(
                "extrude {kind}: expected certified prism replay"
            ))
        })
    }
}

fn boolean_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
