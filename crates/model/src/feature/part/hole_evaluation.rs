// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Hole inputs before replacing a current body (#4093).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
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

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    fn resolve_termination_plane(
        &self,
        surface: Option<&crate::feature::hole::HoleTerminationSurface>,
        label: &str,
    ) -> Result<Option<PlaneOriginNormal>, PartFeatureFailure<Failure>> {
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

    fn evaluate_planar_face_cut<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        backend: &mut B,
        target: PlanarFaceTarget<'_>,
        apply: impl FnOnce(&mut B, &Body) -> Result<Body, PartFeatureFailure<Failure>>,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        self.replace_resolved_body(
            backend,
            target.feature,
            target.source,
            target.body,
            target.prefix,
            |backend, before| {
                backend
                    .resolve_planar_face(before, target.face)
                    .map_err(PartFeatureFailure::BodyReference)?;
                let result = apply(backend, before)?;
                backend
                    .resolve_planar_face(&result, target.face)
                    .map_err(PartFeatureFailure::BodyReference)?;
                Ok(result)
            },
        )
    }

    pub(super) fn evaluate_hole<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &HoleDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let mut input = definition
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::HoleInput)?;
        if let Some(plane) =
            self.resolve_termination_plane(input.termination_surface.as_ref(), "hole")?
        {
            input.termination_work_plane = Some(plane);
        }
        let target = PlanarFaceTarget {
            feature,
            source: definition.body_source(),
            body: definition.body(),
            face: definition.face(),
            prefix: "hole ",
        };
        self.evaluate_planar_face_cut(backend, target, |backend, before| {
            backend.evaluate_hole(feature, before, definition.face(), input)
        })
    }

    pub(super) fn evaluate_slot<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &crate::feature::slot::SlotDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let mut input = definition
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::HoleInput)?;
        if let Some(plane) =
            self.resolve_termination_plane(input.termination_surface.as_ref(), "slot")?
        {
            input.termination_work_plane = Some(plane);
        }
        let target = PlanarFaceTarget {
            feature,
            source: definition.body_source(),
            body: definition.body(),
            face: definition.face(),
            prefix: "slot ",
        };
        self.evaluate_planar_face_cut(backend, target, |backend, before| {
            backend.evaluate_slot(feature, before, definition.face(), input)
        })
    }

    pub(super) fn evaluate_draft<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &crate::feature::draft::DraftDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let mut input = definition
            .resolve()
            .map_err(PartFeatureFailure::DraftInput)?;
        input.has_shell_feature = snapshot
            .work_geometry
            .features()
            .iter()
            .any(|f| matches!(f.definition(), super::PartFeatureDefinition::Shell(_)));
        if let Some(crate::feature::draft::DraftPartingTool::WorkPlane(plane_id)) =
            input.parting_tool
        {
            use crate::feature::work_plane::WorkPlaneResolver;
            let frame = self.datums.plane(plane_id).map_err(|cause| {
                PartFeatureFailure::DraftInput(format!(
                    "draft neutral work plane {plane_id:?}: {cause}; supported neutral plane kinds: origin plane, work plane (fixed-frame, offset, angle), or planar face"
                ))
            })?;
            input.parting_work_plane = Some((frame.recipe().origin, frame.normal()));
        }
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "draft ",
            |backend, before| {
                if !definition.pull_direction().is_empty() {
                    backend
                        .resolve_planar_face(before, definition.pull_direction())
                        .map_err(PartFeatureFailure::BodyReference)?;
                }
                backend.evaluate_draft(feature, before, input)
            },
        )
    }

    pub(super) fn evaluate_thread<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &crate::feature::thread::ThreadDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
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
