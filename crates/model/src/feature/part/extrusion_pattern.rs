// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_resolution::{resolve_body_face, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        extrusion_pattern::{
            ExtrusionPatternOccurrence, PatternFeatureSource, PatternPrismSource,
            ResolvedPatternBoundary,
        },
        rectangular_pattern::{PatternTargetMode, RectangularPatternDefinition},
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

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_extrusion_pattern<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &PartFeatureDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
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
        let (slot, sources, target_keys) =
            self.resolve_pattern_sources(snapshot, backend, source_ids, solid_mode)?;
        let result = evaluate_pattern_backend(
            backend,
            feature,
            &self.bodies[&slot],
            &sources,
            &occurrences,
            boundary.as_ref(),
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

    fn resolve_pattern_sources<'a, B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &B,
        source_ids: &[FeatureId],
        solid_mode: bool,
    ) -> Result<ResolvedPatternSources<'a>, PartFeatureFailure<Failure>> {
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
                    let distance = chamfer
                        .resolved_distance(&snapshot.parameters)
                        .map_err(PartFeatureFailure::ChamferInput)?;
                    sources.push(PatternFeatureSource::Chamfer { source, distance });
                    target_keys.push(chamfer.body());
                }
                _ => {
                    if solid_mode {
                        self.require_source_owner(&mut slot, source)?;
                        sources.push(PatternFeatureSource::SolidBody { source });
                    } else {
                        return Err(PartFeatureFailure::Unsupported(format!(
                            "pattern source {source:?}: expected an extrusion, emboss, or chamfer"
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

    fn require_common_slot<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &self,
        backend: &B,
        slot: &mut Option<super::body_lineage::BodySlot>,
        source: FeatureId,
        target_source: FeatureId,
        target_key: &[u8],
    ) -> Result<super::body_lineage::BodySlot, PartFeatureFailure<Failure>> {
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

    fn require_source_owner(
        &self,
        slot: &mut Option<super::body_lineage::BodySlot>,
        source: FeatureId,
    ) -> Result<super::body_lineage::BodySlot, PartFeatureFailure<Failure>> {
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
                symmetric: false,
                flip_side_to_cut: false,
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
    })
}

fn evaluate_pattern_backend<B: PartFeatureEvaluator>(
    backend: &mut B,
    feature: FeatureId,
    body: &B::Body,
    sources: &[PatternFeatureSource<'_>],
    occurrences: &[ExtrusionPatternOccurrence],
    boundary: Option<&ResolvedPatternBoundary>,
) -> Result<B::Body, PartFeatureFailure<B::Failure>> {
    let all_prisms = sources
        .iter()
        .all(|source| matches!(source, PatternFeatureSource::Prism(_)));
    if all_prisms && boundary.is_none() {
        let prisms: Vec<_> = sources
            .iter()
            .filter_map(|source| match source {
                PatternFeatureSource::Prism(prism) => Some(PatternPrismSource {
                    source: prism.source,
                    prism: ResolvedSketchPrism {
                        sketch: ResolvedDocumentSketch {
                            sketch: prism.prism.sketch.sketch,
                            plane: prism.prism.sketch.plane,
                            verification: prism.prism.sketch.verification,
                        },
                        sweep_start: prism.prism.sweep_start,
                        selection: prism.prism.selection,
                        additional_outputs: prism.prism.additional_outputs,
                        displacement: prism.prism.displacement,
                        taper_radians: prism.prism.taper_radians,
                        symmetric: prism.prism.symmetric,
                        flip_side_to_cut: prism.prism.flip_side_to_cut,
                    },
                    operation: prism.operation,
                }),
                _ => None,
            })
            .collect();
        return backend.evaluate_extrusion_pattern(feature, body, &prisms, occurrences);
    }
    backend.evaluate_feature_pattern(feature, body, sources, occurrences, boundary)
}

pub(super) fn fallback_feature_pattern<B: PartFeatureEvaluator + ?Sized>(
    backend: &mut B,
    feature: FeatureId,
    body: &B::Body,
    sources: &[PatternFeatureSource<'_>],
    occurrences: &[ExtrusionPatternOccurrence],
    boundary: Option<&ResolvedPatternBoundary>,
) -> Result<B::Body, PartFeatureFailure<B::Failure>> {
    if boundary.is_some() {
        return Err(PartFeatureFailure::Unsupported(
            "rectangular pattern boundary: expected a certified boundary evaluator".into(),
        ));
    }
    let mut prisms = Vec::with_capacity(sources.len());
    for source in sources {
        let PatternFeatureSource::Prism(prism) = source else {
            return Err(PartFeatureFailure::Unsupported(
                "rectangular pattern: expected a generalized pattern evaluator".into(),
            ));
        };
        prisms.push(PatternPrismSource {
            source: prism.source,
            prism: ResolvedSketchPrism {
                sketch: ResolvedDocumentSketch {
                    sketch: prism.prism.sketch.sketch,
                    plane: prism.prism.sketch.plane,
                    verification: prism.prism.sketch.verification,
                },
                sweep_start: prism.prism.sweep_start,
                selection: prism.prism.selection,
                additional_outputs: prism.prism.additional_outputs,
                displacement: prism.prism.displacement,
                taper_radians: prism.prism.taper_radians,
                symmetric: prism.prism.symmetric,
                flip_side_to_cut: prism.prism.flip_side_to_cut,
            },
            operation: prism.operation,
        });
    }
    backend.evaluate_extrusion_pattern(feature, body, &prisms, occurrences)
}
