// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::{resolve_body_face, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::{
            ExtrusionPatternOccurrence, PatternFeatureSource, PatternPrismSource,
            ResolvedPatternBoundary,
        },
        rectangular_pattern::{
            PatternBoundaryInclusion, PatternTargetMode, RectangularPatternDefinition,
        },
        sketch_emboss::EmbossType,
        sketch_prism::{PrismBoolean, ResolvedSketchPrism},
        work_geometry::DatumFaceResolver,
        work_plane::WorkPlaneFaceReference,
    },
    history::{DocumentSnapshot, ResolvedDocumentSketch},
};

type ResolvedPatternSources<'a> = (
    super::body_lineage::BodySlot,
    Vec<PatternFeatureSource<'a>>,
    Vec<&'a [u8]>,
);

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_extrusion_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &PartFeatureDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let (source_ids, occurrences, rect_def) = match definition {
            PartFeatureDefinition::RectangularPattern(pattern) => (
                &pattern.recipe().sources,
                pattern.occurrences(),
                Some(pattern.as_ref()),
            ),
            PartFeatureDefinition::Mirror(mirror) => (
                &mirror.recipe().sources,
                Ok(vec![mirror.occurrence()]),
                None,
            ),
            PartFeatureDefinition::CircularPattern(pattern) => (
                &pattern.recipe().sources,
                pattern.occurrences(&snapshot.parameters),
                None,
            ),
            _ => {
                return Err(PartFeatureFailure::Unsupported(
                    "expected an extrusion pattern".into(),
                ));
            }
        };
        let occurrences = occurrences.map_err(PartFeatureFailure::Unsupported)?;
        let boundary = resolve_boundary(rect_def);
        let solid_mode = rect_def.is_some_and(|pattern| {
            pattern.recipe().options.pattern_mode == PatternTargetMode::Solid
        });
        if !solid_mode && has_multibody_prism_source(snapshot, source_ids) {
            return self.evaluate_multibody_prism_pattern(
                snapshot,
                backend,
                feature,
                source_ids,
                &occurrences,
                boundary.as_ref(),
            );
        }
        self.evaluate_tool_pattern_sources(
            snapshot,
            backend,
            super::pattern_tool_sources::ToolPatternEvalRequest {
                feature,
                source_ids,
                occurrences: &occurrences,
                boundary: boundary.as_ref(),
                solid_mode,
            },
        )
    }

    pub(super) fn resolve_pattern_sources<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        source_ids: &[FeatureId],
        solid_mode: bool,
    ) -> Result<ResolvedPatternSources<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let mut slot = None;
        let mut sources = Vec::new();
        let mut target_keys: Vec<&'a [u8]> = Vec::new();
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &|reference: &WorkPlaneFaceReference| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)
            },
        };
        for &source in source_ids {
            let authored = snapshot
                .work_geometry
                .get(source)
                .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
            match authored.definition() {
                PartFeatureDefinition::SketchPrism(prism) => {
                    if let Some(target) = prism.boolean_target() {
                        let current = self.require_common_slot(
                            backend,
                            &mut slot,
                            source,
                            target.source(),
                            target.key(),
                        )?;
                        let body = &self.bodies[&current];
                        let input = prism
                            .resolve_with_datums(
                                snapshot,
                                &self.datums,
                                &resolver,
                                |plane, direction| {
                                    backend.prism_through_all_span(body, plane, direction)
                                },
                            )
                            .map_err(PartFeatureFailure::Inputs)?;
                        sources.push(PatternFeatureSource::Prism(Box::new(PatternPrismSource {
                            source,
                            prism: input,
                            operation: target.operation(),
                        })));
                        target_keys.push(target.key());
                    } else if solid_mode {
                        let current = self.require_source_owner(&mut slot, source)?;
                        let _ = current;
                        sources.push(PatternFeatureSource::SolidBody { source });
                    } else {
                        return Err(PartFeatureFailure::Unsupported(format!(
                            "extrusion pattern source {source:?}: expected a Join or Cut extrusion"
                        )));
                    }
                }
                PartFeatureDefinition::SketchEmboss(emboss) => {
                    let (body_key, body_source) = emboss.target_body();
                    let current = self.require_common_slot(
                        backend,
                        &mut slot,
                        source,
                        body_source,
                        body_key,
                    )?;
                    let _ = current;
                    let resolved = emboss
                        .resolve_for_replay(snapshot, &self.datums)
                        .map_err(PartFeatureFailure::EmbossInput)?;
                    resolved
                        .require_one_profile()
                        .map_err(PartFeatureFailure::EmbossInput)?;
                    push_emboss_sources(source, &resolved, &mut sources);
                    target_keys.push(body_key);
                }
                PartFeatureDefinition::Chamfer(chamfer) => {
                    let current = self.require_common_slot(
                        backend,
                        &mut slot,
                        source,
                        chamfer.body_source(),
                        chamfer.body(),
                    )?;
                    let _ = current;
                    let resolved = chamfer
                        .resolve(&snapshot.parameters)
                        .map_err(PartFeatureFailure::ChamferInput)?;
                    super::circular_pattern_target::require_symmetric_chamfer(source, &resolved)?;
                    let distance = resolved.distance;
                    sources.push(PatternFeatureSource::Chamfer { source, distance });
                    target_keys.push(chamfer.body());
                }
                PartFeatureDefinition::SketchRevolve(_)
                | PartFeatureDefinition::SketchSweep(_)
                | PartFeatureDefinition::Mirror(_) => {
                    let mut acc = self.tool_slot_acc(
                        snapshot,
                        backend,
                        &mut slot,
                        &mut target_keys,
                        solid_mode,
                    );
                    self.resolve_non_prism_tool_source(
                        &mut acc,
                        source,
                        authored.definition(),
                        &mut sources,
                    )?;
                }
                _ => {
                    if solid_mode {
                        self.require_source_owner(&mut slot, source)?;
                        sources.push(PatternFeatureSource::SolidBody { source });
                    } else {
                        return Err(PartFeatureFailure::Unsupported(format!(
                            "pattern source {source:?}: expected an extrusion, revolve, sweep, mirror, emboss, or chamfer"
                        )));
                    }
                }
            }
        }
        let slot = slot.ok_or_else(|| {
            PartFeatureFailure::BodyReference("extrusion pattern: expected a source body".into())
        })?;
        Ok((slot, sources, target_keys))
    }

    pub(super) fn require_common_slot(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        slot: &mut Option<super::body_lineage::BodySlot>,
        source: FeatureId,
        target_source: FeatureId,
        target_key: &[u8],
    ) -> Result<super::body_lineage::BodySlot, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let current = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            target_source,
            target_key,
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        if slot.is_some_and(|other| current != other)
            || !self.body_lineage.candidates(source).any(|id| id == current)
        {
            return Err(PartFeatureFailure::BodyReference(format!(
                "extrusion pattern source {source:?}: expected a healthy source on the common current body"
            )));
        }
        *slot = Some(current);
        Ok(current)
    }

    pub(super) fn require_source_owner(
        &self,
        slot: &mut Option<super::body_lineage::BodySlot>,
        source: FeatureId,
    ) -> Result<super::body_lineage::BodySlot, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let owners: Vec<_> = self.body_lineage.candidates(source).collect();
        let [current] = owners.as_slice() else {
            return Err(PartFeatureFailure::BodyReference(format!(
                "pattern source {source:?}: expected one live solid body"
            )));
        };
        if slot.is_some_and(|other| *current != other) {
            return Err(PartFeatureFailure::BodyReference(format!(
                "pattern source {source:?}: expected a common target body"
            )));
        }
        *slot = Some(*current);
        Ok(*current)
    }

    pub(super) fn evaluate_multibody_prism_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        source_ids: &[FeatureId],
        occurrences: &[ExtrusionPatternOccurrence],
        boundary: Option<&ResolvedPatternBoundary>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slots = self.collect_multibody_pattern_slots(source_ids)?;
        let mut results = Vec::with_capacity(slots.len());
        for &slot in &slots {
            let sources =
                self.resolve_prism_sources_for_slot(snapshot, backend, source_ids, slot)?;
            let body = &self.bodies[&slot];
            let result =
                evaluate_pattern_backend(backend, feature, body, sources, occurrences, boundary)?;
            results.push(result);
        }
        if slots.len() == 1 {
            return self.commit_replaced_body(slots[0], feature, results.remove(0));
        }
        self.commit_replaced_many_bodies(feature, &slots, results)
    }

    fn collect_multibody_pattern_slots(
        &self,
        source_ids: &[FeatureId],
    ) -> Result<
        Vec<super::body_lineage::BodySlot>,
        PartFeatureFailure<crate::kernel::EvaluationFailure>,
    > {
        let mut slots = Vec::new();
        for &source in source_ids {
            for slot in self.body_lineage.candidates(source) {
                if !slots.contains(&slot) {
                    slots.push(slot);
                }
            }
        }
        if slots.is_empty() {
            return Err(PartFeatureFailure::BodyReference(
                "extrusion pattern: expected at least one live target body".into(),
            ));
        }
        Ok(slots)
    }

    fn resolve_prism_sources_for_slot<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        source_ids: &[FeatureId],
        slot: super::body_lineage::BodySlot,
    ) -> Result<Vec<PatternFeatureSource<'a>>, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &|reference: &WorkPlaneFaceReference| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)
            },
        };
        source_ids
            .iter()
            .map(|&source| {
                self.resolve_one_multibody_prism_source(
                    snapshot,
                    backend,
                    &resolver,
                    source,
                    &self.bodies[&slot],
                )
            })
            .collect()
    }

    fn resolve_one_multibody_prism_source<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        resolver: &impl crate::feature::work_plane::WorkPlaneResolver,
        source: FeatureId,
        body: &crate::kernel::NamedSolid,
    ) -> Result<PatternFeatureSource<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let (prism, operation) = lookup_multibody_prism_source(snapshot, source)?;
        let input = prism
            .resolve_with_datums(snapshot, &self.datums, resolver, |plane, direction| {
                backend.prism_through_all_span(body, plane, direction)
            })
            .map_err(PartFeatureFailure::Inputs)?;
        Ok(PatternFeatureSource::Prism(Box::new(PatternPrismSource {
            source,
            prism: input,
            operation,
        })))
    }
}

