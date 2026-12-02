// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Sketch Driven Pattern (#3918).
use super::eval_helpers::prism_refusal;
use super::*;
use crate::prism::named::blend::extrusion_boolean::BooleanTool;
use oblikovati_model::{
    feature::{
        FeatureId,
        sketch_driven_pattern::{
            ResolvedSketchDrivenPattern, ResolvedSketchDrivenPatternKind,
            SketchDrivenPatternComputeMethod, SketchDrivenPatternOrientation,
        },
        sketch_prism::ResolvedSketchPrism,
    },
    history::ResolvedDocumentSketch,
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
        feature: FeatureId,
        source: FeatureId,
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
                    crate::RigidMotion::Translation(delta),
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
        emboss: oblikovati_model::feature::sketch_emboss::ResolvedSketchEmboss<'_>,
        points: &[[f64; 3]],
        explicit_base: Option<[f64; 3]>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let sketch_plane = emboss.sketch.plane;
        let (body_parent, seed, operation) =
            self.evaluate_emboss_seed(feature, body, source, emboss, OPTIMIZED_FAILURE_MSG)?;
        let mut tools = Vec::with_capacity(points.len());
        self.append_translated_pattern_tools(
            feature,
            source,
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
        sources: &[oblikovati_model::feature::extrusion_pattern::PatternPrismSource<'_>],
        points: &[[f64; 3]],
        explicit_base: Option<[f64; 3]>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| prism_refusal(feature, cause);
        let first = sources
            .first()
            .ok_or_else(|| failure("sketch driven pattern: expected at least one prism".into()))?;
        let operation = first.operation;
        let body_parent = body
            .body_reference_key(self.history, self.document)
            .map_err(PartFeatureFailure::BodyReference)?
            .to_vec();
        let mut tools = Vec::with_capacity(sources.len() * points.len());
        for src in sources {
            let sketch_plane = src.prism.sketch.plane;
            let prism = self
                .prism
                .as_mut()
                .ok_or_else(|| failure("expected certified prism replay".into()))?;
            let seed = prism
                .evaluate_prism(
                    src.source,
                    ResolvedSketchPrism {
                        sketch: ResolvedDocumentSketch { ..src.prism.sketch },
                        sweep_start: src.prism.sweep_start,
                        selection: src.prism.selection,
                        additional_outputs: src.prism.additional_outputs,
                        displacement: src.prism.displacement,
                        taper_radians: src.prism.taper_radians,
                        symmetric: src.prism.symmetric,
                        flip_side_to_cut: false,
                    },
                )
                .map_err(|cause| PartFeatureFailure::Kernel(cause.for_feature(feature)))?;
            self.append_translated_pattern_tools(
                feature,
                src.source,
                &seed,
                sketch_plane,
                points,
                explicit_base,
                &mut tools,
            )?;
        }
        self.apply_boolean_pattern_tools(
            feature,
            body,
            &body_parent,
            tools,
            operation,
            "sketch driven pattern prism",
        )
    }
}
