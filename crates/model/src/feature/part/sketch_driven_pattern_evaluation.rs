// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Sketch Driven Pattern features against resolved sketch points (#3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_resolution::{resolve_body_face, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::PatternPrismSource,
        sketch_driven_pattern::{
            ResolvedSketchDrivenPattern, ResolvedSketchDrivenPatternKind,
            SketchDrivenPatternBasePoint, SketchDrivenPatternDefinition,
            SketchDrivenPatternOrientation,
        },
        work_geometry::DatumFaceResolver,
        work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
};

type ResolvedPrismPatternTarget<'a> = (
    super::body_lineage::BodySlot,
    Vec<&'a [u8]>,
    ResolvedSketchDrivenPatternKind<'a>,
);

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_sketch_driven_pattern<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &SketchDrivenPatternDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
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
        let reference_face = match (recipe.orientation, recipe.reference_face.as_deref()) {
            (SketchDrivenPatternOrientation::ReferenceFace, Some(face_key)) => Some(
                backend
                    .resolve_planar_face(body, face_key)
                    .map_err(PartFeatureFailure::BodyReference)?,
            ),
            (SketchDrivenPatternOrientation::ReferenceFace, None) => {
                return Err(PartFeatureFailure::BodyReference(
                    "sketch driven pattern reference orientation: expected a reference face".into(),
                ));
            }
            (SketchDrivenPatternOrientation::Identical, _) => None,
        };

        let input = ResolvedSketchDrivenPattern {
            points,
            base_point,
            orientation: recipe.orientation,
            reference_face,
            compute_method: recipe.compute_method,
            target: target_kind,
        };
        let result = backend.evaluate_sketch_driven_pattern(feature, body, input)?;
        for key in target_keys {
            backend
                .verify_body_reference(&result, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.body_lineage
            .replace(slot, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&slot);
        self.bodies.insert(feature.into(), result);
        Ok(())
    }

    fn resolve_pattern_sketch_points(
        &self,
        snapshot: &DocumentSnapshot,
        definition: &SketchDrivenPatternDefinition,
    ) -> Result<Vec<[f64; 3]>, PartFeatureFailure<Failure>> {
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

    fn resolve_sketch_driven_prisms<'a, B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &mut B,
        source_ids: &[FeatureId],
    ) -> Result<ResolvedPrismPatternTarget<'a>, PartFeatureFailure<Failure>> {
        let mut slot = None;
        let mut sources = Vec::new();
        let mut target_keys = Vec::new();
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &|reference: &WorkPlaneFaceReference| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)
            },
        };
        for source in source_ids {
            let authored = snapshot
                .work_geometry
                .get(*source)
                .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
            let PartFeatureDefinition::SketchPrism(prism) = authored.definition() else {
                return Err(PartFeatureFailure::Unsupported(format!(
                    "sketch driven pattern source {source:?}: expected an extrusion"
                )));
            };
            let target = prism.boolean_target().ok_or_else(|| {
                PartFeatureFailure::Unsupported(format!(
                    "sketch driven pattern source {source:?}: expected a Join or Cut extrusion"
                ))
            })?;
            let current = resolve_body_slot(
                &self.bodies,
                &self.body_lineage,
                backend,
                target.source(),
                target.key(),
            )
            .map_err(PartFeatureFailure::BodyReference)?;
            if slot.is_some_and(|other| current != other)
                || !self
                    .body_lineage
                    .candidates(*source)
                    .any(|id| id == current)
            {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "sketch driven pattern source {source:?}: expected a healthy source on the common current body"
                )));
            }
            let body = &self.bodies[&current];
            let input = prism
                .resolve_with_datums(snapshot, &self.datums, &resolver, |p, direction| {
                    backend.prism_through_all_span(body, p, direction)
                })
                .map_err(PartFeatureFailure::Inputs)?;
            sources.push(PatternPrismSource {
                source: *source,
                prism: input,
                operation: target.operation(),
            });
            target_keys.push(target.key());
            slot = Some(current);
        }
        let slot = slot.ok_or_else(|| {
            PartFeatureFailure::BodyReference(
                "sketch driven pattern: expected a source body".into(),
            )
        })?;
        Ok((
            slot,
            target_keys,
            ResolvedSketchDrivenPatternKind::Prisms { sources },
        ))
    }
}
