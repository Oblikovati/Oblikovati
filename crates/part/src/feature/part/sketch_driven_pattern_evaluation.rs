// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Sketch Driven Pattern features against resolved sketch points (#3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::{
    feature::{
        FeatureId,
        move_body::ResolvedBodyMotion,
        sketch_driven_pattern::{
            ResolvedSketchDrivenPattern, ResolvedSketchDrivenPatternKind,
            SketchDrivenPatternBasePoint, SketchDrivenPatternDefinition,
            SketchDrivenPatternOrientation,
        },
    },
    history::DocumentSnapshot,
};

type ResolvedPrismPatternTarget<'a> = (
    super::body_lineage::BodySlot,
    Vec<&'a [u8]>,
    ResolvedSketchDrivenPatternKind<'a>,
);

/// Without a base point the kernel starts at the middle of the source, which only it knows.
fn motions_from(
    base_point: Option<[f64; 3]>,
    points: &[[f64; 3]],
) -> Result<Vec<ResolvedBodyMotion>, String> {
    let base = base_point.ok_or("expected a sketch driven pattern with a base point")?;
    let step = |point: &[f64; 3]| {
        ResolvedBodyMotion::Translation(std::array::from_fn(|axis| point[axis] - base[axis]))
    };
    Ok(points.iter().map(step).collect())
}

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_sketch_driven_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchDrivenPatternDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let recipe = definition.recipe();
        let points = self.resolve_pattern_sketch_points(snapshot, definition)?;
        let first_id = *recipe.sources.first().ok_or_else(|| {
            PartFeatureFailure::Unsupported(
                "sketch driven pattern: expected at least one source feature".into(),
            )
        })?;
        let first = snapshot
            .work_geometry
            .get(first_id)
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;

        let (slot, target_keys, target_kind) = match first.definition() {
            PartFeatureDefinition::SketchEmboss(emboss) => {
                if recipe.sources.len() != 1 {
                    return Err(PartFeatureFailure::Unsupported(
                        "sketch driven pattern emboss: expected a single source feature".into(),
                    ));
                }
                let (key, source) = emboss.target_body();
                let slot =
                    resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
                        .map_err(PartFeatureFailure::BodyReference)?;
                let resolved = emboss
                    .resolve_for_replay(snapshot, &self.datums)
                    .map_err(PartFeatureFailure::EmbossInput)?;
                (
                    slot,
                    vec![key],
                    ResolvedSketchDrivenPatternKind::Emboss {
                        source: first_id,
                        emboss: resolved,
                    },
                )
            }
            PartFeatureDefinition::SketchPrism(_) => {
                self.resolve_sketch_driven_prisms(snapshot, backend, &recipe.sources)?
            }
            other => {
                return Err(PartFeatureFailure::Unsupported(format!(
                    "sketch driven pattern source {first_id:?} ({}): expected an emboss or extrusion",
                    other.kind()
                )));
            }
        };

        let body = self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "sketch driven pattern target slot {slot:?}: expected an active body"
            ))
        })?;
        let base_point = match &recipe.base_point {
            Some(SketchDrivenPatternBasePoint::Vertex(key)) => Some(
                backend
                    .resolve_topology_point(body, key)
                    .map_err(PartFeatureFailure::BodyReference)?,
            ),
            Some(SketchDrivenPatternBasePoint::Coordinates(coords)) => Some(*coords),
            None => None,
        };
        if recipe.orientation == SketchDrivenPatternOrientation::ReferenceFace {
            let face_key = recipe.reference_face.as_deref().ok_or_else(|| {
                PartFeatureFailure::BodyReference(
                    "sketch driven pattern reference orientation: expected a reference face".into(),
                )
            })?;
            backend
                .resolve_planar_face(body, face_key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }

        let motions = motions_from(base_point, &points);
        let input = ResolvedSketchDrivenPattern {
            points,
            base_point,
            orientation: recipe.orientation,
            compute_method: recipe.compute_method,
            target: target_kind,
        };
        let result = backend.evaluate_sketch_driven_pattern(feature, body, input)?;
        for key in target_keys {
            backend
                .verify_body_reference(&result, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.trace_pattern(feature, &recipe.sources, motions);
        self.commit_replaced_body(slot, feature, result)
    }

    fn resolve_pattern_sketch_points(
        &self,
        snapshot: &DocumentSnapshot,
        definition: &SketchDrivenPatternDefinition,
    ) -> Result<Vec<[f64; 3]>, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let recipe = definition.recipe();
        let entry = snapshot
            .sketches
            .get(recipe.point_sketch)
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
        let plane = snapshot
            .resolve_sketch_plane_with_replay_datums(recipe.point_sketch, &self.datums)
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
        let frame = plane.recipe();
        let mut points = Vec::with_capacity(recipe.points.len());
        for &entity_id in &recipe.points {
            let point = entry
                .geometry()
                .point(entity_id)
                .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
            let [u, v] = point.position;
            let p3 = [
                frame.origin[0] + u * frame.x_axis[0] + v * frame.y_axis[0],
                frame.origin[1] + u * frame.x_axis[1] + v * frame.y_axis[1],
                frame.origin[2] + u * frame.x_axis[2] + v * frame.y_axis[2],
            ];
            points.push(p3);
        }
        Ok(points)
    }

    fn resolve_sketch_driven_prisms<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        source_ids: &[FeatureId],
    ) -> Result<ResolvedPrismPatternTarget<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let (slot, target_keys, sources) = self.resolve_pattern_prism_sources(
            snapshot,
            backend,
            source_ids,
            "sketch driven pattern",
            "sketch driven pattern",
        )?;
        Ok((
            slot,
            target_keys,
            ResolvedSketchDrivenPatternKind::Prisms { sources },
        ))
    }
}
