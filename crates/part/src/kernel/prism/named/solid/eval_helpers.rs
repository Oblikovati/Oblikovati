// SPDX-License-Identifier: GPL-2.0-only
//! Shared evaluation helpers for named solid features.

use super::*;
use crate::kernel::prism::named::blend::extrusion_boolean::BooleanTool;
use crate::{
    feature::{
        FeatureId,
        sketch_emboss::{EmbossType, ResolvedSketchEmboss},
        sketch_prism::{PrismBoolean, ResolvedSketchPrism},
    },
    history::ResolvedDocumentSketch,
};

pub(crate) fn prism_failure_kind(
    feature: FeatureId,
    kind: Kind,
    cause: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(kind, Entity::Body, cause)
            .for_feature(feature),
    )
}

pub(super) fn kernel_refusal(
    phase: Phase,
    feature: FeatureId,
    cause: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        phase
            .refused(Kind::InvalidResult, Entity::Body, cause)
            .for_feature(feature),
    )
}

pub(super) fn prism_refusal(
    feature: FeatureId,
    cause: String,
) -> PartFeatureFailure<EvaluationFailure> {
    kernel_refusal(Phase::Prism, feature, cause)
}

impl CertifiedNamedSolidEvaluator<'_> {
    /// The one end of each feature that changes a body: check the names, and keep the colors.
    pub(crate) fn verify_and_return(
        &self,
        body: &NamedSolid,
        result: NamedSolid,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.keep_face_colors(body, result)
            .map_err(PartFeatureFailure::BodyReference)
    }

    pub(super) fn finalize_boolean_candidate(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        candidate: BlendCandidate,
        properties: Option<crate::kernel::ReleaseProbeProperties>,
        fail: impl FnOnce(String) -> PartFeatureFailure<EvaluationFailure>,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let mut named = candidate
            .name_boolean_topologies(self.history, self.document, feature)
            .map_err(fail)?;
        if named.len() == 1 {
            let mut single = named.remove(0);
            if let Some(props) = properties {
                single.set_cached_properties(props);
            }
            let solid = NamedSolid::Derived(Box::new(single));
            return self.verify_and_return(body, solid).map(|s| vec![s]);
        }
        let bodies = named
            .into_iter()
            .map(|topology| self.keep_face_colors(body, NamedSolid::Derived(Box::new(topology))));
        bodies
            .collect::<Result<_, _>>()
            .map_err(PartFeatureFailure::BodyReference)
    }

    pub(super) fn finalize_candidate_with_ref_error(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        candidate: BlendCandidate,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    pub(super) fn preserve_body_identity(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let candidate = body
            .rigid_candidate(
                self.history,
                self.document,
                &[crate::kernel::RigidMotion::Translation([0.0, 0.0, 0.0])],
            )
            .map_err(|cause| prism_refusal(feature, cause))?;
        self.finalize_candidate_with_ref_error(feature, body, candidate)
    }

    pub(super) fn evaluate_emboss_seed(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        emboss: ResolvedSketchEmboss<'_>,
        plane_error: &str,
    ) -> Result<(Vec<u8>, NamedPrismSnapshot, PrismBoolean), PartFeatureFailure<EvaluationFailure>>
    {
        let failure = |cause: String| prism_refusal(feature, cause);
        let (signed_depth, operation) = match emboss.emboss_type {
            EmbossType::EmbossFromFace => (
                if emboss.direction_reversed {
                    -emboss.depth
                } else {
                    emboss.depth
                },
                PrismBoolean::Join,
            ),
            EmbossType::EngraveFromFace => (
                if emboss.direction_reversed {
                    emboss.depth
                } else {
                    -emboss.depth
                },
                PrismBoolean::Cut,
            ),
            EmbossType::EmbossEngraveFromPlane => {
                return Err(failure(plane_error.into()));
            }
        };
        let body_parent = body
            .body_reference_key(self.history, self.document)
            .map_err(PartFeatureFailure::BodyReference)?
            .to_vec();
        let policy = self
            .resolution
            .ok_or_else(|| failure("expected certified prism replay".into()))?;
        let seed = self
            .evaluate_certified_prism(
                source,
                policy,
                ResolvedSketchPrism {
                    sketch: ResolvedDocumentSketch { ..emboss.sketch },
                    sweep_start: emboss.sketch.plane,
                    selection: emboss.selection,
                    additional_outputs: &[],
                    displacement: [0., 0., signed_depth],
                    taper_radians: emboss.taper,
                    symmetric: false,
                    flip_side_to_cut: false,
                    thin_feature: None,
                },
            )
            .map_err(|cause| PartFeatureFailure::Kernel(cause.for_feature(feature)))?;
        Ok((body_parent, seed, operation))
    }

    pub(super) fn apply_boolean_pattern_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        body_parent: &[u8],
        tools: Vec<BooleanTool>,
        operation: PrismBoolean,
        label: &str,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| prism_refusal(feature, cause);
        let result = body
            .extrusion_boolean_tools(self.history, self.document, tools, operation)
            .map_err(|cause| failure(format!("{label} {operation}: {cause}")))?
            .with_body_parent(body_parent)
            .name_topology(self.history, self.document, feature)
            .map_err(failure)?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(result)))
    }
}
