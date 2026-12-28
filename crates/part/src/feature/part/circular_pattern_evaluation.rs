// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Circular Pattern features (extrusion and non-extrusion features, #3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    body_resolution::resolve_body_face_slot, pattern_tool_sources::ToolPatternEvalRequest,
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
        sketch_prism::{SketchPrismDefinition, SketchPrismTarget},
        work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type EvalFail = PartFeatureFailure<EvaluationFailure>;
type PatternPrismSources<'a> = (BodySlot, Vec<&'a [u8]>, Vec<PatternPrismSource<'a>>);
type AuthoredPartFeature = crate::feature::AuthoredFeature<PartFeatureDefinition>;
type CircularResolved = (Option<[f64; 3]>, Vec<ExtrusionPatternOccurrence>);

fn require_base_point(
    orientation: CircularPatternOrientation,
    base_point: Option<[f64; 3]>,
) -> Result<(), EvalFail> {
    match (orientation, base_point) {
        (CircularPatternOrientation::Fixed, None) => Err(PartFeatureFailure::Unsupported(
            "Edit circular pattern failed: Fixed orientation without a Base Point; expected a \
             selected Base Point for this source"
                .into(),
        )),
        _ => Ok(()),
    }
}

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

fn require_available(method: CircularPatternComputeMethod) -> Result<(), EvalFail> {
    match method {
        CircularPatternComputeMethod::Optimized => Err(PartFeatureFailure::Unsupported(
            "Edit circular pattern failed: the Optimized creation method is not available; \
             use Identical or Adjust"
                .into(),
        )),
        CircularPatternComputeMethod::Identical | CircularPatternComputeMethod::Adjust => Ok(()),
    }
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_circular_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &CircularPatternDefinition,
    ) -> Result<(), EvalFail> {
        let recipe = definition.recipe();
        require_available(recipe.compute_method)?;
        let (base, occ) = self.resolve_circular_occurrences(snapshot, backend, definition)?;
        self.trace_occurrences(backend, (feature, &recipe.sources), &occ, None);
        self.dispatch_circular_pattern((snapshot, backend), feature, definition, (base, occ))
    }

    fn resolve_circular_occurrences(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        definition: &CircularPatternDefinition,
    ) -> Result<CircularResolved, EvalFail> {
        let axis = self.resolve_circular_axis(definition)?;
        let raw = definition
            .occurrences_on_axis(&snapshot.parameters, axis)
            .map_err(PartFeatureFailure::Unsupported)?;
        let recipe = definition.recipe();
        let in_extents = self.occurrences_in_extents(backend, recipe, raw)?;
        let base = self.resolve_circular_point(recipe.base_point)?;
        Ok((base, in_direction(recipe.orientation, base, in_extents)))
    }

    fn dispatch_circular_pattern(
        &mut self,
        (s, b): (&DocumentSnapshot, &mut PartKernelEvaluator<'_>),
        f: FeatureId,
        def: &CircularPatternDefinition,
        (base, occ): CircularResolved,
    ) -> Result<(), EvalFail> {
        use CircularSourceGroup as G;
        let (r, srcs) = (def.recipe(), &def.recipe().sources);
        let group = classify_circular_sources(s, srcs);
        if !matches!(group, G::Single) {
            require_base_point(r.orientation, base)?;
        }
        match group {
            G::Prisms => self.evaluate_circular_prisms(s, b, f, srcs, &occ),
            G::Single => self.evaluate_circular_single(s, b, f, r, (base, occ)),
            G::Tools => self.evaluate_circular_tools(s, b, f, srcs, &occ, false),
            G::SolidBodies => self.evaluate_circular_tools(s, b, f, srcs, &occ, true),
        }
    }

    fn evaluate_circular_tools(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        source_ids: &[FeatureId],
        occurrences: &[ExtrusionPatternOccurrence],
        solid_mode: bool,
    ) -> Result<(), EvalFail> {
        let req = ToolPatternEvalRequest {
            feature,
            source_ids,
            occurrences,
            boundary: None,
            solid_mode,
        };
        self.evaluate_tool_pattern_sources(snapshot, backend, req)
    }

    fn evaluate_circular_single(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        recipe: &CircularPatternRecipe,
        (base_point, occurrences): CircularResolved,
    ) -> Result<(), EvalFail> {
        let (id, first) = require_single_circular_source(snapshot, &recipe.sources)?;
        let (key, src, target) = self.resolve_circular_target(snapshot, id, first.definition())?;
        let slot = self.resolve_slot(backend, src, key)?;
        let body = self.require_body(slot, "circular pattern target slot")?;
        let input = build_circular_input(recipe.orientation, base_point, occurrences, target);
        let result = backend.evaluate_circular_pattern_feature(feature, body, input)?;
        self.verify_and_commit_replaced(backend, slot, feature, key, result)
    }

    fn occurrences_in_extents(
        &self,
        backend: &PartKernelEvaluator<'_>,
        recipe: &CircularPatternRecipe,
        occurrences: Vec<ExtrusionPatternOccurrence>,
    ) -> Result<Vec<ExtrusionPatternOccurrence>, EvalFail> {
        let Some((extents, face)) = extents_boundary_face(recipe) else {
            return Ok(occurrences);
        };
        let slot = self.resolve_extents_face_slot(backend, &face)?;
        let base = self.resolve_circular_point(extents.occurrence_base)?;
        let boundary = circular_boundary(extents, face, base);
        let body = &self.bodies[&slot];
        backend
            .occurrences_inside(body, &recipe.sources, &boundary, &occurrences)
            .map_err(PartFeatureFailure::Unsupported)
    }

    fn resolve_extents_face_slot(
        &self,
        backend: &PartKernelEvaluator<'_>,
        face: &[u8],
    ) -> Result<BodySlot, EvalFail> {
        let r = WorkPlaneFaceReference::new(face.to_vec()).map_err(unsupported_err)?;
        resolve_body_face_slot(&self.bodies, &self.body_lineage, backend, &r)
            .map_err(PartFeatureFailure::BodyReference)
    }

    fn resolve_circular_axis(
        &self,
        definition: &CircularPatternDefinition,
    ) -> Result<ResolvedCircularAxis, EvalFail> {
        let recipe = definition.recipe();
        match recipe.axis_ref {
            Some(CircularPatternAxisRef::Origin(o)) => Ok(ResolvedCircularAxis {
                origin: [0.0; 3],
                direction: o.direction(),
            }),
            Some(CircularPatternAxisRef::WorkAxis(id)) => self.resolve_circular_work_axis(id),
            Some(CircularPatternAxisRef::Custom { origin, direction }) => {
                Ok(ResolvedCircularAxis { origin, direction })
            }
            None => Ok(ResolvedCircularAxis {
                origin: recipe.origin,
                direction: recipe.direction,
            }),
        }
    }

    fn resolve_circular_work_axis(&self, id: FeatureId) -> Result<ResolvedCircularAxis, EvalFail> {
        let axis = self
            .datums
            .axis(id)
            .map_err(|c| PartFeatureFailure::Unsupported(c.to_string()))?;
        Ok(ResolvedCircularAxis {
            origin: axis.origin(),
            direction: axis.direction(),
        })
    }

    fn resolve_circular_point(
        &self,
        point: Option<CircularPatternPointRef>,
    ) -> Result<Option<[f64; 3]>, EvalFail> {
        match point {
            None => Ok(None),
            Some(CircularPatternPointRef::OriginCenter) => Ok(Some([0.0, 0.0, 0.0])),
            Some(CircularPatternPointRef::WorkPoint(id)) => self
                .datums
                .point(id)
                .map(Some)
                .map_err(|c| PartFeatureFailure::Unsupported(c.to_string())),
            Some(CircularPatternPointRef::Custom(coords)) => Ok(Some(coords)),
        }
    }

    fn evaluate_circular_prisms(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        sources: &[FeatureId],
        occ: &[ExtrusionPatternOccurrence],
    ) -> Result<(), EvalFail> {
        let labels = ("extrusion pattern", "circular pattern");
        let (slot, keys, prisms) =
            self.resolve_pattern_prism_sources(snapshot, backend, sources, labels.0, labels.1)?;
        let mut res =
            backend.evaluate_extrusion_pattern_multi(feature, &self.bodies[&slot], &prisms, occ)?;
        if res.len() > 1 {
            return self.commit_split_replaced_body(slot, feature, res);
        }
        let one = res.remove(0);
        verify_body_keys(backend, &one, &keys)?;
        self.commit_replaced_body(slot, feature, one)
    }

    pub(super) fn resolve_pattern_prism_sources<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        source_ids: &[FeatureId],
        source_label: &str,
        pattern_label: &str,
    ) -> Result<PatternPrismSources<'a>, EvalFail> {
        let (mut slot, mut keys, mut sources) = (None, Vec::new(), Vec::new());
        for &src in source_ids {
            let (k, item) =
                self.resolve_one_prism_src(snapshot, backend, &mut slot, src, source_label)?;
            keys.push(k);
            sources.push(item);
        }
        let slot = slot.ok_or_else(|| missing_pattern_body(pattern_label))?;
        Ok((slot, keys, sources))
    }

    fn resolve_one_prism_src<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        slot: &mut Option<BodySlot>,
        source: FeatureId,
        label: &str,
    ) -> Result<(&'a [u8], PatternPrismSource<'a>), EvalFail> {
        let (prism, target) = lookup_pattern_prism(snapshot, source, label)?;
        let cur = self.require_common_slot(backend, slot, source, target.source(), target.key())?;
        let input =
            self.resolve_prism_for_pattern_body(snapshot, backend, prism, &self.bodies[&cur])?;
        let item = PatternPrismSource {
            source,
            prism: input,
            operation: target.operation(),
        };
        Ok((target.key(), item))
    }
}

