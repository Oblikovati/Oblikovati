// SPDX-License-Identifier: GPL-2.0-only
//! Loft and Revolve evaluation helpers for `CertifiedNamedSolidEvaluator`.
use super::*;
use crate::feature::{part::PartFeatureFailure, sketch_loft::ResolvedLoft};

impl<'a> PartKernelEvaluator<'a> {
    /// Bind the host's per-sketch resolution policy; example: `PartKernelEvaluator::with_policy(&history, document, policy)`.
    pub fn with_policy(
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        policy: PrismResolutionPolicy,
    ) -> Self {
        Self::with_optional_policy(history, document, Some(policy))
    }
    /// Select the host's optional resolution policy; example: `PartKernelEvaluator::with_optional_policy(&history, document, None)`.
    pub fn with_optional_policy(
        history: &'a DocumentEditHistory,
        document: DocumentGuid,
        policy: Option<PrismResolutionPolicy>,
    ) -> Self {
        Self {
            resolution: policy,
            scope: history.evaluation_scope(),
            history,
            document,
            derived_sources: std::sync::Arc::default(),
            eval_counts: PartEvalCounts::default(),
        }
    }
    /// Attach the loaded source Parts for Derived Part evaluation.
    pub(crate) fn with_derived_sources(
        mut self,
        sources: &std::sync::Arc<crate::document::DerivedSources>,
    ) -> Self {
        self.derived_sources = std::sync::Arc::clone(sources);
        self
    }
    pub(crate) fn resolution_policy(&self) -> Option<PrismResolutionPolicy> {
        self.resolution
    }
}

