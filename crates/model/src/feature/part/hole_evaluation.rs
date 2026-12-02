// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Hole inputs before replacing a current body (#4093).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
use crate::{
    feature::{FeatureId, hole::HoleDefinition},
    history::DocumentSnapshot,
};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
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
        if let Some(crate::feature::hole::HoleTerminationSurface::WorkPlane(plane_id)) =
            input.termination_surface
        {
            use crate::feature::work_plane::WorkPlaneResolver;
            let frame = self.datums.plane(plane_id).map_err(|cause| {
                PartFeatureFailure::HoleInput(format!(
                    "hole termination work plane {plane_id:?}: {cause}"
                ))
            })?;
            input.termination_work_plane = Some((frame.recipe().origin, frame.normal()));
        }
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "hole ",
            |backend, before| {
                backend
                    .resolve_planar_face(before, definition.face())
                    .map_err(PartFeatureFailure::BodyReference)?;
                let result = backend.evaluate_hole(feature, before, definition.face(), input)?;
                backend
                    .resolve_planar_face(&result, definition.face())
                    .map_err(PartFeatureFailure::BodyReference)?;
                Ok(result)
            },
        )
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
        if let Some(crate::feature::hole::HoleTerminationSurface::WorkPlane(plane_id)) =
            input.termination_surface
        {
            use crate::feature::work_plane::WorkPlaneResolver;
            let frame = self.datums.plane(plane_id).map_err(|cause| {
                PartFeatureFailure::HoleInput(format!(
                    "slot termination work plane {plane_id:?}: {cause}"
                ))
            })?;
            input.termination_work_plane = Some((frame.recipe().origin, frame.normal()));
        }
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "slot ",
            |backend, before| {
                backend
                    .resolve_planar_face(before, definition.face())
                    .map_err(PartFeatureFailure::BodyReference)?;
                let result = backend.evaluate_slot(feature, before, definition.face(), input)?;
                backend
                    .resolve_planar_face(&result, definition.face())
                    .map_err(PartFeatureFailure::BodyReference)?;
                Ok(result)
            },
        )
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
