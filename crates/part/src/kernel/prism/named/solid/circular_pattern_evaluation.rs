// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Circular Pattern features (#3918).
use super::dressup_pattern::BlendSource;
use super::eval_helpers::prism_refusal;
use super::*;
use crate::{
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternOrientation, ResolvedCircularPatternFeature,
            ResolvedCircularPatternFeatureKind,
        },
        extrusion_pattern::ExtrusionPatternOccurrence,
        sketch_emboss::ResolvedSketchEmboss,
    },
    identity::SemanticReferenceName,
};

const OCCURRENCE_FAILURE: &str =
    "Edit circular pattern failed: one or more feature occurrences failed to execute.";

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_circular_pattern_feature(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedCircularPatternFeature<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if input.occurrences.is_empty() {
            return self.preserve_body_identity(feature, body);
        }
        match input.target {
            ResolvedCircularPatternFeatureKind::Emboss { source, emboss } => self
                .evaluate_circular_emboss(
                    feature,
                    body,
                    source,
                    emboss,
                    input.orientation,
                    input.base_point,
                    &input.occurrences,
                ),
            ResolvedCircularPatternFeatureKind::Fillet {
                source,
                fillet,
                edges,
            } => {
                let size = fillet.radius;
                let source = BlendSource {
                    feature: source,
                    size,
                    edges,
                };
                self.evaluate_fillet_pattern(feature, body, source, fillet, &input.occurrences)
            }
            ResolvedCircularPatternFeatureKind::Chamfer {
                source,
                chamfer,
                edges,
            } => {
                let size = chamfer.distance;
                let source = BlendSource {
                    feature: source,
                    size,
                    edges,
                };
                self.evaluate_chamfer_pattern(feature, body, source, chamfer, &input.occurrences)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_circular_emboss(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        emboss: ResolvedSketchEmboss<'_>,
        orientation: CircularPatternOrientation,
        base_point: Option<[f64; 3]>,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| prism_refusal(feature, cause);
        let seed_anchor = base_point.unwrap_or(emboss.sketch.plane.recipe().origin);
        let (body_parent, seed, operation) =
            self.evaluate_emboss_seed(feature, body, source, emboss, OCCURRENCE_FAILURE)?;
        let mut tools = Vec::with_capacity(occurrences.len());
        for (idx, occurrence) in occurrences.iter().enumerate() {
            let marker = SemanticReferenceName::new(
                self.document,
                feature.0,
                4,
                "circular-pattern",
                "occurrence",
                &[source.0, (idx + 1) as u64],
            )
            .and_then(|name| name.encode())
            .map_err(failure)?;
            let motion = match orientation {
                CircularPatternOrientation::Fixed => occurrence.motion.without_turn(seed_anchor),
                CircularPatternOrientation::Rotational => occurrence.motion,
            };
            let motion = super::move_body_evaluation::to_rigid_motion(&motion);
            let tool = seed
                .transformed_boolean_tool(self.history, self.document, motion, &marker)
                .map_err(|cause| failure(format!("occurrence {}: {cause}", idx + 1)))?;
            tools.push(tool);
        }
        self.apply_boolean_pattern_tools(
            feature,
            body,
            &body_parent,
            tools,
            operation,
            "circular pattern emboss",
        )
    }
}
