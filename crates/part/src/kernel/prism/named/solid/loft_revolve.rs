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
    pub(super) fn evaluate_named_loft(
        &mut self,
        feature: FeatureId,
        input: ResolvedLoft<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let Some(policy) = self.resolution else {
            return Err(PartFeatureFailure::Unsupported(
                "loft: expected an explicit model resolution policy".into(),
            ));
        };
        let failure =
            |error: EvaluationFailure| PartFeatureFailure::Kernel(error.for_feature(feature));
        let (history, document) = (self.history, self.document);
        let topology = match input {
            ResolvedLoft::Circles(input) => {
                let candidate = crate::kernel::loft::build_loft(&input, policy).map_err(failure)?;
                let sections = input.sections.map(|section| section.source);
                let center_line = input.center_line.map(|path| path.source);
                BlendNamedTopology::from_loft(
                    history,
                    document,
                    feature,
                    sections,
                    center_line,
                    candidate,
                )
            }
            ResolvedLoft::Profiles(input) => {
                let candidate =
                    crate::kernel::loft::build_profile_loft(&input, policy).map_err(failure)?;
                BlendNamedTopology::from_profile_loft(history, document, feature, candidate)
            }
        };
        let topology = topology.map_err(|cause| {
            failure(crate::kernel::EvaluationPhase::Naming.refused(
                crate::kernel::EvaluationFailureKind::InvalidReference,
                crate::kernel::EvaluationEntity::Body,
                format!("loft topology: {cause}"),
            ))
        })?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    pub(super) fn evaluate_named_revolve(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let Some(policy) = self.resolution else {
            return Err(PartFeatureFailure::Unsupported(
                "revolve: expected an explicit model resolution policy".into(),
            ));
        };
        let sketch_id = input.sketch.sketch.id().0;
        let failure =
            |error: EvaluationFailure| PartFeatureFailure::Kernel(error.for_feature(feature));
        let topology = if input.surface {
            let candidate =
                crate::kernel::revolve::build_surface_revolve(input, policy).map_err(failure)?;
            BlendNamedTopology::from_surface_revolve(
                self.history,
                self.document,
                feature,
                sketch_id,
                candidate,
            )
        } else {
            let candidate =
                crate::kernel::revolve::build_revolve(input, policy).map_err(failure)?;
            BlendNamedTopology::from_revolve(
                self.history,
                self.document,
                feature,
                sketch_id,
                candidate,
            )
        }
        .map_err(|cause| {
            failure(crate::kernel::EvaluationPhase::Naming.refused(
                crate::kernel::EvaluationFailureKind::InvalidReference,
                crate::kernel::EvaluationEntity::Body,
                format!("revolve topology: {cause}"),
            ))
        })?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    pub(super) fn evaluate_named_coil(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_coil::ResolvedSketchCoil<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let Some(policy) = self.resolution else {
            return Err(PartFeatureFailure::Unsupported(
                "coil: expected an explicit model resolution policy".into(),
            ));
        };
        let sketch_id = input.sketch.sketch.id().0;
        let failure =
            |error: EvaluationFailure| PartFeatureFailure::Kernel(error.for_feature(feature));
        let candidate = crate::kernel::coil::build_coil(input, policy).map_err(failure)?;
        let topology = BlendNamedTopology::from_coil(
            self.history,
            self.document,
            feature,
            sketch_id,
            candidate,
        )
        .map_err(|cause| {
            failure(crate::kernel::EvaluationPhase::Naming.refused(
                crate::kernel::EvaluationFailureKind::InvalidReference,
                crate::kernel::EvaluationEntity::Body,
                format!("coil topology: {cause}"),
            ))
        })?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    pub(super) fn evaluate_named_sweep(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let Some(policy) = self.resolution else {
            return Err(PartFeatureFailure::Unsupported(
                "sweep: expected an explicit model resolution policy".into(),
            ));
        };
        let sources = [input.profile.sketch.id().0, input.path.sketch_id().0];
        let failure =
            |error: EvaluationFailure| PartFeatureFailure::Kernel(error.for_feature(feature));
        let topology = if input.surface {
            let candidate =
                crate::kernel::sweep::build_surface_sweep(input, policy).map_err(failure)?;
            BlendNamedTopology::from_surface_sweep(
                self.history,
                self.document,
                feature,
                sources,
                candidate,
            )
        } else {
            let candidate = crate::kernel::sweep::build_sweep(input, policy).map_err(failure)?;
            BlendNamedTopology::from_sweep(self.history, self.document, feature, sources, candidate)
        }
        .map_err(|cause| {
            failure(crate::kernel::EvaluationPhase::Naming.refused(
                crate::kernel::EvaluationFailureKind::InvalidReference,
                crate::kernel::EvaluationEntity::Body,
                format!("sweep topology: {cause}"),
            ))
        })?;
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
        use super::super::blend::extrusion_boolean::BooleanFailure;
        let failure = |kind, message| {
            PartFeatureFailure::Kernel(
                crate::kernel::EvaluationPhase::Prism
                    .refused(kind, crate::kernel::EvaluationEntity::Body, message)
                    .for_feature(feature),
            )
        };
        let tool = tool
            .sweep_boolean_tool(self.history, self.document)
            .map_err(|message| {
                failure(crate::kernel::EvaluationFailureKind::InvalidResult, message)
            })?;
        let candidate = body
            .boolean_tools(
                self.history,
                self.document,
                vec![tool],
                operation,
                &format!("{label} {operation}"),
            )
            .map_err(|decline| match decline {
                BooleanFailure::UnchangedCut { faces, .. } => failure(
                    crate::kernel::EvaluationFailureKind::UnchangedCut,
                    format!("The feature did not change the number of faces ({faces})."),
                ),
                BooleanFailure::Refused(message) => {
                    failure(crate::kernel::EvaluationFailureKind::InvalidResult, message)
                }
            })?;
        self.finalize_boolean_candidate(feature, body, candidate, None, |message| {
            failure(crate::kernel::EvaluationFailureKind::InvalidResult, message)
        })
    }
}
