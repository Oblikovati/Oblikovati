// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Hole inputs before replacing a current body (#4093).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{FeatureId, hole::HoleDefinition},
    history::DocumentSnapshot,
};

type PlaneOriginNormal = ([f64; 3], [f64; 3]);

struct PlanarFaceTarget<'a> {
    feature: FeatureId,
    source: FeatureId,
    body: &'a [u8],
    face: &'a [u8],
    prefix: &'a str,
}

impl<'a> PlanarFaceTarget<'a> {
    fn new(
        feature: FeatureId,
        source: FeatureId,
        body: &'a [u8],
        face: &'a [u8],
        prefix: &'a str,
    ) -> Self {
        Self {
            feature,
            source,
            body,
            face,
            prefix,
        }
    }
}

fn run_checked_planar_cut(
    backend: &mut crate::kernel::PartKernelEvaluator<'_>,
    before: &crate::kernel::NamedSolid,
    face: &[u8],
    apply: impl FnOnce(
        &mut crate::kernel::PartKernelEvaluator<'_>,
        &crate::kernel::NamedSolid,
    ) -> Result<crate::kernel::NamedSolid, EvalErr>,
) -> Result<crate::kernel::NamedSolid, EvalErr> {
    backend
        .resolve_planar_face(before, face)
        .map_err(PartFeatureFailure::BodyReference)?;
    let result = apply(backend, before)?;
    backend
        .resolve_planar_face(&result, face)
        .map_err(PartFeatureFailure::BodyReference)?;
    Ok(result)
}

fn run_checked_draft(
    backend: &mut crate::kernel::PartKernelEvaluator<'_>,
    feature: FeatureId,
    before: &crate::kernel::NamedSolid,
    pull: &[u8],
    input: crate::feature::draft::ResolvedDraft,
) -> Result<crate::kernel::NamedSolid, EvalErr> {
    if !pull.is_empty() {
        backend
            .resolve_planar_face(before, pull)
            .map_err(PartFeatureFailure::BodyReference)?;
    }
    backend.evaluate_draft(feature, before, input)
}

type EvalErr = PartFeatureFailure<crate::kernel::EvaluationFailure>;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    fn resolve_termination_plane(
        &self,
        surface: Option<&crate::feature::hole::HoleTerminationSurface>,
        label: &str,
    ) -> Result<Option<PlaneOriginNormal>, EvalErr> {
        let Some(&crate::feature::hole::HoleTerminationSurface::WorkPlane(plane_id)) = surface
        else {
            return Ok(None);
        };
        use crate::feature::work_plane::WorkPlaneResolver;
        let frame = self.datums.plane(plane_id).map_err(|cause| {
            PartFeatureFailure::HoleInput(format!(
                "{label} termination work plane {plane_id:?}: {cause}"
            ))
        })?;
        Ok(Some((frame.recipe().origin, frame.normal())))
    }

    fn evaluate_planar_face_cut(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        target: PlanarFaceTarget<'_>,
        apply: impl FnOnce(
            &mut crate::kernel::PartKernelEvaluator<'_>,
            &crate::kernel::NamedSolid,
        ) -> Result<crate::kernel::NamedSolid, EvalErr>,
    ) -> Result<(), EvalErr> {
        let PlanarFaceTarget {
            feature,
            source,
            body,
            face,
            prefix,
        } = target;
        self.replace_resolved_body(backend, feature, source, body, prefix, |b, before| {
            run_checked_planar_cut(b, before, face, apply)
        })
    }

    pub(super) fn evaluate_hole(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        def: &HoleDefinition,
    ) -> Result<(), EvalErr> {
        let mut input = def
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::HoleInput)?;
        self.attach_termination_plane(
            &mut input.termination_work_plane,
            input.termination_surface.as_ref(),
            "hole",
        )?;
        let target =
            PlanarFaceTarget::new(feature, def.body_source(), def.body(), def.face(), "hole ");
        self.evaluate_planar_face_cut(backend, target, |b, before| {
            b.evaluate_hole(feature, before, def.face(), input)
        })
    }

    pub(super) fn evaluate_slot(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        def: &crate::feature::slot::SlotDefinition,
    ) -> Result<(), EvalErr> {
        let mut input = def
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::HoleInput)?;
        self.attach_termination_plane(
            &mut input.termination_work_plane,
            input.termination_surface.as_ref(),
            "slot",
        )?;
        let target =
            PlanarFaceTarget::new(feature, def.body_source(), def.body(), def.face(), "slot ");
        self.evaluate_planar_face_cut(backend, target, |b, before| {
            b.evaluate_slot(feature, before, def.face(), input)
        })
    }

    fn attach_termination_plane(
        &self,
        slot: &mut Option<PlaneOriginNormal>,
        surface: Option<&crate::feature::hole::HoleTerminationSurface>,
        label: &str,
    ) -> Result<(), EvalErr> {
        if let Some(plane) = self.resolve_termination_plane(surface, label)? {
            *slot = Some(plane);
        }
        Ok(())
    }

    pub(super) fn evaluate_draft(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        def: &crate::feature::draft::DraftDefinition,
    ) -> Result<(), EvalErr> {
        let input = self.prepare_draft_input(snapshot, def)?;
        self.replace_resolved_body(
            backend,
            feature,
            def.body_source(),
            def.body(),
            "draft ",
            |b, before| run_checked_draft(b, feature, before, def.pull_direction(), input),
        )
    }

    fn prepare_draft_input(
        &self,
        snapshot: &DocumentSnapshot,
        def: &crate::feature::draft::DraftDefinition,
    ) -> Result<crate::feature::draft::ResolvedDraft, EvalErr> {
        let mut input = def.resolve().map_err(PartFeatureFailure::DraftInput)?;
        input.has_shell_feature = snapshot
            .work_geometry
            .features()
            .iter()
            .any(|f| matches!(f.definition(), super::PartFeatureDefinition::Shell(_)));
        if let Some(crate::feature::draft::DraftPartingTool::WorkPlane(id)) = input.parting_tool {
            input.parting_work_plane = Some(self.resolve_draft_parting_plane(id)?);
        }
        Ok(input)
    }

    fn resolve_draft_parting_plane(
        &self,
        plane_id: FeatureId,
    ) -> Result<PlaneOriginNormal, EvalErr> {
        use crate::feature::work_plane::WorkPlaneResolver;
        let frame = self.datums.plane(plane_id).map_err(|cause| {
            PartFeatureFailure::DraftInput(format!(
                "draft neutral work plane {plane_id:?}: {cause}; supported neutral plane kinds: origin plane, work plane (fixed-frame, offset, angle), or planar face"
            ))
        })?;
        Ok((frame.recipe().origin, frame.normal()))
    }

    pub(super) fn evaluate_thread(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &crate::feature::thread::ThreadDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::ThreadInput)?;
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "thread ",
            |backend, before| backend.evaluate_thread(feature, before, input),
        )
    }
}
