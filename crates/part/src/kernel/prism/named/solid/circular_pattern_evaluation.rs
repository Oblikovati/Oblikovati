// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Circular Pattern features (#3918).
use super::dressup_pattern::BlendSource;
use super::eval_helpers::prism_refusal;
use super::*;
use crate::{
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternComputeMethod, CircularPatternOrientation, ResolvedCircularAxis,
            ResolvedCircularPatternFeature, ResolvedCircularPatternFeatureKind,
        },
        extrusion_pattern::ExtrusionPatternOccurrence,
        move_body::ResolvedBodyMotion,
        sketch_emboss::ResolvedSketchEmboss,
    },
    identity::SemanticReferenceName,
};

const OPTIMIZED_FAILURE_MSG: &str =
    "Edit circular pattern failed: one or more feature occurrences failed to execute.";

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_circular_pattern_feature(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedCircularPatternFeature<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if input.compute_method == CircularPatternComputeMethod::Optimized {
            return Err(prism_refusal(feature, OPTIMIZED_FAILURE_MSG.into()));
        }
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
                    input.axis,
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
        axis: ResolvedCircularAxis,
        orientation: CircularPatternOrientation,
        base_point: Option<[f64; 3]>,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| prism_refusal(feature, cause);
        let seed_anchor = base_point.unwrap_or(emboss.sketch.plane.recipe().origin);
        let (body_parent, seed, operation) =
            self.evaluate_emboss_seed(feature, body, source, emboss, OPTIMIZED_FAILURE_MSG)?;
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
                    if (delta[0].powi(2) + delta[1].powi(2) + delta[2].powi(2)).sqrt()
                        < crate::tolerances::DIRECTION_TOL
                    {
                        crate::kernel::RigidMotion::Rotation {
                            origin: axis.origin,
                            direction: axis.direction,
                            radians,
                        }
                    } else {
                        crate::kernel::RigidMotion::Translation(delta)
                    }
                }
                (_, motion) => super::move_body_evaluation::to_rigid_motion(&motion),
            };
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

pub(super) fn rotate_point(
    point: [f64; 3],
    origin: [f64; 3],
    direction: [f64; 3],
    radians: f64,
) -> [f64; 3] {
    let len = (direction[0].powi(2) + direction[1].powi(2) + direction[2].powi(2)).sqrt();
    if len <= crate::tolerances::SINGULARITY_TOL {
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
