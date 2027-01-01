// SPDX-License-Identifier: GPL-2.0-only
//! Source slot and feature-kind resolution for Part Pattern Mirror (#3918).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
};
use crate::{
    feature::{
        FeatureId,
        draft::DraftDefinition,
        extrusion_pattern::PatternPrismSource,
        mirror::{MirrorMode, ResolvedMirrorFeatureKind},
        sketch_prism::SketchPrismDefinition,
        work_plane::WorkPlaneResolver,
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type EvalFail = PartFeatureFailure<EvaluationFailure>;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn mirror_source_slot(
        &self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        source_id: FeatureId,
        definition: &PartFeatureDefinition,
    ) -> Result<(BodySlot, Vec<u8>), EvalFail> {
        let (source_feature, key) = mirror_target_body_ref(snapshot, source_id, definition)?;
        let slot = self.resolve_slot(backend, source_feature, &key)?;
        Ok((slot, key))
    }

    pub(super) fn resolve_non_prism_mirror_kind<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        source_id: FeatureId,
        definition: &'a PartFeatureDefinition,
    ) -> Result<ResolvedMirrorFeatureKind<'a>, EvalFail> {
        use PartFeatureDefinition as D;
        match definition {
            D::SketchEmboss(e) => self.resolve_mirror_emboss_kind(snapshot, source_id, e),
            D::Chamfer(c) => resolve_mirror_chamfer_kind(snapshot, source_id, c),
            D::Fillet(f) => resolve_mirror_fillet_kind(snapshot, source_id, f),
            D::Draft(d) => self.resolve_mirror_draft_kind(source_id, d),
            D::Hole(h) => self.resolve_mirror_hole_kind(snapshot, h),
            other => Err(PartFeatureFailure::Unsupported(format!(
                "mirror source {source_id:?} ({}): expected an extrusion, draft, emboss, chamfer, fillet, or hole",
                other.kind()
            ))),
        }
    }

    fn resolve_mirror_emboss_kind<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        source: FeatureId,
        emboss: &'a crate::feature::sketch_emboss::SketchEmbossDefinition,
    ) -> Result<ResolvedMirrorFeatureKind<'a>, EvalFail> {
        let emboss = emboss
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(PartFeatureFailure::EmbossInput)?;
        Ok(ResolvedMirrorFeatureKind::Emboss { source, emboss })
    }

    fn resolve_mirror_draft_kind<'a>(
        &self,
        source: FeatureId,
        draft: &'a DraftDefinition,
    ) -> Result<ResolvedMirrorFeatureKind<'a>, EvalFail> {
        let mut resolved = draft.resolve().map_err(PartFeatureFailure::DraftInput)?;
        if let Some(crate::feature::draft::DraftPartingTool::WorkPlane(id)) = resolved.parting_tool
        {
            let frame = self.datums.plane(id).map_err(|cause| {
                PartFeatureFailure::DraftInput(format!("draft neutral work plane {id:?}: {cause}"))
            })?;
            resolved.parting_work_plane = Some((frame.recipe().origin, frame.normal()));
        }
        Ok(ResolvedMirrorFeatureKind::Draft {
            source,
            draft: resolved,
        })
    }

    fn resolve_mirror_hole_kind<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        hole: &'a crate::feature::hole::HoleDefinition,
    ) -> Result<ResolvedMirrorFeatureKind<'a>, EvalFail> {
        let mut resolved = hole
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::HoleInput)?;
        let surf = resolved.termination_surface.as_ref();
        self.attach_termination_plane(&mut resolved.termination_work_plane, surf, "hole")?;
        Ok(ResolvedMirrorFeatureKind::Hole {
            face: hole.face(),
            hole: resolved,
        })
    }

    pub(super) fn resolve_mirror_prism_source<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        source: FeatureId,
        prism: &'a SketchPrismDefinition,
        body: &NamedSolid,
    ) -> Result<PatternPrismSource<'a>, EvalFail> {
        let target = prism.boolean_target().ok_or_else(|| {
            PartFeatureFailure::Unsupported(format!(
                "mirror source {source:?}: expected a Join or Cut extrusion"
            ))
        })?;
        let input = self.resolve_prism_for_pattern_body(snapshot, backend, prism, body)?;
        Ok(PatternPrismSource {
            source,
            prism: input,
            operation: target.operation(),
        })
    }
}

