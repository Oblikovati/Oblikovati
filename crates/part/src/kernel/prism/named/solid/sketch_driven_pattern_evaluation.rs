// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Sketch Driven Pattern (#3918).
use super::{
    eval_helpers::prism_refusal,
    pattern_flip_cut::{
        FlippedCutTarget, FlippedOccurrenceApply, PatternPrismSeed, SeedToolRequest, is_flipped_cut,
    },
    *,
};
use crate::kernel::prism::named::blend::extrusion_boolean::BooleanTool;
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::PatternPrismSource,
        move_body::ResolvedBodyMotion,
        sketch_driven_pattern::{
            ResolvedSketchDrivenPattern, ResolvedSketchDrivenPatternKind,
            SketchDrivenPatternComputeMethod, SketchDrivenPatternOrientation,
        },
        sketch_prism::PrismBoolean,
    },
    identity::SemanticReferenceName,
    sketch::SketchPlane,
};

const OPTIMIZED_FAILURE_MSG: &str =
    "Edit Sketch Driven Pattern Failure: one or more feature occurrences failed to execute.";

fn project_onto_plane(point: [f64; 3], plane: SketchPlane) -> [f64; 3] {
    let origin = plane.recipe().origin;
    let normal = plane.normal();
    let d = (point[0] - origin[0]) * normal[0]
        + (point[1] - origin[1]) * normal[1]
        + (point[2] - origin[2]) * normal[2];
    [
        point[0] - d * normal[0],
        point[1] - d * normal[1],
        point[2] - d * normal[2],
    ]
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_sketch_driven_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchDrivenPattern<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| prism_refusal(feature, cause);
        if input.points.is_empty() {
            return Err(failure(
                "sketch driven pattern: expected at least one target point".into(),
            ));
        }
        if input.compute_method == SketchDrivenPatternComputeMethod::Optimized
            && input.orientation == SketchDrivenPatternOrientation::ReferenceFace
        {
            return Err(failure(OPTIMIZED_FAILURE_MSG.into()));
        }

        match input.target {
            ResolvedSketchDrivenPatternKind::Emboss { source, emboss } => self
                .evaluate_sketch_driven_emboss(
                    feature,
                    body,
                    source,
                    emboss,
                    &input.points,
                    input.base_point,
                ),
            ResolvedSketchDrivenPatternKind::Prisms { sources } => self
                .evaluate_sketch_driven_prisms(
                    feature,
                    body,
                    &sources,
                    &input.points,
                    input.base_point,
                ),
        }
    }

    fn append_translated_pattern_tools(
        &self,
        (feature, source): (FeatureId, FeatureId),
        seed: &NamedPrismSnapshot,
        sketch_plane: SketchPlane,
        points: &[[f64; 3]],
        explicit_base: Option<[f64; 3]>,
        tools: &mut Vec<BooleanTool>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| prism_refusal(feature, cause);
        let base = match explicit_base {
            Some(bp) => bp,
            None => {
                let seed_key = seed
                    .body_reference_key(self.history, self.document)
                    .map_err(failure)?;
                let center = seed
                    .body_bounds_center(self.history, self.document, seed_key)
                    .map_err(failure)?;
                project_onto_plane(center, sketch_plane)
            }
        };
        for (idx, pt) in points.iter().enumerate() {
            let delta = [pt[0] - base[0], pt[1] - base[1], pt[2] - base[2]];
            let marker = SemanticReferenceName::new(
                self.document,
                feature.0,
                4,
                "sketch-driven-pattern",
                "occurrence",
                &[source.0, (idx + 1) as u64],
            )
            .and_then(|name| name.encode())
            .map_err(failure)?;
            let tool = seed
                .transformed_boolean_tool(
                    self.history,
                    self.document,
                    crate::kernel::RigidMotion::Translation(delta),
                    &marker,
                )
                .map_err(failure)?;
            tools.push(tool);
        }
        Ok(())
    }

    fn evaluate_sketch_driven_emboss(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        emboss: crate::feature::sketch_emboss::ResolvedSketchEmboss<'_>,
        points: &[[f64; 3]],
        explicit_base: Option<[f64; 3]>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let sketch_plane = emboss.sketch.plane;
        let (body_parent, seed, operation) =
            self.evaluate_emboss_seed(feature, body, source, emboss, OPTIMIZED_FAILURE_MSG)?;
        let mut tools = Vec::with_capacity(points.len());
        self.append_translated_pattern_tools(
            (feature, source),
            &seed,
            sketch_plane,
            points,
            explicit_base,
            &mut tools,
        )?;
        self.apply_boolean_pattern_tools(
            feature,
            body,
            &body_parent,
            tools,
            operation,
            "sketch driven pattern emboss",
        )
    }

    fn evaluate_sketch_driven_prisms(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: &[PatternPrismSource<'_>],
        points: &[[f64; 3]],
        explicit_base: Option<[f64; 3]>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let body_parent = body
            .body_reference_key(self.history, self.document)
            .map_err(PartFeatureFailure::BodyReference)?
            .to_vec();
        let mut batch = start_sketch_prism_batch(feature, body, sources, &body_parent)?;
        for src in sources {
            self.apply_sketch_driven_prism_source(&mut batch, src, points, explicit_base)?;
        }
        self.flush_sketch_pattern_batch(&mut batch)?;
        self.verify_and_return(body, batch.current)
    }

    fn apply_sketch_driven_prism_source(
        &mut self,
        batch: &mut SketchPatternBatch<'_>,
        src: &PatternPrismSource<'_>,
        points: &[[f64; 3]],
        explicit_base: Option<[f64; 3]>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let seed = self.evaluate_pattern_prism_seed(batch.feature, src)?;
        let plane = src.prism.sketch.plane;
        let base = self.resolve_sketch_pattern_base(batch.feature, &seed, plane, explicit_base)?;
        if is_flipped_cut(src) {
            return self.run_flipped_sketch_prism_source(batch, src, &seed, base, points);
        }
        self.switch_sketch_batch_operation(batch, src.operation)?;
        self.append_translated_seed_tools(batch, src, &seed, base, points)
    }

    fn run_flipped_sketch_prism_source(
        &self,
        batch: &mut SketchPatternBatch<'_>,
        src: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        base: [f64; 3],
        points: &[[f64; 3]],
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        self.flush_sketch_pattern_batch(batch)?;
        batch.operation = src.operation;
        self.apply_flipped_sketch_driven_points(batch, src, seed, base, points)
    }

    fn switch_sketch_batch_operation(
        &self,
        batch: &mut SketchPatternBatch<'_>,
        operation: PrismBoolean,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if operation == batch.operation {
            return Ok(());
        }
        self.flush_sketch_pattern_batch(batch)?;
        batch.operation = operation;
        Ok(())
    }

    fn flush_sketch_pattern_batch(
        &self,
        batch: &mut SketchPatternBatch<'_>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if batch.tools.is_empty() {
            return Ok(());
        }
        batch.current = self.apply_boolean_pattern_tools(
            batch.feature,
            &batch.current,
            batch.body_parent,
            std::mem::take(&mut batch.tools),
            batch.operation,
            "sketch driven pattern prism",
        )?;
        Ok(())
    }

    fn resolve_sketch_pattern_base(
        &self,
        feature: FeatureId,
        seed: &PatternPrismSeed,
        sketch_plane: SketchPlane,
        explicit_base: Option<[f64; 3]>,
    ) -> Result<[f64; 3], PartFeatureFailure<EvaluationFailure>> {
        if let Some(base) = explicit_base {
            return Ok(base);
        }
        let center = self
            .pattern_seed_bounds_center(seed)
            .map_err(|cause| prism_refusal(feature, cause))?;
        Ok(project_onto_plane(center, sketch_plane))
    }

    fn append_translated_seed_tools(
        &self,
        batch: &mut SketchPatternBatch<'_>,
        source: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        base: [f64; 3],
        points: &[[f64; 3]],
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        for (occ_idx, &pt) in points.iter().enumerate() {
            let motion = translation_from(base, pt);
            self.append_sketch_seed_point(batch, source, seed, occ_idx, &motion)?;
        }
        Ok(())
    }

    fn append_sketch_seed_point(
        &self,
        batch: &mut SketchPatternBatch<'_>,
        source: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        occ_idx: usize,
        motion: &ResolvedBodyMotion,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let fail = |cause: String| prism_refusal(batch.feature, cause);
        let marker = sketch_driven_marker(self.document, batch.feature, source.source, occ_idx)
            .map_err(fail)?;
        let req = SeedToolRequest::new(batch.feature, source, seed, motion, &marker, occ_idx);
        self.append_transformed_seed_tools(&req, &mut batch.tools)
            .map_err(fail)
    }

    fn apply_flipped_sketch_driven_points(
        &self,
        batch: &mut SketchPatternBatch<'_>,
        source: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        base: [f64; 3],
        points: &[[f64; 3]],
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        for (idx, &pt) in points.iter().enumerate() {
            let motion = translation_from(base, pt);
            self.apply_flipped_sketch_point(batch, source, seed, idx, &motion)?;
        }
        Ok(())
    }

    fn apply_flipped_sketch_point(
        &self,
        batch: &mut SketchPatternBatch<'_>,
        source: &PatternPrismSource<'_>,
        seed: &PatternPrismSeed,
        idx: usize,
        motion: &ResolvedBodyMotion,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let marker = sketch_driven_marker(self.document, batch.feature, source.source, idx)
            .map_err(|cause| prism_refusal(batch.feature, cause))?;
        let tag = format!("sk-flip-cut-s{}-o{}", source.source.0, idx + 1);
        let target = FlippedCutTarget::strict(batch.feature, &batch.current, batch.body_parent);
        let req = FlippedOccurrenceApply::new(target, source, seed, motion, &marker, &tag);
        batch.current = self.apply_flipped_pattern_cut_occurrence(req)?;
        Ok(())
    }
}

