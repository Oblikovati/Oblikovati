// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Mirror features (individual feature mirror and solid/surface mirror, #3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_lineage::BodySlot,
    body_resolution::{resolve_body_face, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::PatternPrismSource,
        mirror::{
            MirrorDefinition, MirrorMode, MirrorPlaneRef, ResolvedMirrorFeature,
            ResolvedMirrorFeatureKind, ResolvedMirrorPlane, ResolvedMirrorSolid,
        },
        work_geometry::DatumFaceResolver,
        work_plane::{WorkPlaneFaceReference, WorkPlaneResolver},
    },
    history::DocumentSnapshot,
};
use std::collections::BTreeSet;

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_mirror<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &MirrorDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let plane = self.resolve_mirror_plane(definition)?;
        match definition.mode() {
            MirrorMode::Features => {
                self.evaluate_mirror_features(snapshot, backend, feature, definition, plane)
            }
            MirrorMode::Solid => self.evaluate_mirror_solid(backend, feature, definition, plane),
        }
    }

    fn resolve_mirror_plane(
        &self,
        definition: &MirrorDefinition,
    ) -> Result<ResolvedMirrorPlane, PartFeatureFailure<Failure>> {
        let recipe = definition.recipe();
        match recipe.plane_ref {
            Some(MirrorPlaneRef::Origin(origin)) => Ok(ResolvedMirrorPlane {
                origin: [0.0; 3],
                normal: origin.normal(),
            }),
            Some(MirrorPlaneRef::WorkPlane(plane_id)) => {
                let frame = self
                    .datums
                    .plane(plane_id)
                    .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
                Ok(ResolvedMirrorPlane {
                    origin: frame.recipe().origin,
                    normal: frame.normal(),
                })
            }
            Some(MirrorPlaneRef::Custom { origin, normal }) => {
                Ok(ResolvedMirrorPlane { origin, normal })
            }
            None => Ok(ResolvedMirrorPlane {
                origin: recipe.origin,
                normal: recipe.normal,
            }),
        }
    }

    fn evaluate_mirror_solid<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let recipe = definition.recipe();
        let target_key = definition.target_body().ok_or_else(|| {
            PartFeatureFailure::BodyReference("solid mirror: expected a target solid body".into())
        })?;
        let body_source = definition.solid_body_source().ok_or_else(|| {
            PartFeatureFailure::BodyReference(
                "solid mirror: expected a target solid producer".into(),
            )
        })?;
        let target_slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            body_source,
            target_key,
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let target_body = self.bodies.get(&target_slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "solid mirror target slot {target_slot:?}: expected an active solid body"
            ))
        })?;
        let mut surface_bodies = Vec::with_capacity(recipe.included_surfaces.len());
        for &surface_id in &recipe.included_surfaces {
            let Some(surface_slot) = self.body_lineage.candidates(surface_id).next() else {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "solid mirror surface {surface_id:?}: expected an active surface body"
                )));
            };
            let surface_body = self.bodies.get(&surface_slot).ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "solid mirror surface slot {surface_slot:?}: expected an active surface body"
                ))
            })?;
            surface_bodies.push(surface_body);
        }
        let input = ResolvedMirrorSolid {
            plane,
            remove_original: recipe.remove_original,
            operation: recipe.solid_operation,
        };
        let mut results =
            backend.evaluate_mirror_solid(feature, target_body, &surface_bodies, input)?;
        if results.is_empty() {
            return Err(PartFeatureFailure::BodyReference(
                "solid mirror: expected at least one mirrored output body".into(),
            ));
        }
        if definition.replaces_target_body() {
            if results.len() == 1 {
                let result = results.remove(0);
                backend
                    .verify_body_reference(&result, target_key)
                    .map_err(PartFeatureFailure::BodyReference)?;
                self.body_lineage
                    .replace(target_slot, feature)
                    .map_err(PartFeatureFailure::BodyReference)?;
                self.bodies.remove(&target_slot);
                self.bodies.insert(feature.into(), result);
            } else {
                let slots: Vec<_> = (0..results.len())
                    .map(|index| BodySlot {
                        feature,
                        output: index as u32,
                    })
                    .collect();
                let slot_set: BTreeSet<_> = slots.iter().copied().collect();
                self.body_lineage
                    .replace_with_outputs(target_slot, feature, slot_set)
                    .map_err(PartFeatureFailure::BodyReference)?;
                self.bodies.remove(&target_slot);
                self.bodies.extend(slots.into_iter().zip(results));
            }
            return Ok(());
        }
        let slots: Vec<_> = (0..results.len())
            .map(|index| BodySlot {
                feature,
                output: index as u32,
            })
            .collect();
        let slot_set: BTreeSet<_> = slots.iter().copied().collect();
        self.body_lineage
            .register_outputs(feature, slot_set)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.extend(slots.into_iter().zip(results));
        Ok(())
    }

    fn evaluate_mirror_features<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let recipe = definition.recipe();
        let first_id = *recipe.sources.first().ok_or_else(|| {
            PartFeatureFailure::Unsupported("mirror: expected at least one source feature".into())
        })?;
        let first = snapshot
            .work_geometry
            .get(first_id)
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
        if matches!(first.definition(), PartFeatureDefinition::SketchPrism(_)) {
            return self.evaluate_mirror_prisms(snapshot, backend, feature, definition, plane);
        }
        if recipe.sources.len() != 1 {
            return Err(PartFeatureFailure::Unsupported(
                "mirror non-extrusion features: expected a single source feature".into(),
            ));
        }
        let (slot, target_key, kind) = match first.definition() {
            PartFeatureDefinition::SketchEmboss(emboss) => {
                let (key, source) = emboss.target_body();
                let slot =
                    resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
                        .map_err(PartFeatureFailure::BodyReference)?;
                let resolved = emboss
                    .resolve_for_replay(snapshot, &self.datums)
                    .map_err(PartFeatureFailure::EmbossInput)?;
                (
                    slot,
                    key,
                    ResolvedMirrorFeatureKind::Emboss {
                        source: first_id,
                        emboss: resolved,
                    },
                )
            }
            PartFeatureDefinition::Chamfer(chamfer) => {
                let key = chamfer.body();
                let slot = resolve_body_slot(
                    &self.bodies,
                    &self.body_lineage,
                    backend,
                    chamfer.body_source(),
                    key,
                )
                .map_err(PartFeatureFailure::BodyReference)?;
                let resolved = chamfer
                    .resolve(&snapshot.parameters)
                    .map_err(PartFeatureFailure::ChamferInput)?;
                (
                    slot,
                    key,
                    ResolvedMirrorFeatureKind::Chamfer {
                        source: first_id,
                        edges: chamfer.edges().to_vec(),
                        chamfer: resolved,
                    },
                )
            }
            PartFeatureDefinition::Fillet(fillet) => {
                let key = fillet.body();
                let slot = resolve_body_slot(
                    &self.bodies,
                    &self.body_lineage,
                    backend,
                    fillet.body_source(),
                    key,
                )
                .map_err(PartFeatureFailure::BodyReference)?;
                let resolved = fillet
                    .resolve(&snapshot.parameters)
                    .map_err(PartFeatureFailure::FilletInput)?;
                (
                    slot,
                    key,
                    ResolvedMirrorFeatureKind::Fillet {
                        source: first_id,
                        edges: fillet.edges().to_vec(),
                        fillet: resolved,
                    },
                )
            }
            other => {
                return Err(PartFeatureFailure::Unsupported(format!(
                    "mirror source {first_id:?} ({}): expected an extrusion, emboss, chamfer, or fillet",
                    other.kind()
                )));
            }
        };
        let input = ResolvedMirrorFeature {
            plane,
            compute_method: recipe.compute_method,
            target: kind,
        };
        let body = self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "mirror feature target slot {slot:?}: expected an active body"
            ))
        })?;
        let result = backend.evaluate_mirror_feature(feature, body, input)?;
        backend
            .verify_body_reference(&result, target_key)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.body_lineage
            .replace(slot, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&slot);
        self.bodies.insert(feature.into(), result);
        Ok(())
    }

    fn evaluate_mirror_prisms<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let recipe = definition.recipe();
        let mut slot = None;
        let mut sources = Vec::new();
        let mut target_keys = Vec::new();
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &|reference: &WorkPlaneFaceReference| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)
            },
        };
        for source in &recipe.sources {
            let authored = snapshot
                .work_geometry
                .get(*source)
                .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
            let PartFeatureDefinition::SketchPrism(prism) = authored.definition() else {
                return Err(PartFeatureFailure::Unsupported(format!(
                    "extrusion pattern source {source:?}: expected an extrusion"
                )));
            };
            let target = prism.boolean_target().ok_or_else(|| {
                PartFeatureFailure::Unsupported(format!(
                    "extrusion pattern source {source:?}: expected a Join or Cut extrusion"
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
                    "extrusion pattern source {source:?}: expected a healthy source on the common current body"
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
            PartFeatureFailure::BodyReference("mirror: expected a source body".into())
        })?;
        let occurrence = crate::feature::extrusion_pattern::ExtrusionPatternOccurrence {
            offset: [1, 0],
            motion: crate::feature::move_body::ResolvedBodyMotion::Reflection {
                origin: plane.origin,
                normal: plane.normal,
            },
        };
        let result = backend.evaluate_extrusion_pattern(
            feature,
            &self.bodies[&slot],
            &sources,
            &[occurrence],
        )?;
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
}