impl CertifiedNamedSolidEvaluator<'_> {
    fn require_policy(
        &self,
        label: &str,
    ) -> Result<PrismResolutionPolicy, PartFeatureFailure<EvaluationFailure>> {
        self.resolution.ok_or_else(|| {
            PartFeatureFailure::Unsupported(format!(
                "{label}: expected an explicit model resolution policy"
            ))
        })
    }

    fn naming_err(
        feature: FeatureId,
        label: &str,
        cause: impl std::fmt::Display,
    ) -> PartFeatureFailure<EvaluationFailure> {
        PartFeatureFailure::Kernel(
            crate::kernel::EvaluationPhase::Naming
                .refused(
                    crate::kernel::EvaluationFailureKind::InvalidReference,
                    crate::kernel::EvaluationEntity::Body,
                    format!("{label} topology: {cause}"),
                )
                .for_feature(feature),
        )
    }

    pub(super) fn evaluate_named_loft(
        &mut self,
        feature: FeatureId,
        input: ResolvedLoft<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let policy = self.require_policy("loft")?;
        let topology = self
            .build_loft_topology(feature, input, policy)?
            .map_err(|c| Self::naming_err(feature, "loft", c))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    fn build_loft_topology(
        &self,
        feature: FeatureId,
        input: ResolvedLoft<'_>,
        policy: PrismResolutionPolicy,
    ) -> Result<Result<BlendNamedTopology, String>, PartFeatureFailure<EvaluationFailure>> {
        let err = |e: EvaluationFailure| PartFeatureFailure::Kernel(e.for_feature(feature));
        let (history, doc) = (self.history, self.document);
        match input {
            ResolvedLoft::Circles(i) => {
                let cand = crate::kernel::loft::build_loft(&i, policy).map_err(err)?;
                let sections = i.sections.map(|s| s.source);
                let cl = i.center_line.map(|p| p.source);
                Ok(BlendNamedTopology::from_loft(
                    history, doc, feature, sections, cl, cand,
                ))
            }
            ResolvedLoft::Profiles(i) => {
                let cand = crate::kernel::loft::build_profile_loft(&i, policy).map_err(err)?;
                Ok(BlendNamedTopology::from_profile_loft(
                    history, doc, feature, cand,
                ))
            }
        }
    }

    pub(super) fn evaluate_named_revolve(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let policy = self.require_policy("revolve")?;
        let sketch_id = input.sketch.sketch.id().0;
        let err = |e: EvaluationFailure| PartFeatureFailure::Kernel(e.for_feature(feature));
        let topology = if input.surface {
            let cand = crate::kernel::revolve::build_surface_revolve(input, policy).map_err(err)?;
            BlendNamedTopology::from_surface_revolve(
                self.history,
                self.document,
                feature,
                sketch_id,
                cand,
            )
        } else {
            let cand = crate::kernel::revolve::build_revolve(input, policy).map_err(err)?;
            BlendNamedTopology::from_revolve(self.history, self.document, feature, sketch_id, cand)
        }
        .map_err(|c| Self::naming_err(feature, "revolve", c))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    pub(super) fn evaluate_named_coil(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_coil::ResolvedSketchCoil<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let policy = self.require_policy("coil")?;
        let sketch_id = input.sketch.sketch.id().0;
        let cand = crate::kernel::coil::build_coil(input, policy)
            .map_err(|e| PartFeatureFailure::Kernel(e.for_feature(feature)))?;
        let topology =
            BlendNamedTopology::from_coil(self.history, self.document, feature, sketch_id, cand)
                .map_err(|c| Self::naming_err(feature, "coil", c))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    pub(super) fn evaluate_named_sweep(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let policy = self.require_policy("sweep")?;
        let sources = [input.profile.sketch.id().0, input.path.sketch_id().0];
        let err = |e: EvaluationFailure| PartFeatureFailure::Kernel(e.for_feature(feature));
        let topology = if input.surface {
            let cand = crate::kernel::sweep::build_surface_sweep(input, policy).map_err(err)?;
            BlendNamedTopology::from_surface_sweep(
                self.history,
                self.document,
                feature,
                sources,
                cand,
            )
        } else {
            let cand = crate::kernel::sweep::build_sweep(input, policy).map_err(err)?;
            BlendNamedTopology::from_sweep(self.history, self.document, feature, sources, cand)
        }
        .map_err(|c| Self::naming_err(feature, "sweep", c))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    pub(super) fn apply_derived_tool_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        tool: &BlendNamedTopology,
        operation: crate::feature::sketch_prism::PrismBoolean,
        label: &str,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let fail = |kind, msg| derived_prism_failure(feature, kind, msg);
        let invalid = crate::kernel::EvaluationFailureKind::InvalidResult;
        let tool = tool
            .sweep_boolean_tool(self.history, self.document)
            .map_err(|m| fail(invalid, m))?;
        let candidate = body
            .boolean_tools(
                self.history,
                self.document,
                vec![tool],
                operation,
                &format!("{label} {operation}"),
            )
            .map_err(|d| map_boolean_decline(feature, d))?;
        self.finalize_boolean_candidate(feature, body, candidate, None, |m| fail(invalid, m))
    }
}

fn derived_prism_failure(
    feature: FeatureId,
    kind: crate::kernel::EvaluationFailureKind,
    message: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        crate::kernel::EvaluationPhase::Prism
            .refused(kind, crate::kernel::EvaluationEntity::Body, message)
            .for_feature(feature),
    )
}

fn map_boolean_decline(
    feature: FeatureId,
    decline: super::super::blend::extrusion_boolean::BooleanFailure,
) -> PartFeatureFailure<EvaluationFailure> {
    use super::super::blend::extrusion_boolean::BooleanFailure;
    match decline {
        BooleanFailure::UnchangedCut { faces, .. } => derived_prism_failure(
            feature,
            crate::kernel::EvaluationFailureKind::UnchangedCut,
            format!("The feature did not change the number of faces ({faces})."),
        ),
        BooleanFailure::Refused(msg) => derived_prism_failure(
            feature,
            crate::kernel::EvaluationFailureKind::InvalidResult,
            msg,
        ),
    }
}