struct SketchPatternBatch<'a> {
    feature: FeatureId,
    body_parent: &'a [u8],
    current: NamedSolid,
    tools: Vec<BooleanTool>,
    operation: PrismBoolean,
}

fn start_sketch_prism_batch<'a>(
    feature: FeatureId,
    body: &NamedSolid,
    sources: &[PatternPrismSource<'_>],
    body_parent: &'a [u8],
) -> Result<SketchPatternBatch<'a>, PartFeatureFailure<EvaluationFailure>> {
    let msg = "sketch driven pattern: expected at least one prism";
    let first = sources
        .first()
        .ok_or_else(|| prism_refusal(feature, msg.into()))?;
    Ok(SketchPatternBatch {
        feature,
        body_parent,
        current: body.clone(),
        tools: Vec::new(),
        operation: first.operation,
    })
}

fn translation_from(base: [f64; 3], pt: [f64; 3]) -> ResolvedBodyMotion {
    ResolvedBodyMotion::Translation([pt[0] - base[0], pt[1] - base[1], pt[2] - base[2]])
}

fn sketch_driven_marker(
    document: DocumentGuid,
    feature: FeatureId,
    source: FeatureId,
    idx: usize,
) -> Result<Vec<u8>, String> {
    SemanticReferenceName::new(
        document,
        feature.0,
        4,
        "sketch-driven-pattern",
        "occurrence",
        &[source.0, (idx + 1) as u64],
    )
    .and_then(|name| name.encode())
}
