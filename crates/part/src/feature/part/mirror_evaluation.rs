// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Mirror features (individual feature mirror and solid/surface mirror, #3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure,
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

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_mirror(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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
    ) -> Result<ResolvedMirrorPlane, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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

    fn evaluate_mirror_solid(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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
        if definition.replaces_target_body() && results.len() == 1 {
            let result = results.remove(0);
            return self.commit_mirror_feature_result(
                backend,
                feature,
                target_slot,
                &[target_key.to_vec()],
                result,
            );
        }
        let slots: Vec<_> = (0..results.len())
            .map(|index| BodySlot {
                feature,
                output: index as u32,
            })
            .collect();
        let slot_set: BTreeSet<_> = slots.iter().copied().collect();
        if definition.replaces_target_body() {
            self.body_lineage
                .replace_with_outputs(target_slot, feature, slot_set)
                .map_err(PartFeatureFailure::BodyReference)?;
            self.bodies.remove(&target_slot);
        } else {
            self.body_lineage
                .register_outputs(feature, slot_set)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.bodies.extend(slots.into_iter().zip(results));
        Ok(())
    }

    fn evaluate_mirror_features(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let recipe = definition.recipe();
        if recipe.sources.is_empty() {
            return Err(PartFeatureFailure::Unsupported(
                "mirror: expected at least one source feature".into(),
            ));
        }
        let all_prisms = recipe.sources.iter().all(|id| {
            snapshot
                .work_geometry
                .get(*id)
                .is_ok_and(|f| matches!(f.definition(), PartFeatureDefinition::SketchPrism(_)))
        });
        if all_prisms {
            return self.evaluate_mirror_prisms(snapshot, backend, feature, definition, plane);
        }
        let all_surfacing = recipe.sources.iter().all(|id| {
            snapshot
                .work_geometry
                .get(*id)
                .is_ok_and(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        });
        if all_surfacing {
            return self.evaluate_mirror_surfacing(backend, feature, definition, plane);
        }
        self.evaluate_mirror_mixed_features(snapshot, backend, feature, definition, plane)
    }

    fn evaluate_mirror_mixed_features(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let recipe = definition.recipe();
        let ordered = order_mirror_sources(snapshot, &recipe.sources);
        let occurrence = reflection_occurrence(plane);
        let mut slot: Option<BodySlot> = None;
        let mut target_keys: Vec<Vec<u8>> = Vec::new();
        let mut working: Option<crate::kernel::NamedSolid> = None;
        for source_id in ordered {
            let authored = snapshot
                .work_geometry
                .get(source_id)
                .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
            let (source_slot, key) =
                self.mirror_source_slot(backend, source_id, authored.definition())?;
            if slot.is_some_and(|existing| existing != source_slot) {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "mirror source {source_id:?}: expected all mirrored features on the same body"
                )));
            }
            slot = Some(source_slot);
            target_keys.push(key);
            let active_body = match working.as_ref() {
                Some(body) => body,
                None => self.bodies.get(&source_slot).ok_or_else(|| {
                    PartFeatureFailure::BodyReference(format!(
                        "mirror feature target slot {source_slot:?}: expected an active body"
                    ))
                })?,
            };
            let next = match authored.definition() {
                PartFeatureDefinition::SketchPrism(prism) => {
                    let source = self.resolve_mirror_prism_source(
                        snapshot,
                        backend,
                        source_id,
                        prism,
                        active_body,
                    )?;
                    backend.evaluate_extrusion_pattern(
                        feature,
                        active_body,
                        &[source],
                        &[occurrence],
                    )?
                }
                other => {
                    let kind = self.resolve_non_prism_mirror_kind(snapshot, source_id, other)?;
                    let input = ResolvedMirrorFeature {
                        plane,
                        compute_method: recipe.compute_method,
                        target: kind,
                    };
                    backend.evaluate_mirror_feature(feature, active_body, input)?
                }
            };
            working = Some(next);
        }
        let slot = slot.ok_or_else(|| {
            PartFeatureFailure::BodyReference("mirror: expected a source body".into())
        })?;
        let result = working.ok_or_else(|| {
            PartFeatureFailure::BodyReference("mirror: expected a mirrored result body".into())
        })?;
        self.commit_mirror_feature_result(backend, feature, slot, &target_keys, result)
    }

    fn commit_mirror_feature_result(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        slot: BodySlot,
        target_keys: &[Vec<u8>],
        result: crate::kernel::NamedSolid,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        for key in target_keys {
            backend
                .verify_body_reference(&result, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.commit_replaced_body(slot, feature, result)
    }

    fn mirror_source_slot(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        source_id: FeatureId,
        definition: &PartFeatureDefinition,
    ) -> Result<(BodySlot, Vec<u8>), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let (source_feature, key) = match definition {
            PartFeatureDefinition::SketchPrism(prism) => {
                let target = prism.boolean_target().ok_or_else(|| {
                    PartFeatureFailure::Unsupported(format!(
                        "mirror source {source_id:?}: expected a Join or Cut extrusion"
                    ))
                })?;
                (target.source(), target.key().to_vec())
            }
            PartFeatureDefinition::SketchEmboss(emboss) => {
                let (key, source) = emboss.target_body();
                (source, key.to_vec())
            }
            PartFeatureDefinition::Chamfer(chamfer) => {
                (chamfer.body_source(), chamfer.body().to_vec())
            }
            PartFeatureDefinition::Fillet(fillet) => (fillet.body_source(), fillet.body().to_vec()),
            PartFeatureDefinition::Draft(draft) => (draft.body_source(), draft.body().to_vec()),
            other => {
                return Err(PartFeatureFailure::Unsupported(format!(
                    "mirror source {source_id:?} ({}): expected an extrusion, draft, emboss, chamfer, or fillet",
                    other.kind()
                )));
            }
        };
        let slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            source_feature,
            &key,
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        Ok((slot, key))
    }

    fn resolve_non_prism_mirror_kind<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        source_id: FeatureId,
        definition: &'a PartFeatureDefinition,
    ) -> Result<ResolvedMirrorFeatureKind<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        match definition {
            PartFeatureDefinition::SketchEmboss(emboss) => {
                let resolved = emboss
                    .resolve_for_replay(snapshot, &self.datums)
                    .map_err(PartFeatureFailure::EmbossInput)?;
                Ok(ResolvedMirrorFeatureKind::Emboss {
                    source: source_id,
                    emboss: resolved,
                })
            }
            PartFeatureDefinition::Chamfer(chamfer) => {
                let resolved = chamfer
                    .resolve(&snapshot.parameters)
                    .map_err(PartFeatureFailure::ChamferInput)?;
                Ok(ResolvedMirrorFeatureKind::Chamfer {
                    source: source_id,
                    edges: chamfer.edges().to_vec(),
                    chamfer: resolved,
                })
            }
            PartFeatureDefinition::Fillet(fillet) => {
                let resolved = fillet
                    .resolve(&snapshot.parameters)
                    .map_err(PartFeatureFailure::FilletInput)?;
                Ok(ResolvedMirrorFeatureKind::Fillet {
                    source: source_id,
                    edges: fillet.edges().to_vec(),
                    fillet: resolved,
                })
            }
            PartFeatureDefinition::Draft(draft) => {
                let mut resolved = draft.resolve().map_err(PartFeatureFailure::DraftInput)?;
                if let Some(crate::feature::draft::DraftPartingTool::WorkPlane(plane_id)) =
                    resolved.parting_tool
                {
                    let frame = self.datums.plane(plane_id).map_err(|cause| {
                        PartFeatureFailure::DraftInput(format!(
                            "draft neutral work plane {plane_id:?}: {cause}"
                        ))
                    })?;
                    resolved.parting_work_plane = Some((frame.recipe().origin, frame.normal()));
                }
                Ok(ResolvedMirrorFeatureKind::Draft {
                    source: source_id,
                    draft: resolved,
                })
            }
            other => Err(PartFeatureFailure::Unsupported(format!(
                "mirror source {source_id:?} ({}): expected an extrusion, draft, emboss, chamfer, or fillet",
                other.kind()
            ))),
        }
    }

    fn resolve_mirror_prism_source<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        source_id: FeatureId,
        prism: &'a crate::feature::sketch_prism::SketchPrismDefinition,
        body: &crate::kernel::NamedSolid,
    ) -> Result<PatternPrismSource<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let target = prism.boolean_target().ok_or_else(|| {
            PartFeatureFailure::Unsupported(format!(
                "mirror source {source_id:?}: expected a Join or Cut extrusion"
            ))
        })?;
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &|reference: &WorkPlaneFaceReference| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)
            },
        };
        let input = prism
            .resolve_with_datums(snapshot, &self.datums, &resolver, |p, direction| {
                backend.prism_through_all_span(body, p, direction)
            })
            .map_err(PartFeatureFailure::Inputs)?;
        Ok(PatternPrismSource {
            source: source_id,
            prism: input,
            operation: target.operation(),
        })
    }

    fn evaluate_mirror_prisms(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MirrorDefinition,
        plane: ResolvedMirrorPlane,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let recipe = definition.recipe();
        let mut slot = None;
        let mut sources = Vec::new();
        let mut target_keys = Vec::new();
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
            let (current, key) =
                self.mirror_source_slot(backend, *source, authored.definition())?;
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
            sources.push(self.resolve_mirror_prism_source(
                snapshot,
                backend,
                *source,
                prism,
                &self.bodies[&current],
            )?);
            target_keys.push(key);
            slot = Some(current);
        }
        let slot = slot.ok_or_else(|| {
            PartFeatureFailure::BodyReference("mirror: expected a source body".into())
        })?;
        let occurrence = reflection_occurrence(plane);
        let result = backend.evaluate_extrusion_pattern(
            feature,
            &self.bodies[&slot],
            &sources,
            &[occurrence],
        )?;
        self.commit_mirror_feature_result(backend, feature, slot, &target_keys, result)
    }
}

fn order_mirror_sources(snapshot: &DocumentSnapshot, sources: &[FeatureId]) -> Vec<FeatureId> {
    let features = snapshot.work_geometry.features();
    let mut ordered: Vec<_> = sources
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            let pos = features
                .iter()
                .position(|f| f.id() == id)
                .unwrap_or(usize::MAX - sources.len() + i);
            (pos, id)
        })
        .collect();
    ordered.sort_by_key(|(pos, _)| *pos);
    ordered.into_iter().map(|(_, id)| id).collect()
}

fn reflection_occurrence(
    plane: ResolvedMirrorPlane,
) -> crate::feature::extrusion_pattern::ExtrusionPatternOccurrence {
    crate::feature::extrusion_pattern::ExtrusionPatternOccurrence {
        offset: [1, 0],
        motion: crate::feature::move_body::ResolvedBodyMotion::Reflection {
            origin: plane.origin,
            normal: plane.normal,
        },
    }
}