fn lookup_multibody_prism_source(
    snapshot: &DocumentSnapshot,
    source: FeatureId,
) -> Result<
    (
        &crate::feature::sketch_prism::SketchPrismDefinition,
        PrismBoolean,
    ),
    PartFeatureFailure<crate::kernel::EvaluationFailure>,
> {
    let authored = snapshot
        .work_geometry
        .get(source)
        .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
    let PartFeatureDefinition::SketchPrism(prism) = authored.definition() else {
        return Err(PartFeatureFailure::Unsupported(format!(
            "multibody pattern source {source:?}: expected a SketchPrism Boolean feature"
        )));
    };
    let op = prism.boolean_operation().ok_or_else(|| {
        PartFeatureFailure::Unsupported(format!(
            "multibody pattern source {source:?}: expected a Join or Cut extrusion"
        ))
    })?;
    Ok((prism, op))
}

pub(super) fn has_multibody_prism_source(
    snapshot: &DocumentSnapshot,
    source_ids: &[FeatureId],
) -> bool {
    source_ids.iter().any(|&id| {
        snapshot.work_geometry.get(id).ok().is_some_and(|feat| {
            matches!(
                feat.definition(),
                PartFeatureDefinition::SketchPrism(prism)
                    if prism.is_auto_boolean() || !prism.additional_boolean_targets().is_empty()
            )
        })
    })
}

