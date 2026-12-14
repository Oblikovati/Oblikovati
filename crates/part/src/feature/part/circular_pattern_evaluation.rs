// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Circular Pattern features (extrusion and non-extrusion features, #3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure,
    body_lineage::BodySlot,
    body_resolution::{resolve_body_face, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternAxisRef, CircularPatternDefinition, CircularPatternPointRef,
            ResolvedCircularAxis, ResolvedCircularPatternFeature,
            ResolvedCircularPatternFeatureKind,
        },
        extrusion_pattern::{ExtrusionPatternOccurrence, PatternPrismSource},
        work_geometry::DatumFaceResolver,
        work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
};

type PatternPrismSources<'a> = (BodySlot, Vec<&'a [u8]>, Vec<PatternPrismSource<'a>>);

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_circular_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &CircularPatternDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let axis = self.resolve_circular_axis(definition)?;
        let occurrences = definition
            .occurrences_on_axis(&snapshot.parameters, axis)
            .map_err(PartFeatureFailure::Unsupported)?;
        let recipe = definition.recipe();
        let first_id = *recipe.sources.first().ok_or_else(|| {
            PartFeatureFailure::Unsupported(
                "circular pattern: expected at least one source feature".into(),
            )
        })?;
        let first = snapshot
            .work_geometry
            .get(first_id)
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
        if all_sources_match(snapshot, &recipe.sources, |d| {
            matches!(d, PartFeatureDefinition::SketchPrism(_))
        }) {
            return self.evaluate_circular_prisms(
                snapshot,
                backend,
                feature,
                definition,
                &occurrences,
            );
        }
        if all_sources_match(
            snapshot,
            &recipe.sources,
            super::pattern_tool_sources::is_tool_pattern_source,
        ) {
            return self.evaluate_tool_pattern_sources(
                snapshot,
                backend,
                super::pattern_tool_sources::ToolPatternEvalRequest {
                    feature,
                    source_ids: &recipe.sources,
                    occurrences: &occurrences,
                    boundary: None,
                    solid_mode: false,
                },
            );
        }
        if recipe.sources.len() != 1 {
            return Err(PartFeatureFailure::Unsupported(
                "circular pattern non-extrusion features: expected a single source feature".into(),
            ));
        }
        let base_point = self.resolve_circular_point(recipe.base_point)?;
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
                    ResolvedCircularPatternFeatureKind::Emboss {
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
                    ResolvedCircularPatternFeatureKind::Chamfer {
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
                    ResolvedCircularPatternFeatureKind::Fillet {
                        source: first_id,
                        edges: fillet.edges().to_vec(),
                        fillet: resolved,
                    },
                )
            }
            other => {
                return Err(PartFeatureFailure::Unsupported(format!(
                    "circular pattern source {first_id:?} ({}): expected an extrusion, emboss, chamfer, or fillet",
                    other.kind()
                )));
            }
        };
        let input = ResolvedCircularPatternFeature {
            axis,
            orientation: recipe.orientation,
            base_point,
            compute_method: recipe.compute_method,
            occurrences,
            target: kind,
        };
        let body = self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "circular pattern target slot {slot:?}: expected an active body"
            ))
        })?;
        let result = backend.evaluate_circular_pattern_feature(feature, body, input)?;
        backend
            .verify_body_reference(&result, target_key)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(slot, feature, result)
    }

    fn resolve_circular_axis(
        &self,
        definition: &CircularPatternDefinition,
    ) -> Result<ResolvedCircularAxis, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let recipe = definition.recipe();
        match recipe.axis_ref {
            Some(CircularPatternAxisRef::Origin(origin)) => Ok(ResolvedCircularAxis {
                origin: [0.0; 3],
                direction: origin.direction(),
            }),
            Some(CircularPatternAxisRef::WorkAxis(axis_id)) => {
                let axis = self
                    .datums
                    .axis(axis_id)
                    .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
                Ok(ResolvedCircularAxis {
                    origin: axis.origin(),
                    direction: axis.direction(),
                })
            }
            Some(CircularPatternAxisRef::Custom { origin, direction }) => {
                Ok(ResolvedCircularAxis { origin, direction })
            }
            None => Ok(ResolvedCircularAxis {
                origin: recipe.origin,
                direction: recipe.direction,
            }),
        }
    }

    fn resolve_circular_point(
        &self,
        point: Option<CircularPatternPointRef>,
    ) -> Result<Option<[f64; 3]>, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        match point {
            None => Ok(None),
            Some(CircularPatternPointRef::OriginCenter) => Ok(Some([0.0, 0.0, 0.0])),
            Some(CircularPatternPointRef::WorkPoint(point_id)) => self
                .datums
                .point(point_id)
                .map(Some)
                .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string())),
            Some(CircularPatternPointRef::Custom(coords)) => Ok(Some(coords)),
        }
    }

    fn evaluate_circular_prisms(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &CircularPatternDefinition,
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let recipe = definition.recipe();
        let (slot, target_keys, sources) = self.resolve_pattern_prism_sources(
            snapshot,
            backend,
            &recipe.sources,
            "extrusion pattern",
            "circular pattern",
        )?;
        let result = backend.evaluate_extrusion_pattern(
            feature,
            &self.bodies[&slot],
            &sources,
            occurrences,
        )?;
        for key in target_keys {
            backend
                .verify_body_reference(&result, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.commit_replaced_body(slot, feature, result)
    }

    pub(super) fn resolve_pattern_prism_sources<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        source_ids: &[FeatureId],
        source_label: &str,
        pattern_label: &str,
    ) -> Result<PatternPrismSources<'a>, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let mut slot: Option<BodySlot> = None;
        let mut target_keys = Vec::with_capacity(source_ids.len());
        let mut sources = Vec::with_capacity(source_ids.len());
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
                    "{source_label} source {source:?}: expected an extrusion"
                )));
            };
            let target = prism.boolean_target().ok_or_else(|| {
                PartFeatureFailure::Unsupported(format!(
                    "{source_label} source {source:?}: expected a Join or Cut extrusion"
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
                    "{source_label} source {source:?}: expected a healthy source on the common current body"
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
            PartFeatureFailure::BodyReference(format!("{pattern_label}: expected a source body"))
        })?;
        Ok((slot, target_keys, sources))
    }
}

fn all_sources_match(
    snapshot: &DocumentSnapshot,
    sources: &[FeatureId],
    predicate: fn(&PartFeatureDefinition) -> bool,
) -> bool {
    !sources.is_empty()
        && sources.iter().all(|id| {
            snapshot
                .work_geometry
                .get(*id)
                .is_ok_and(|f| predicate(f.definition()))
        })
}