enum CircularSourceGroup {
    SolidBodies,
    Prisms,
    Tools,
    Single,
}

fn is_standalone_solid_source(def: &PartFeatureDefinition) -> bool {
    use PartFeatureDefinition as D;
    match def {
        D::SketchPrism(p) => p.boolean_target().is_none() && !p.is_auto_boolean(),
        D::SketchRevolve(r) => r.boolean_target().is_none(),
        D::SketchSweep(s) => s.boolean_target().is_none(),
        D::Mirror(m) => m.mode() == crate::feature::mirror::MirrorMode::Solid,
        _ => false,
    }
}

fn classify_circular_sources(
    snapshot: &DocumentSnapshot,
    sources: &[FeatureId],
) -> CircularSourceGroup {
    if all_sources_match(snapshot, sources, is_standalone_solid_source) {
        CircularSourceGroup::SolidBodies
    } else if all_sources_match(snapshot, sources, |d| {
        matches!(d, PartFeatureDefinition::SketchPrism(_))
    }) {
        CircularSourceGroup::Prisms
    } else if all_sources_match(
        snapshot,
        sources,
        super::pattern_tool_sources::is_tool_pattern_source,
    ) {
        CircularSourceGroup::Tools
    } else {
        CircularSourceGroup::Single
    }
}

