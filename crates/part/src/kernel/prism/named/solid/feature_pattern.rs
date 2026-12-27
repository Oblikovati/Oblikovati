// SPDX-License-Identifier: GPL-2.0-only
//! Generalized B-rep rectangular pattern evaluation for prisms, embosses, chamfers, solids, and boundaries (#3918).
#[path = "feature_pattern_tools.rs"]
pub(super) mod tools;

use super::{
    extrusion_pattern::{occurrence_name, pattern_failure},
    pattern_flip_cut::{
        FlippedCutTarget, FlippedOccurrenceApply, PatternPrismSeed, SeedToolRequest, is_flipped_cut,
    },
    *,
};
use crate::{
    feature::{
        extrusion_pattern::{
            ExtrusionPatternOccurrence, PatternFeatureSource, PatternPrismSource,
            ResolvedPatternBoundary,
        },
        sketch_prism::PrismBoolean,
    },
    kernel::prism::named::blend::extrusion_boolean::BooleanTool,
};
use tools::{build_chamfer_seed_wedges, policy_resolution, transform_shape_to_tool};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_feature_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: Vec<PatternFeatureSource<'_>>,
        occurrences: &[ExtrusionPatternOccurrence],
        boundary: Option<&ResolvedPatternBoundary>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if occurrences.is_empty() {
            return Ok(body.clone());
        }
        let filtered =
            self.filter_pattern_occurrences(feature, body, &sources, occurrences, boundary)?;
        let parent = self.body_parent_key(body)?;
        let mut current = body.clone();
        for (idx, source) in sources.into_iter().enumerate() {
            current =
                self.apply_pattern_source(feature, &current, source, idx, (&filtered, &parent))?;
        }
        self.verify_and_return(body, current)
    }

    fn filter_pattern_occurrences(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: &[PatternFeatureSource<'_>],
        occurrences: &[ExtrusionPatternOccurrence],
        boundary: Option<&ResolvedPatternBoundary>,
    ) -> Result<Vec<ExtrusionPatternOccurrence>, PartFeatureFailure<EvaluationFailure>> {
        let Some(boundary) = boundary else {
            return Ok(occurrences.to_vec());
        };
        let ids: Vec<_> = sources.iter().map(source_id).collect();
        self.occurrences_inside(body, &ids, boundary, occurrences)
            .map_err(|c| pattern_failure(feature, c))
    }

    fn apply_pattern_source(
        &mut self,
        feature: FeatureId,
        current: &NamedSolid,
        source: PatternFeatureSource<'_>,
        idx: usize,
        (occ, parent): (&[ExtrusionPatternOccurrence], &[u8]),
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        match source {
            PatternFeatureSource::Prism(s) => {
                self.apply_single_prism_pattern(feature, current, &s, occ, parent)
            }
            PatternFeatureSource::Tool(s) => {
                self.apply_tool_source_pattern(feature, current, *s, idx, occ, parent)
            }
            PatternFeatureSource::Chamfer {
                source: id,
                distance,
            } => self.apply_chamfer_pattern(feature, current, id, distance, occ, parent),
            PatternFeatureSource::SolidBody { source: id } => {
                self.apply_solid_body_pattern(feature, current, id, occ, parent)
            }
        }
    }

    fn apply_single_prism_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: &PatternPrismSource<'_>,
        occurrences: &[ExtrusionPatternOccurrence],
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let seed = self.evaluate_pattern_prism_seed(feature, source)?;
        if is_flipped_cut(source) {
            let target = FlippedCutTarget::strict(feature, body, body_parent);
            return self.apply_flipped_feature_prism_pattern(target, source, &seed, occurrences);
        }
        let tools = self.build_feature_prism_tools(feature, source, &seed, occurrences)?;
        self.apply_pattern_tools(feature, body, tools, source.operation, body_parent)
    }

    fn build_feature_prism_tools(
        &self,
        feature: FeatureId,
        source: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<BooleanTool>, PartFeatureFailure<EvaluationFailure>> {
        let mut tools = Vec::with_capacity(occurrences.len());
        for (occ_idx, &occ) in occurrences.iter().enumerate() {
            self.append_feature_prism_step(feature, source, seed, (occ_idx, occ), &mut tools)?;
        }
        Ok(tools)
    }

    fn append_feature_prism_step(
        &self,
        feature: FeatureId,
        source: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        (occ_idx, occ): (usize, ExtrusionPatternOccurrence),
        tools: &mut Vec<BooleanTool>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let marker = occurrence_name(self.document, feature, source.source, occ)
            .map_err(|cause| pattern_failure(feature, cause))?;
        let req = SeedToolRequest::new(feature, source, seed, &occ.motion, &marker, occ_idx);
        self.append_transformed_seed_tools(&req, tools)
            .map_err(|cause| pattern_failure(feature, format!("cell {:?}: {cause}", occ.offset)))
    }

    fn apply_flipped_feature_prism_pattern(
        &self,
        target: FlippedCutTarget<'_>,
        source: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let mut current = target.body.clone();
        for (occ_idx, &occ) in occurrences.iter().enumerate() {
            let step_target = FlippedCutTarget {
                body: &current,
                ..target
            };
            current = self.apply_flipped_feature_step(step_target, source, seed, (occ_idx, occ))?;
        }
        Ok(current)
    }

    fn apply_flipped_feature_step(
        &self,
        target: FlippedCutTarget<'_>,
        source: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        (occ_idx, occ): (usize, ExtrusionPatternOccurrence),
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let marker = occurrence_name(self.document, target.feature, source.source, occ)
            .map_err(|cause| pattern_failure(target.feature, cause))?;
        let tag = format!("flip-cut-s{}-o{}", source.source.0, occ_idx + 1);
        let req = FlippedOccurrenceApply::new(target, source, seed, &occ.motion, &marker, &tag);
        self.apply_flipped_pattern_cut_occurrence(req)
    }

    fn apply_chamfer_pattern(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        chamfer_source: FeatureId,
        distance: f64,
        occurrences: &[ExtrusionPatternOccurrence],
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let tools = self
            .build_chamfer_pattern_tools(feature, body, chamfer_source, distance, occurrences)
            .map_err(|c| pattern_failure(feature, c))?;
        self.apply_pattern_tools(feature, body, tools, PrismBoolean::Cut, body_parent)
    }

    fn build_chamfer_pattern_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        chamfer_source: FeatureId,
        distance: f64,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<BooleanTool>, String> {
        let wedges =
            build_chamfer_seed_wedges(self.history, self.document, body, chamfer_source, distance)?;
        let res = self.resolution.map(policy_resolution);
        let mut tools = Vec::new();
        for &occ in occurrences {
            let m = occurrence_name(self.document, feature, chamfer_source, occ)?;
            self.append_wedge_tools(feature, &wedges, &occ.motion, &m, res, &mut tools)?;
        }
        Ok(tools)
    }

    fn append_wedge_tools(
        &self,
        feature: FeatureId,
        wedges: &[Shape],
        motion: &crate::feature::move_body::ResolvedBodyMotion,
        marker: &[u8],
        res: Option<PrismResolution>,
        tools: &mut Vec<BooleanTool>,
    ) -> Result<(), String> {
        for (i, w) in wedges.iter().enumerate() {
            tools.push(transform_shape_to_tool(
                self.document,
                feature,
                w,
                motion,
                marker,
                i,
                res,
            )?);
        }
        Ok(())
    }

    fn apply_solid_body_pattern(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        solid_source: FeatureId,
        occurrences: &[ExtrusionPatternOccurrence],
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if body.is_surface() {
            return self.apply_surface_body_pattern(
                feature,
                body,
                solid_source,
                occurrences,
                body_parent,
            );
        }
        let tools = self
            .build_body_pattern_tools(feature, body, solid_source, occurrences)
            .map_err(|c| pattern_failure(feature, c))?;
        self.apply_pattern_tools(feature, body, tools, PrismBoolean::Join, body_parent)
    }

    fn build_body_pattern_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        solid_source: FeatureId,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<BooleanTool>, String> {
        let base = body.native_shape(self.history, self.document)?;
        let res = self.resolution.map(policy_resolution);
        occurrences
            .iter()
            .map(|&occ| {
                let m = occurrence_name(self.document, feature, solid_source, occ)?;
                transform_shape_to_tool(self.document, feature, base, &occ.motion, &m, 0, res)
            })
            .collect()
    }

    fn apply_surface_body_pattern(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        solid_source: FeatureId,
        occurrences: &[ExtrusionPatternOccurrence],
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let fail = |cause| pattern_failure(feature, cause);
        let combined = self
            .build_surface_pattern_shell(feature, body, solid_source, occurrences)
            .map_err(fail)?;
        self.name_surface_pattern_shell(feature, body, body_parent, combined)
            .map_err(fail)
    }

    fn name_surface_pattern_shell(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        body_parent: &[u8],
        shape: Shape,
    ) -> Result<NamedSolid, String> {
        let deleted = body.prior_non_body_keys(self.history, self.document, body_parent)?;
        let p = PreservedDerivedBody {
            history: self.history,
            document: self.document,
            feature,
            primary_body: body_parent.to_vec(),
            deleted,
            shape,
            resolution: self.resolution.map(policy_resolution),
        };
        let topo =
            BlendNamedTopology::from_trimmed_shell_preserving_body(p)?.inherit_splits_from(body);
        Ok(NamedSolid::Derived(Box::new(topo)))
    }

    fn build_surface_pattern_shell(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        solid_source: FeatureId,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Shape, String> {
        let base_shape = body.native_shape(self.history, self.document)?;
        let mut combined = empty_surface_shell();
        let mut base_copy =
            crate::kernel::checked_shape::copy_shape(base_shape, "surface pattern seed")
                .map_err(|e| e.to_string())?;
        append_shell_faces(base_copy.shape().map_err(|e| e.to_string())?, &mut combined)?;
        for tool in self.build_body_pattern_tools(feature, body, solid_source, occurrences)? {
            append_shell_faces(&tool.shape, &mut combined)?;
        }
        Ok(combined)
    }
}

fn source_id(source: &PatternFeatureSource<'_>) -> FeatureId {
    match source {
        PatternFeatureSource::Prism(prism) => prism.source,
        PatternFeatureSource::Tool(tool) => tool.source,
        PatternFeatureSource::Chamfer { source, .. }
        | PatternFeatureSource::SolidBody { source } => *source,
    }
}

fn empty_surface_shell() -> Shape {
    use martensite_tkbrep::topods::{Builder, Shell};
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    shell.into_shape()
}

fn append_shell_faces(src: &Shape, dst: &mut Shape) -> Result<(), String> {
    use martensite_tkbrep::{topexp::Explorer, topods::Builder};
    use martensite_tkg3d::top_abs::ShapeEnum;
    let mut exp = Explorer::new(src, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|e| format!("surface pattern face explorer: {e}"))?;
    for face in &mut exp {
        Builder
            .add(dst, &face)
            .map_err(|e| format!("surface pattern add face: {e}"))?;
    }
    Ok(())
}
