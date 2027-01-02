// SPDX-License-Identifier: GPL-2.0-only
//! Construct a named Face Draft during ordered part replay (#3918).
use super::*;
use crate::feature::draft::{DraftMode, DraftPartingTool, ResolvedDraft};

type PartingPlaneFrame = ([f64; 3], [f64; 3]);

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_draft(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedDraft,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let parting_plane = self.resolve_draft_parting_plane(feature, body, &input)?;
        self.check_shelled_pull_rim(feature, body, &input)?;
        let request = build_draft_request(feature, &input, parting_plane);
        let candidate = draft_candidate(body, self.history, self.document, &request)
            .map_err(|message| draft_failure(feature, message))?;
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|message| draft_failure(feature, message))?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    fn resolve_draft_parting_plane(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        input: &ResolvedDraft,
    ) -> Result<Option<PartingPlaneFrame>, PartFeatureFailure<EvaluationFailure>> {
        match &input.parting_tool {
            None => Ok(None),
            Some(DraftPartingTool::OriginPlane(plane)) => Ok(Some(plane.frame())),
            Some(DraftPartingTool::Face(key)) => self.draft_face_parting_plane(f, body, key),
            Some(DraftPartingTool::WorkPlane(id)) => input
                .parting_work_plane
                .map(Some)
                .ok_or_else(|| missing_work_plane_err(f, *id)),
        }
    }

    fn draft_face_parting_plane(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        key: &[u8],
    ) -> Result<Option<PartingPlaneFrame>, PartFeatureFailure<EvaluationFailure>> {
        let frame = body
            .face_plane(self.history, self.document, key)
            .map_err(|m| draft_failure(f, m))?;
        Ok(Some((frame.recipe().origin, frame.normal())))
    }

    fn check_shelled_pull_rim(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        input: &ResolvedDraft,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if input.mode == DraftMode::FixedEdge
            && input.has_shell_feature
            && !input.pull_direction.is_empty()
            && let Ok(loops) =
                body.face_loop_count(self.history, self.document, &input.pull_direction)
            && loops > 1
        {
            let msg = format!(
                "face draft creation failed on multi-loop shelled pull-direction rim ({loops} loops); errors during the part update"
            );
            return Err(draft_failure(feature, msg));
        }
        Ok(())
    }
}

fn build_draft_request<'a>(
    feature: FeatureId,
    input: &'a ResolvedDraft,
    parting_plane: Option<([f64; 3], [f64; 3])>,
) -> blend::DraftRequest<'a> {
    blend::DraftRequest {
        feature,
        mode: input.mode,
        pull_direction: &input.pull_direction,
        parting_plane,
        faces: &input.faces,
        angle_deg: input.angle_deg,
        angle_mode: input.angle_mode,
        direction_flipped: input.direction_flipped,
        tangent_propagation: input.tangent_propagation,
    }
}

fn draft_candidate(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    request: &blend::DraftRequest<'_>,
) -> Result<blend::BlendCandidate, String> {
    match body {
        NamedSolid::Prism(body) => body.draft_candidate(history, document, request),
        NamedSolid::Derived(body) => body.draft_candidate(history, document, request),
    }
}

fn missing_work_plane_err(
    feature: FeatureId,
    plane_id: crate::feature::FeatureId,
) -> PartFeatureFailure<EvaluationFailure> {
    draft_failure(
        feature,
        format!(
            "draft parting work plane {plane_id:?}: missing resolved work plane frame; supported neutral plane kinds: origin plane, work plane (fixed-frame, offset, angle), or planar face"
        ),
    )
}

fn draft_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Shell
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
