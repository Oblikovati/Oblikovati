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
    pub(super) fn require_policy(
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
        f: FeatureId,
        input: ResolvedLoft<'_>,
        policy: PrismResolutionPolicy,
    ) -> Result<Result<BlendNamedTopology, String>, PartFeatureFailure<EvaluationFailure>> {
        match input {
            ResolvedLoft::Circles(i) => self.build_circle_loft_topology(f, i, policy),
            ResolvedLoft::Profiles(i) => {
                let c = crate::kernel::loft::build_profile_loft(&i, policy)
                    .map_err(|e| PartFeatureFailure::Kernel(e.for_feature(f)))?;
                Ok(BlendNamedTopology::from_profile_loft(
                    self.history,
                    self.document,
                    f,
                    c,
                ))
            }
        }
    }

    fn build_circle_loft_topology(
        &self,
        f: FeatureId,
        i: Box<crate::feature::sketch_loft::ResolvedSketchLoft>,
        policy: PrismResolutionPolicy,
    ) -> Result<Result<BlendNamedTopology, String>, PartFeatureFailure<EvaluationFailure>> {
        let c = crate::kernel::loft::build_loft(&i, policy)
            .map_err(|e| PartFeatureFailure::Kernel(e.for_feature(f)))?;
        let s = i.sections.map(|x| x.source);
        let cl = i.center_line.map(|p| p.source);
        Ok(BlendNamedTopology::from_loft(
            self.history,
            self.document,
            f,
            s,
            cl,
            c,
        ))
    }

    pub(super) fn evaluate_named_revolve(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let (policy, sid) = (self.require_policy("revolve")?, input.sketch.sketch.id().0);
        let err = |e: EvaluationFailure| PartFeatureFailure::Kernel(e.for_feature(feature));
        let (h, d) = (self.history, self.document);
        let topo = if input.surface {
            let c = crate::kernel::revolve::build_surface_revolve(input, policy).map_err(err)?;
            BlendNamedTopology::from_surface_revolve(h, d, feature, sid, c)
        } else {
            let c = crate::kernel::revolve::build_revolve(input, policy).map_err(err)?;
            BlendNamedTopology::from_revolve(h, d, feature, sid, c)
        }
        .map_err(|c| Self::naming_err(feature, "revolve", c))?;
        Ok(NamedSolid::Derived(Box::new(topo)))
    }

    pub(super) fn evaluate_profile_sheet(
        &self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedSolid, EvaluationFailure> {
        let refused = |message| sheet_failure(feature, message);
        let policy = self.resolution;
        let policy = policy.ok_or_else(|| refused("expected a resolution policy".into()))?;
        let sheet = crate::kernel::profile_sheet::build_profile_sheet(&input, policy);
        let sheet = sheet.map_err(|cause| cause.for_feature(feature))?;
        let sketch = input.sketch.sketch.id().0;
        let (history, document) = (self.history, self.document);
        BlendNamedTopology::from_profile_sheet(history, document, feature, sketch, sheet)
            .map(|named| NamedSolid::Derived(Box::new(named)))
            .map_err(refused)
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
        let srcs = [input.profile.sketch.id().0, input.path.sketch_id().0];
        let err = |e: EvaluationFailure| PartFeatureFailure::Kernel(e.for_feature(feature));
        let (h, d) = (self.history, self.document);
        let topo = if input.surface {
            let c = crate::kernel::sweep::build_surface_sweep(input, policy).map_err(err)?;
            BlendNamedTopology::from_surface_sweep(h, d, feature, srcs, c)
        } else {
            let c = crate::kernel::sweep::build_sweep(input, policy).map_err(err)?;
            BlendNamedTopology::from_sweep(h, d, feature, srcs, c)
        }
        .map_err(|c| Self::naming_err(feature, "sweep", c))?;
        Ok(NamedSolid::Derived(Box::new(topo)))
    }

    pub(super) fn apply_derived_tool_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        tool: &BlendNamedTopology,
        op: crate::feature::sketch_prism::PrismBoolean,
        label: &str,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let inv = crate::kernel::EvaluationFailureKind::InvalidResult;
        let tool = tool
            .sweep_boolean_tool(self.history, self.document)
            .map_err(|m| derived_prism_failure(feature, inv, m))?;
        let tag = format!("{label} {op}");
        let cand = body
            .boolean_tools(self.history, self.document, vec![tool], op, &tag)
            .map_err(|d| map_boolean_decline(feature, d))?;
        self.finalize_boolean_candidate(feature, body, cand, None, |m| {
            derived_prism_failure(feature, inv, m)
        })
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

fn sheet_failure(feature: FeatureId, message: String) -> EvaluationFailure {
    crate::kernel::EvaluationPhase::Naming
        .refused(
            crate::kernel::EvaluationFailureKind::InvalidReference,
            crate::kernel::EvaluationEntity::Body,
            format!("surface extrusion: {message}"),
        )
        .for_feature(feature)
}
