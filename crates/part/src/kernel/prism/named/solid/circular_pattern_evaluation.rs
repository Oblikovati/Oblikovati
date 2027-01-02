// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Circular Pattern features (#3918).
use super::dressup_pattern::BlendSource;
use super::eval_helpers::prism_refusal;
use super::*;
use crate::{
    feature::{
        FeatureId,
        chamfer_options::ResolvedChamfer,
        circular_pattern::{
            CircularPatternOrientation, ResolvedCircularPatternFeature,
            ResolvedCircularPatternFeatureKind as K,
        },
        extrusion_pattern::ExtrusionPatternOccurrence,
        fillet_options::ResolvedFillet,
        sketch_emboss::ResolvedSketchEmboss,
    },
    identity::SemanticReferenceName,
};

const OCCURRENCE_FAILURE: &str =
    "Edit circular pattern failed: one or more feature occurrences failed to execute.";

type CircTarget<'a> = (FeatureId, &'a NamedSolid, &'a [ExtrusionPatternOccurrence]);
type CircCtx = (CircularPatternOrientation, Option<[f64; 3]>);
type CircResult = Result<NamedSolid, PartFeatureFailure<EvaluationFailure>>;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_circular_pattern_feature(
        &mut self,
        f: FeatureId,
        body: &NamedSolid,
        input: ResolvedCircularPatternFeature<'_>,
    ) -> CircResult {
        if input.occurrences.is_empty() {
            return self.preserve_body_identity(f, body);
        }
        let occ = &input.occurrences;
        let ctx = (input.orientation, input.base_point);
        self.dispatch_circular_target((f, body, occ), input.target, ctx)
    }

    fn dispatch_circular_target(
        &mut self,
        (f, b, occ): CircTarget<'_>,
        target: K<'_>,
        ctx: CircCtx,
    ) -> CircResult {
        match target {
            K::Emboss { source, emboss } => self.circ_emboss(f, b, emboss, (source, ctx), occ),
            K::Fillet {
                source,
                fillet,
                edges,
            } => self.circ_fillet(f, b, (source, fillet, edges), occ),
            K::Chamfer {
                source,
                chamfer,
                edges,
            } => self.circ_chamfer(f, b, (source, chamfer, edges), occ),
        }
    }

    fn circ_fillet(
        &mut self,
        f: FeatureId,
        body: &NamedSolid,
        (source, fillet, edges): (FeatureId, ResolvedFillet, usize),
        occ: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let src = blend_src(source, fillet.radius, edges);
        self.evaluate_fillet_pattern(f, body, src, fillet, occ)
    }

    fn circ_chamfer(
        &mut self,
        f: FeatureId,
        body: &NamedSolid,
        (source, chamfer, edges): (FeatureId, ResolvedChamfer, usize),
        occ: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let src = blend_src(source, chamfer.distance, edges);
        self.evaluate_chamfer_pattern(f, body, src, chamfer, occ)
    }

    fn circ_emboss(
        &mut self,
        f: FeatureId,
        body: &NamedSolid,
        emboss: ResolvedSketchEmboss<'_>,
        (src, (orient, base)): (FeatureId, CircCtx),
        occ: &[ExtrusionPatternOccurrence],
    ) -> CircResult {
        let anchor = base.unwrap_or(emboss.sketch.plane.recipe().origin);
        let (par, seed, op) =
            self.evaluate_emboss_seed(f, body, src, emboss, OCCURRENCE_FAILURE)?;
        let tools = self.build_circular_emboss_tools((f, src), &seed, (orient, anchor), occ)?;
        self.apply_boolean_pattern_tools(f, body, &par, tools, op, "circular pattern emboss")
    }

    fn build_circular_emboss_tools(
        &self,
        ids: (FeatureId, FeatureId),
        seed: &NamedPrismSnapshot,
        orient: (CircularPatternOrientation, [f64; 3]),
        occ: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<blend::extrusion_boolean::BooleanTool>, PartFeatureFailure<EvaluationFailure>>
    {
        occ.iter()
            .enumerate()
            .map(|(i, o)| self.circular_emboss_tool(ids, seed, orient, (i, o)))
            .collect()
    }

    fn circular_emboss_tool(
        &self,
        (f, src): (FeatureId, FeatureId),
        seed: &NamedPrismSnapshot,
        (orient, anchor): (CircularPatternOrientation, [f64; 3]),
        (idx, occ): (usize, &ExtrusionPatternOccurrence),
    ) -> Result<blend::extrusion_boolean::BooleanTool, PartFeatureFailure<EvaluationFailure>> {
        let fail = |c: String| prism_refusal(f, c);
        let marker = circular_marker(self.document, f, src, idx).map_err(fail)?;
        let raw = match orient {
            CircularPatternOrientation::Fixed => occ.motion.without_turn(anchor),
            CircularPatternOrientation::Rotational => occ.motion,
        };
        let motion = super::move_body_evaluation::to_rigid_motion(&raw);
        seed.transformed_boolean_tool(self.history, self.document, motion, &marker)
            .map_err(|c| fail(format!("occurrence {}: {c}", idx + 1)))
    }
}

fn blend_src(feature: FeatureId, size: f64, edges: usize) -> BlendSource {
    BlendSource {
        feature,
        size,
        edges,
    }
}

fn circular_marker(
    doc: DocumentGuid,
    f: FeatureId,
    src: FeatureId,
    idx: usize,
) -> Result<Vec<u8>, String> {
    SemanticReferenceName::new(
        doc,
        f.0,
        4,
        "circular-pattern",
        "occurrence",
        &[src.0, (idx + 1) as u64],
    )
    .and_then(|n| n.encode())
}