fn push_emboss_sources<'a>(
    source: FeatureId,
    resolved: &crate::feature::sketch_emboss::ResolvedSketchEmboss<'a>,
    out: &mut Vec<PatternFeatureSource<'a>>,
) {
    let make = |signed_depth: f64, operation: PrismBoolean| {
        PatternFeatureSource::Prism(Box::new(PatternPrismSource {
            source,
            prism: ResolvedSketchPrism {
                sketch: ResolvedDocumentSketch {
                    sketch: resolved.sketch.sketch,
                    plane: resolved.sketch.plane,
                    verification: resolved.sketch.verification,
                },
                sweep_start: resolved.sketch.plane,
                selection: resolved.selection,
                additional_outputs: &[],
                displacement: [0.0, 0.0, signed_depth],
                taper_radians: resolved.taper,
                second_taper_radians: 0.0,
                neutral: None,
                flip_side_to_cut: false,
                thin_feature: None,
            },
            operation,
        }))
    };
    match resolved.emboss_type {
        EmbossType::EmbossFromFace => {
            let signed = if resolved.direction_reversed {
                -resolved.depth
            } else {
                resolved.depth
            };
            out.push(make(signed, PrismBoolean::Join));
        }
        EmbossType::EngraveFromFace => {
            let signed = if resolved.direction_reversed {
                resolved.depth
            } else {
                -resolved.depth
            };
            out.push(make(signed, PrismBoolean::Cut));
        }
        EmbossType::EmbossEngraveFromPlane => {
            out.push(make(resolved.depth, PrismBoolean::Join));
            out.push(make(-resolved.depth, PrismBoolean::Cut));
        }
    }
}

fn resolve_boundary(
    pattern: Option<&RectangularPatternDefinition>,
) -> Option<ResolvedPatternBoundary> {
    let boundary = pattern?.recipe().options.boundary.as_ref()?;
    Some(ResolvedPatternBoundary {
        face: boundary.face.clone(),
        offset_cm: boundary.offset_cm,
        inclusion: boundary.inclusion,
        occurrence_base: boundary.occurrence_base.map(|pt| pt.coordinates()),
        needs_contact: boundary.inclusion == PatternBoundaryInclusion::OccurrenceBase,
        pattern: "rectangular",
    })
}

pub(super) fn evaluate_pattern_backend(
    backend: &mut crate::kernel::PartKernelEvaluator<'_>,
    feature: FeatureId,
    body: &crate::kernel::NamedSolid,
    sources: Vec<PatternFeatureSource<'_>>,
    occurrences: &[ExtrusionPatternOccurrence],
    boundary: Option<&ResolvedPatternBoundary>,
) -> Result<crate::kernel::NamedSolid, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
    let all_prisms = sources
        .iter()
        .all(|source| matches!(source, PatternFeatureSource::Prism(_)));
    if all_prisms && boundary.is_none() {
        let prisms: Vec<_> = sources
            .into_iter()
            .filter_map(|source| match source {
                PatternFeatureSource::Prism(prism) => Some(*prism),
                _ => None,
            })
            .collect();
        return backend.evaluate_extrusion_pattern(feature, body, &prisms, occurrences);
    }
    backend.evaluate_feature_pattern(feature, body, sources, occurrences, boundary)
}
