// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Circular Pattern features (extrusion and non-extrusion features, #3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure,
    body_lineage::BodySlot,
    body_resolution::{resolve_body_face, resolve_body_face_slot, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        circular_pattern::{
            CircularPatternAxisRef, CircularPatternComputeMethod, CircularPatternDefinition,
            CircularPatternExtents, CircularPatternInclusion, CircularPatternOrientation,
            CircularPatternPointRef, CircularPatternRecipe, ResolvedCircularAxis,
            ResolvedCircularPatternFeature,
        },
        extrusion_pattern::{
            ExtrusionPatternOccurrence, PatternPrismSource, ResolvedPatternBoundary,
        },
        rectangular_pattern::PatternBoundaryInclusion,
        work_geometry::DatumFaceResolver,
        work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
};

/// The plane of an emboss gives a point to follow the circle; the other sources have no such point.
fn require_base_point(
    orientation: CircularPatternOrientation,
    base_point: Option<[f64; 3]>,
) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
    match (orientation, base_point) {
        (CircularPatternOrientation::Fixed, None) => Err(PartFeatureFailure::Unsupported(
            "Edit circular pattern failed: Fixed orientation without a Base Point; expected a \
             selected Base Point for this source"
                .into(),
        )),
        _ => Ok(()),
    }
}

/// With a fixed orientation, an occurrence follows the circle of the base point and does not turn.
fn in_direction(
    orientation: CircularPatternOrientation,
    base_point: Option<[f64; 3]>,
    mut occurrences: Vec<ExtrusionPatternOccurrence>,
) -> Vec<ExtrusionPatternOccurrence> {
    if let (CircularPatternOrientation::Fixed, Some(base)) = (orientation, base_point) {
        for occurrence in &mut occurrences {
            occurrence.motion = occurrence.motion.without_turn(base);
        }
    }
    occurrences
}

/// The optimized method copies the result of the source on one face, and this kernel has no such
/// copy. Without a refusal the user would think that the pattern uses it.
fn require_available(
    method: CircularPatternComputeMethod,
) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
    match method {
        CircularPatternComputeMethod::Optimized => Err(PartFeatureFailure::Unsupported(
            "Edit circular pattern failed: the Optimized creation method is not available; \
             use Identical or Adjust"
                .into(),
        )),
        CircularPatternComputeMethod::Identical | CircularPatternComputeMethod::Adjust => Ok(()),
    }
}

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
        require_available(recipe.compute_method)?;
        let occurrences = self.occurrences_in_extents(backend, recipe, occurrences)?;
        let base_point = self.resolve_circular_point(recipe.base_point)?;
        let occurrences = in_direction(recipe.orientation, base_point, occurrences);
        self.trace_occurrences(backend, (feature, &recipe.sources), &occurrences, None);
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
            require_base_point(recipe.orientation, base_point)?;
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
            require_base_point(recipe.orientation, base_point)?;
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
        let (key, body_source, kind) =
            self.resolve_circular_target(snapshot, first_id, first.definition())?;
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, body_source, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        let input = ResolvedCircularPatternFeature {
            orientation: recipe.orientation,
            base_point,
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
            .verify_body_reference(&result, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(slot, feature, result)
    }

    /// Leave out the occurrences that are not inside the boundary face.
    fn occurrences_in_extents(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        recipe: &CircularPatternRecipe,
        occurrences: Vec<ExtrusionPatternOccurrence>,
    ) -> Result<Vec<ExtrusionPatternOccurrence>, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        let extents = recipe.extents.as_ref();
        let Some((extents, face)) =
            extents.and_then(|extents| Some((extents, extents.boundary_face.clone()?)))
        else {
            return Ok(occurrences);
        };
        let reference = WorkPlaneFaceReference::new(face.clone())
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
        let slot = resolve_body_face_slot(&self.bodies, &self.body_lineage, backend, &reference)
            .map_err(PartFeatureFailure::BodyReference)?;
        let base = self.resolve_circular_point(extents.occurrence_base)?;
        let boundary = circular_boundary(extents, face, base);
        let body = &self.bodies[&slot];
        backend
            .occurrences_inside(body, &recipe.sources, &boundary, &occurrences)
            .map_err(PartFeatureFailure::Unsupported)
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

fn circular_boundary(
    extents: &CircularPatternExtents,
    face: Vec<u8>,
    occurrence_base: Option<[f64; 3]>,
) -> ResolvedPatternBoundary {
    ResolvedPatternBoundary {
        face,
        offset_cm: extents.offset_cm,
        inclusion: match extents.inclusion {
            CircularPatternInclusion::Centroid => PatternBoundaryInclusion::Centroid,
            CircularPatternInclusion::Entire => PatternBoundaryInclusion::AllInside,
            CircularPatternInclusion::BasePoint => PatternBoundaryInclusion::OccurrenceBase,
        },
        occurrence_base,
        needs_contact: false,
        pattern: "circular",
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
