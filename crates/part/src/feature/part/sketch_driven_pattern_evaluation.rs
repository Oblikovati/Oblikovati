// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Pattern Sketch Driven Pattern features against resolved sketch points (#3918).
use super::{PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure};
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

type SketchPatternFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;

fn unsupported_pattern_source_err(id: FeatureId, kind: &str) -> SketchPatternFailure {
    PartFeatureFailure::Unsupported(format!(
        "sketch driven pattern source {id:?} ({kind}): expected an emboss or extrusion"
    ))
}

fn first_pattern_source(sources: &[FeatureId]) -> Result<FeatureId, SketchPatternFailure> {
    sources.first().copied().ok_or_else(|| {
        PartFeatureFailure::Unsupported(
            "sketch driven pattern: expected at least one source feature".into(),
        )
    })
}

fn build_sketch_driven_input<'a>(
    recipe: &crate::feature::sketch_driven_pattern::SketchDrivenPatternRecipe,
    points: Vec<[f64; 3]>,
    base_point: Option<[f64; 3]>,
    target: ResolvedSketchDrivenPatternKind<'a>,
) -> ResolvedSketchDrivenPattern<'a> {
    ResolvedSketchDrivenPattern {
        points,
        base_point,
        orientation: recipe.orientation,
        compute_method: recipe.compute_method,
        target,
    }
}

fn resolve_pattern_base_point(
    backend: &crate::kernel::PartKernelEvaluator<'_>,
    body: &crate::kernel::NamedSolid,
    base: &Option<SketchDrivenPatternBasePoint>,
) -> Result<Option<[f64; 3]>, SketchPatternFailure> {
    match base {
        Some(SketchDrivenPatternBasePoint::Vertex(key)) => backend
            .resolve_topology_point(body, key)
            .map(Some)
            .map_err(PartFeatureFailure::BodyReference),
        Some(SketchDrivenPatternBasePoint::Coordinates(coords)) => Ok(Some(*coords)),
        None => Ok(None),
    }
}

fn validate_pattern_reference_face(
    backend: &crate::kernel::PartKernelEvaluator<'_>,
    body: &crate::kernel::NamedSolid,
    recipe: &crate::feature::sketch_driven_pattern::SketchDrivenPatternRecipe,
) -> Result<(), SketchPatternFailure> {
    if recipe.orientation != SketchDrivenPatternOrientation::ReferenceFace {
        return Ok(());
    }
    let face_key = recipe.reference_face.as_deref().ok_or_else(|| {
        PartFeatureFailure::BodyReference(
            "sketch driven pattern reference orientation: expected a reference face".into(),
        )
    })?;
    backend
        .resolve_planar_face(body, face_key)
        .map(|_| ())
        .map_err(PartFeatureFailure::BodyReference)
}

fn verify_pattern_targets(
    backend: &crate::kernel::PartKernelEvaluator<'_>,
    result: &crate::kernel::NamedSolid,
    keys: &[&[u8]],
) -> Result<(), SketchPatternFailure> {
    for key in keys {
        backend
            .verify_body_reference(result, key)
            .map_err(PartFeatureFailure::BodyReference)?;
    }
    Ok(())
}

fn resolve_plane_point(
    geometry: &crate::sketch::Sketch2D,
    frame: &crate::sketch::SketchPlaneRecipe,
    entity_id: crate::sketch::SketchEntityId,
) -> Result<[f64; 3], SketchPatternFailure> {
    let [u, v] = geometry
        .point(entity_id)
        .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?
        .position;
    Ok([
        frame.origin[0] + u * frame.x_axis[0] + v * frame.y_axis[0],
        frame.origin[1] + u * frame.x_axis[1] + v * frame.y_axis[1],
        frame.origin[2] + u * frame.x_axis[2] + v * frame.y_axis[2],
    ])
}

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_sketch_driven_pattern(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchDrivenPatternDefinition,
    ) -> Result<(), SketchPatternFailure> {
        let recipe = definition.recipe();
        let points = self.resolve_pattern_sketch_points(snapshot, definition)?;
        let (slot, keys, target) =
            self.resolve_sketch_driven_target(snapshot, backend, &recipe.sources)?;
        let body = self.require_body(slot, "sketch driven pattern target slot")?;
        let base = resolve_pattern_base_point(backend, body, &recipe.base_point)?;
        validate_pattern_reference_face(backend, body, recipe)?;
        let motions = motions_from(base, &points);
        let input = build_sketch_driven_input(recipe, points, base, target);
        let res = backend.evaluate_sketch_driven_pattern(feature, body, input)?;
        self.commit_sketch_pattern(backend, (slot, feature), recipe, &keys, (motions, res))
    }

    fn commit_sketch_pattern(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        (slot, feature): (super::body_lineage::BodySlot, FeatureId),
        recipe: &crate::feature::sketch_driven_pattern::SketchDrivenPatternRecipe,
        keys: &[&[u8]],
        (motions, result): (
            Result<Vec<crate::feature::move_body::ResolvedBodyMotion>, String>,
            crate::kernel::NamedSolid,
        ),
    ) -> Result<(), SketchPatternFailure> {
        verify_pattern_targets(backend, &result, keys)?;
        self.trace_pattern(feature, &recipe.sources, motions);
        self.commit_replaced_body(slot, feature, result)
    }

    fn resolve_sketch_driven_target<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        sources: &[FeatureId],
    ) -> Result<ResolvedPrismPatternTarget<'a>, SketchPatternFailure> {
        let first_id = first_pattern_source(sources)?;
        let first = snapshot
            .work_geometry
            .get(first_id)
            .map_err(|c| PartFeatureFailure::Unsupported(c.to_string()))?;
        use PartFeatureDefinition as D;
        match first.definition() {
            D::SketchEmboss(e) => {
                self.resolve_sketch_driven_emboss(snapshot, backend, (first_id, sources.len()), e)
            }
            D::SketchPrism(_) => self.resolve_sketch_driven_prisms(snapshot, backend, sources),
            other => Err(unsupported_pattern_source_err(first_id, other.kind())),
        }
    }

    fn resolve_sketch_driven_emboss<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        (source, count): (FeatureId, usize),
        emboss: &'a crate::feature::sketch_emboss::SketchEmbossDefinition,
    ) -> Result<ResolvedPrismPatternTarget<'a>, SketchPatternFailure> {
        if count != 1 {
            return Err(single_emboss_err());
        }
        let (key, body_src) = emboss.target_body();
        let slot = self.resolve_slot(backend, body_src, key)?;
        let emboss = emboss
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(PartFeatureFailure::EmbossInput)?;
        let kind = ResolvedSketchDrivenPatternKind::Emboss { source, emboss };
        Ok((slot, vec![key], kind))
    }

    fn resolve_pattern_sketch_points(
        &self,
        snapshot: &DocumentSnapshot,
        definition: &SketchDrivenPatternDefinition,
    ) -> Result<Vec<[f64; 3]>, SketchPatternFailure> {
        let recipe = definition.recipe();
        let entry = snapshot
            .sketches
            .get(recipe.point_sketch)
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
        let plane = snapshot
            .resolve_sketch_plane_with_replay_datums(recipe.point_sketch, &self.datums)
            .map_err(|cause| PartFeatureFailure::Unsupported(cause.to_string()))?;
        let frame = plane.recipe();
        recipe
            .points
            .iter()
            .map(|&id| resolve_plane_point(entry.geometry(), &frame, id))
            .collect()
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

fn single_emboss_err() -> SketchPatternFailure {
    PartFeatureFailure::Unsupported(
        "sketch driven pattern emboss: expected a single source feature".into(),
    )
}
