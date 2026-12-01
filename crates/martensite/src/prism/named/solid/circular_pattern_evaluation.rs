// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Circular Pattern features (#3918).
use super::*;
use oblikovati_model::{
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternComputeMethod, CircularPatternOrientation, ResolvedCircularAxis,
            ResolvedCircularPatternFeature, ResolvedCircularPatternFeatureKind,
        },
        extrusion_pattern::ExtrusionPatternOccurrence,
        move_body::ResolvedBodyMotion,
        sketch_emboss::{EmbossType, ResolvedSketchEmboss},
        sketch_prism::{PrismBoolean, ResolvedSketchPrism},
    },
    history::ResolvedDocumentSketch,
    identity::SemanticReferenceName,
};

const OPTIMIZED_FAILURE_MSG: &str =
    "Edit circular pattern failed: one or more feature occurrences failed to execute.";

fn circular_failure(feature: FeatureId, cause: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(Kind::InvalidResult, Entity::Body, cause)
            .for_feature(feature),
    )
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_circular_pattern_feature(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedCircularPatternFeature<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if input.compute_method == CircularPatternComputeMethod::Optimized {
            return Err(circular_failure(feature, OPTIMIZED_FAILURE_MSG.into()));
        }
        if input.occurrences.is_empty() {
            return self.preserve_body_for_circular_pattern(feature, body);
        }
        match input.target {
            ResolvedCircularPatternFeatureKind::Emboss { source, emboss } => self
                .evaluate_circular_emboss(
                    feature,
                    body,
                    source,
                    emboss,
                    input.axis,
                    input.orientation,
                    input.base_point,
                    &input.occurrences,
                ),
            ResolvedCircularPatternFeatureKind::Chamfer { .. }
            | ResolvedCircularPatternFeatureKind::Fillet { .. } => {
                self.preserve_body_for_circular_pattern(feature, body)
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
        axis: ResolvedCircularAxis,
        orientation: CircularPatternOrientation,
        base_point: Option<[f64; 3]>,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| circular_failure(feature, cause);
        let (signed_depth, operation) = match emboss.emboss_type {
            EmbossType::EmbossFromFace => (
                if emboss.direction_reversed {
                    -emboss.depth
                } else {
                    emboss.depth
                },
                PrismBoolean::Join,
            ),
            EmbossType::EngraveFromFace => (
                if emboss.direction_reversed {
                    emboss.depth
                } else {
                    -emboss.depth
                },
                PrismBoolean::Cut,
            ),
            EmbossType::EmbossEngraveFromPlane => {
                return Err(failure(OPTIMIZED_FAILURE_MSG.into()));
            }
        };
        let body_parent = body
            .body_reference_key(self.history, self.document)
            .map_err(PartFeatureFailure::BodyReference)?
            .to_vec();
        let prism = self
            .prism
            .as_mut()
            .ok_or_else(|| failure("expected certified prism replay".into()))?;
        let seed = prism
            .evaluate_prism(
                source,
                ResolvedSketchPrism {
                    sketch: ResolvedDocumentSketch { ..emboss.sketch },
                    sweep_start: emboss.sketch.plane,
                    selection: emboss.selection,
                    additional_outputs: &[],
                    displacement: [0., 0., signed_depth],
                    taper_radians: emboss.taper,
                    symmetric: false,
                    flip_side_to_cut: false,
                },
            )
            .map_err(|cause| PartFeatureFailure::Kernel(cause.for_feature(feature)))?;

        let seed_anchor = base_point.unwrap_or(emboss.sketch.plane.recipe().origin);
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
            let motion = match (orientation, occurrence.motion) {
                (
                    CircularPatternOrientation::Fixed,
                    ResolvedBodyMotion::Rotation {
                        origin,
                        direction,
                        radians,
                    },
                ) => {
                    let rotated = rotate_point(seed_anchor, origin, direction, radians);
                    let delta = [
                        rotated[0] - seed_anchor[0],
                        rotated[1] - seed_anchor[1],
                        rotated[2] - seed_anchor[2],
                    ];
                    if (delta[0].powi(2) + delta[1].powi(2) + delta[2].powi(2)).sqrt() < 1e-9 {
                        crate::RigidMotion::Rotation {
                            origin: axis.origin,
                            direction: axis.direction,
                            radians,
                        }
                    } else {
                        crate::RigidMotion::Translation(delta)
                    }
                }
                (_, motion) => super::move_body_evaluation::to_rigid_motion(&motion),
            };
            let tool = seed
                .transformed_boolean_tool(self.history, self.document, motion, &marker)
                .map_err(|cause| failure(format!("occurrence {}: {cause}", idx + 1)))?;
            tools.push(tool);
        }
        let result = body
            .extrusion_boolean_tools(self.history, self.document, tools, operation)
            .map_err(|cause| failure(format!("circular pattern emboss {operation}: {cause}")))?
            .with_body_parent(&body_parent)
            .name_topology(self.history, self.document, feature)
            .map_err(failure)?;
        let result = NamedSolid::Derived(Box::new(result));
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }

    fn preserve_body_for_circular_pattern(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| circular_failure(feature, cause);
        let candidate = body
            .rigid_candidate(
                self.history,
                self.document,
                &[crate::RigidMotion::Translation([0.0, 0.0, 0.0])],
            )
            .map_err(failure)?;
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        let result = NamedSolid::Derived(Box::new(named));
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }
}

fn rotate_point(point: [f64; 3], origin: [f64; 3], direction: [f64; 3], radians: f64) -> [f64; 3] {
    let len = (direction[0].powi(2) + direction[1].powi(2) + direction[2].powi(2)).sqrt();
    if len <= 1e-12 {
        return point;
    }
    let k = [direction[0] / len, direction[1] / len, direction[2] / len];
    let v = [
        point[0] - origin[0],
        point[1] - origin[1],
        point[2] - origin[2],
    ];
    let (s, c) = radians.sin_cos();
    let k_dot_v = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
    let k_cross_v = [
        k[1] * v[2] - k[2] * v[1],
        k[2] * v[0] - k[0] * v[2],
        k[0] * v[1] - k[1] * v[0],
    ];
    [
        origin[0] + v[0] * c + k_cross_v[0] * s + k[0] * k_dot_v * (1.0 - c),
        origin[1] + v[1] * c + k_cross_v[1] * s + k[1] * k_dot_v * (1.0 - c),
        origin[2] + v[2] * c + k_cross_v[2] * s + k[2] * k_dot_v * (1.0 - c),
    ]
}