fn missing_pattern_body(label: &str) -> EvalFail {
    PartFeatureFailure::BodyReference(format!("{label}: expected a source body"))
}

fn extents_boundary_face(
    recipe: &CircularPatternRecipe,
) -> Option<(&CircularPatternExtents, Vec<u8>)> {
    recipe
        .extents
        .as_ref()
        .and_then(|e| Some((e, e.boundary_face.clone()?)))
}

fn verify_body_keys(
    backend: &PartKernelEvaluator<'_>,
    result: &NamedSolid,
    keys: &[&[u8]],
) -> Result<(), EvalFail> {
    for key in keys {
        backend
            .verify_body_reference(result, key)
            .map_err(PartFeatureFailure::BodyReference)?;
    }
    Ok(())
}

fn require_single_circular_source<'a>(
    snapshot: &'a DocumentSnapshot,
    sources: &[FeatureId],
) -> Result<(FeatureId, &'a AuthoredPartFeature), EvalFail> {
    let first_id = *sources.first().ok_or_else(|| {
        PartFeatureFailure::Unsupported(
            "circular pattern: expected at least one source feature".into(),
        )
    })?;
    if sources.len() != 1 {
        return Err(PartFeatureFailure::Unsupported(
            "circular pattern non-extrusion features: expected a single source feature".into(),
        ));
    }
    let first = snapshot
        .work_geometry
        .get(first_id)
        .map_err(unsupported_err)?;
    Ok((first_id, first))
}

fn lookup_pattern_prism<'a>(
    snapshot: &'a DocumentSnapshot,
    source: FeatureId,
    label: &str,
) -> Result<(&'a SketchPrismDefinition, &'a SketchPrismTarget), EvalFail> {
    let authored = snapshot
        .work_geometry
        .get(source)
        .map_err(unsupported_err)?;
    let PartFeatureDefinition::SketchPrism(prism) = authored.definition() else {
        let msg = format!("{label} source {source:?}: expected an extrusion");
        return Err(PartFeatureFailure::Unsupported(msg));
    };
    let target = prism.boolean_target().ok_or_else(|| {
        let msg = format!("{label} source {source:?}: expected a Join or Cut extrusion");
        PartFeatureFailure::Unsupported(msg)
    })?;
    Ok((prism, target))
}

fn unsupported_err(cause: impl std::fmt::Display) -> EvalFail {
    PartFeatureFailure::Unsupported(cause.to_string())
}

fn build_circular_input<'a>(
    orientation: CircularPatternOrientation,
    base_point: Option<[f64; 3]>,
    occurrences: Vec<ExtrusionPatternOccurrence>,
    target: crate::feature::circular_pattern::ResolvedCircularPatternFeatureKind<'a>,
) -> ResolvedCircularPatternFeature<'a> {
    ResolvedCircularPatternFeature {
        orientation,
        base_point,
        occurrences,
        target,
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
