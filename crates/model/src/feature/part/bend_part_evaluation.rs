// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Bend Part features during ordered part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_resolution::{resolve_body_face, resolve_body_slot},
};
use crate::{
    document_sketch::SketchPlacement,
    feature::{
        FeatureId,
        bend_part::{BendPartDefinition, ResolvedBendPart},
    },
    history::DocumentSnapshot,
};

type BendLineGeometry = ([f64; 3], [f64; 3], [f64; 3]);

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_bend_part<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &BendPartDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            definition.body_source(),
            definition.body(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let (line_start, line_end, plane_normal) = self
            .resolve_bend_line(snapshot, backend, definition)
            .map_err(PartFeatureFailure::BodyReference)?;
        let input = ResolvedBendPart {
            line_start,
            line_end,
            plane_normal,
            radius_cm: definition.radius_cm(),
            angle_rad: definition.angle_rad(),
            side: definition.side(),
            direction: definition.direction(),
            bend_minimum: definition.bend_minimum(),
        };
        let body = self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "bend part body slot {slot:?}: expected an active solid body"
            ))
        })?;
        let result = backend.evaluate_bend_part(feature, body, input)?;
        backend
            .verify_body_reference(&result, definition.body())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.body_lineage
            .replace(slot, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&slot);
        self.bodies.insert(feature.into(), result);
        Ok(())
    }

    fn resolve_bend_line<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &B,
        definition: &BendPartDefinition,
    ) -> Result<BendLineGeometry, String> {
        let sketch_id = definition.sketch();
        let entity = definition.line_entity();
        let placed = snapshot
            .sketches
            .get(sketch_id)
            .map_err(|cause| format!("bend part sketch {sketch_id:?}: {cause}"))?;
        if let SketchPlacement::Face(face_ref) = placed.placement() {
            let plane = resolve_body_face(&self.bodies, &self.body_lineage, backend, &face_ref)
                .map_err(|cause| cause.to_string())?;
            self.datums.insert_sketch_face(&face_ref, plane);
        }
        let resolved = snapshot
            .require_converged_sketch_with_datums(sketch_id, &self.datums)
            .map_err(|cause| format!("bend part sketch {sketch_id:?}: {cause}"))?;
        let geometry = resolved.sketch.geometry();
        let line = geometry
            .line(entity)
            .map_err(|cause| format!("bend part line {entity:?}: {cause}"))?;
        let p0 = geometry
            .point(line.endpoints[0])
            .map_err(|cause| cause.to_string())?;
        let p1 = geometry
            .point(line.endpoints[1])
            .map_err(|cause| cause.to_string())?;
        let start = resolved
            .plane
            .to_model(p0.position)
            .map_err(|cause| cause.to_string())?;
        let end = resolved
            .plane
            .to_model(p1.position)
            .map_err(|cause| cause.to_string())?;
        Ok((start, end, resolved.plane.normal()))
    }
}
