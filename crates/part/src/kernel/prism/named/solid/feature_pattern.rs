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
        let failure = |cause| pattern_failure(feature, cause);
        let filtered = match boundary {
            Some(boundary) => {
                let ids: Vec<_> = sources.iter().map(source_id).collect();
                self.occurrences_inside(body, &ids, boundary, occurrences)
                    .map_err(failure)?
            }
            None => occurrences.to_vec(),
        };
        let body_parent = body
            .body_reference_key(self.history, self.document)
            .map_err(PartFeatureFailure::BodyReference)?
            .to_vec();
        let mut current = body.clone();
        for (source_idx, source) in sources.into_iter().enumerate() {
            current = match source {
                PatternFeatureSource::Prism(prism_source) => self.apply_single_prism_pattern(
                    feature,
                    &current,
                    &prism_source,
                    &filtered,
                    &body_parent,
                )?,
                PatternFeatureSource::Tool(tool_source) => self.apply_tool_source_pattern(
                    feature,
                    &current,
                    *tool_source,
                    source_idx,
                    &filtered,
                    &body_parent,
                )?,
                PatternFeatureSource::Chamfer {
                    source: chamfer_id,
                    distance,
                } => self.apply_chamfer_pattern(
                    feature,
                    &current,
                    chamfer_id,
                    distance,
                    &filtered,
                    &body_parent,
                )?,
                PatternFeatureSource::SolidBody { source: solid_id } => self
                    .apply_solid_body_pattern(
                        feature,
                        &current,
                        solid_id,
                        &filtered,
                        &body_parent,
                    )?,
            };
        }
        self.verify_and_return(body, current)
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
        let failure = |cause| pattern_failure(feature, cause);
        let wedges =
            build_chamfer_seed_wedges(self.history, self.document, body, chamfer_source, distance)
                .map_err(failure)?;
        let resolution = self.resolution.map(policy_resolution);
        let mut tools = Vec::new();
        for &occurrence in occurrences {
            let marker = occurrence_name(self.document, feature, chamfer_source, occurrence)
                .map_err(failure)?;
            for (wedge_idx, wedge) in wedges.iter().enumerate() {
                let tool = transform_shape_to_tool(
                    self.document,
                    feature,
                    wedge,
                    &occurrence.motion,
                    &marker,
                    wedge_idx,
                    resolution,
                )
                .map_err(failure)?;
                tools.push(tool);
            }
        }
        self.apply_pattern_tools(feature, body, tools, PrismBoolean::Cut, body_parent)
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
        let failure = |cause| pattern_failure(feature, cause);
        let tools = self
            .build_body_pattern_tools(feature, body, solid_source, occurrences)
            .map_err(failure)?;
        self.apply_pattern_tools(feature, body, tools, PrismBoolean::Join, body_parent)
    }

    fn build_body_pattern_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        solid_source: FeatureId,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<Vec<BooleanTool>, String> {
        let base_shape = body.native_shape(self.history, self.document)?;
        let resolution = self.resolution.map(policy_resolution);
        occurrences
            .iter()
            .map(|&occ| {
                let marker = occurrence_name(self.document, feature, solid_source, occ)?;
                transform_shape_to_tool(
                    self.document,
                    feature,
                    base_shape,
                    &occ.motion,
                    &marker,
                    0,
                    resolution,
                )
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
        combined: Shape,
    ) -> Result<NamedSolid, String> {
        let deleted = body.prior_non_body_keys(self.history, self.document, body_parent)?;
        let res = self.resolution.map(policy_resolution);
        let topology =
            BlendNamedTopology::from_trimmed_shell_preserving_body(PreservedDerivedBody {
                history: self.history,
                document: self.document,
                feature,
                primary_body: body_parent.to_vec(),
                deleted,
                shape: combined,
                resolution: res,
            })?
            .inherit_splits_from(body);
        Ok(NamedSolid::Derived(Box::new(topology)))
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