fn resolve_mirror_chamfer_kind<'a>(
    snapshot: &'a DocumentSnapshot,
    source: FeatureId,
    chamfer: &'a crate::feature::chamfer::ChamferDefinition,
) -> Result<ResolvedMirrorFeatureKind<'a>, EvalFail> {
    let chamfer = chamfer
        .resolve(&snapshot.parameters)
        .map_err(PartFeatureFailure::ChamferInput)?;
    Ok(ResolvedMirrorFeatureKind::Chamfer { source, chamfer })
}

fn resolve_mirror_fillet_kind<'a>(
    snapshot: &'a DocumentSnapshot,
    source: FeatureId,
    fillet: &'a crate::feature::fillet::FilletDefinition,
) -> Result<ResolvedMirrorFeatureKind<'a>, EvalFail> {
    let fillet = fillet
        .resolve(&snapshot.parameters)
        .map_err(PartFeatureFailure::FilletInput)?;
    Ok(ResolvedMirrorFeatureKind::Fillet { source, fillet })
}

fn mirror_target_body_ref(
    snapshot: &DocumentSnapshot,
    source_id: FeatureId,
    definition: &PartFeatureDefinition,
) -> Result<(FeatureId, Vec<u8>), EvalFail> {
    if let Some(res) = mirror_sketch_body_ref(snapshot, source_id, definition) {
        return res;
    }
    mirror_dressup_body_ref(source_id, definition)
}

fn mirror_dressup_body_ref(
    source_id: FeatureId,
    definition: &PartFeatureDefinition,
) -> Result<(FeatureId, Vec<u8>), EvalFail> {
    use PartFeatureDefinition as D;
    match definition {
        D::SketchEmboss(e) => Ok((e.target_body().1, e.target_body().0.to_vec())),
        D::Chamfer(c) => Ok((c.body_source(), c.body().to_vec())),
        D::Fillet(f) => Ok((f.body_source(), f.body().to_vec())),
        D::Draft(d) => Ok((d.body_source(), d.body().to_vec())),
        D::Hole(h) => Ok((h.body_source(), h.body().to_vec())),
        other => Err(PartFeatureFailure::Unsupported(format!(
            "mirror source {source_id:?} ({}): expected an extrusion, revolve, sweep, mirror, draft, emboss, chamfer, fillet, or hole. To mirror its body, select Solid",
            other.kind()
        ))),
    }
}

fn mirror_sketch_body_ref(
    snapshot: &DocumentSnapshot,
    source_id: FeatureId,
    definition: &PartFeatureDefinition,
) -> Option<Result<(FeatureId, Vec<u8>), EvalFail>> {
    if let PartFeatureDefinition::Mirror(m) = definition
        && m.mode() == MirrorMode::Features
    {
        return Some(super::pattern_tool_mirror::mirror_target_body_ref(
            snapshot, source_id, m, 0,
        ));
    }
    let (target, kind) = sketch_boolean_target(definition)?;
    Some(target_or_err(target, source_id, kind))
}

type SketchBooleanTarget<'a> = (Option<(FeatureId, &'a [u8])>, &'static str);

fn sketch_boolean_target(definition: &PartFeatureDefinition) -> Option<SketchBooleanTarget<'_>> {
    use PartFeatureDefinition as D;
    Some(match definition {
        D::SketchPrism(p) => (
            p.boolean_target().map(|t| (t.source(), t.key())),
            "extrusion",
        ),
        D::SketchRevolve(r) => (r.boolean_target().map(|(_, k, s)| (s, k)), "revolve"),
        D::SketchSweep(s) => (s.boolean_target().map(|(_, k, src)| (src, k)), "sweep"),
        _ => return None,
    })
}

fn target_or_err(
    target: Option<(FeatureId, &[u8])>,
    source_id: FeatureId,
    kind: &str,
) -> Result<(FeatureId, Vec<u8>), EvalFail> {
    target.map(|(s, k)| (s, k.to_vec())).ok_or_else(|| {
        PartFeatureFailure::Unsupported(format!(
            "mirror source {source_id:?}: expected a Join, Cut, or Intersect {kind}"
        ))
    })
}
