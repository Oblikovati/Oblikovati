// SPDX-License-Identifier: GPL-2.0-only
//! Named blend execution and lineage checks (#4045, #4046).
use super::*;
use crate::kernel::prism::named::blend::{BlendRefusal, extrusion_boolean::BooleanFailure};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_blend(
        &mut self,
        kind: crate::feature::part::PartBlendKind,
        feature: FeatureId,
        body: &NamedSolid,
        edges: &[Vec<u8>],
        distance: f64,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let result = match kind {
            crate::feature::part::PartBlendKind::Fillet => {
                self.evaluate_fillet(feature, body, edges, distance)
            }
            crate::feature::part::PartBlendKind::Chamfer => {
                self.evaluate_chamfer(feature, body, edges, distance)
            }
        }
        .map_err(PartFeatureFailure::Kernel)?;
        self.verify_and_return(body, result)
    }

    pub(super) fn evaluate_named_fillet_v2(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        edges: &[Vec<u8>],
        input: crate::feature::fillet_options::ResolvedFillet,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let (h, d) = (self.history, self.document);
        let candidate = match body {
            NamedSolid::Prism(b) => b.fillet_v2_candidate(h, d, edges, &input),
            NamedSolid::Derived(b) => b.fillet_v2_candidate(h, d, edges, &input),
        }
        .map_err(|refusal| PartFeatureFailure::Kernel(refused(Phase::Fillet, feature, refusal)))?;
        self.name_and_verify_blend(feature, body, candidate)
    }

    pub(super) fn evaluate_named_chamfer_v2(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        edges: &[Vec<u8>],
        input: crate::feature::chamfer_options::ResolvedChamfer,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let (h, d) = (self.history, self.document);
        let candidate = match body {
            NamedSolid::Prism(b) => b.chamfer_v2_candidate(h, d, feature, edges, &input),
            NamedSolid::Derived(b) => b.chamfer_v2_candidate(h, d, feature, edges, &input),
        }
        .map_err(|refusal| PartFeatureFailure::Kernel(refused(Phase::Chamfer, feature, refusal)))?;
        self.name_and_verify_blend(feature, body, candidate)
    }

    fn name_and_verify_blend(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        candidate: crate::kernel::prism::named::blend::BlendCandidate,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|msg| PartFeatureFailure::Kernel(failure(Phase::Naming, feature, msg)))?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    pub(super) fn evaluate_named_sweep_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        tool: &BlendNamedTopology,
        operation: crate::feature::sketch_prism::PrismBoolean,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let tool = tool
            .sweep_boolean_tool(self.history, self.document)
            .map_err(|msg| sweep_fail(feature, Kind::InvalidResult, msg))?;
        let label = format!("sweep {operation}");
        let candidate = body
            .boolean_tools(self.history, self.document, vec![tool], operation, &label)
            .map_err(|decline| sweep_boolean_decline(feature, decline))?;
        self.finalize_boolean_candidate(feature, body, candidate, None, |msg| {
            sweep_fail(feature, Kind::InvalidResult, msg)
        })
    }

    pub(super) fn evaluate_fillet(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        edges: &[Vec<u8>],
        radius: f64,
    ) -> Result<NamedSolid, EvaluationFailure> {
        let (h, d) = (self.history, self.document);
        let candidate = match body {
            NamedSolid::Prism(b) => b.fillet_candidate(h, d, edges, radius),
            NamedSolid::Derived(b) => b.fillet_candidate(h, d, edges, radius),
        }
        .map_err(|refusal| refused(Phase::Fillet, feature, refusal))?;
        let named = candidate
            .name_topology(h, d, feature)
            .map_err(|msg| failure(Phase::Naming, feature, msg))?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }

    pub(super) fn evaluate_chamfer(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        edges: &[Vec<u8>],
        distance: f64,
    ) -> Result<NamedSolid, EvaluationFailure> {
        let (h, d) = (self.history, self.document);
        let candidate = match body {
            NamedSolid::Prism(b) => b.chamfer_candidate(h, d, edges, distance),
            NamedSolid::Derived(b) => b.chamfer_candidate(h, d, edges, distance),
        }
        .map_err(|refusal| refused(Phase::Chamfer, feature, refusal))?;
        let named = candidate
            .name_topology(h, d, feature)
            .map_err(|msg| failure(Phase::Naming, feature, msg))?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }

    pub(crate) fn verify_result_lineage(
        &self,
        before: &NamedSolid,
        after: &NamedSolid,
    ) -> Result<(), String> {
        let (prior_live, prior_deleted) = before.names(self.history, self.document)?;
        let (live, deleted) = after.names(self.history, self.document)?;
        let (prior_splits, splits) = (split_keys_of(before), split_keys_of(after));
        let accounted: BTreeSet<_> = live
            .iter()
            .chain(&deleted)
            .chain(splits.into_iter().flat_map(|names| names.keys()))
            .collect();
        check_lineage_records(&prior_live, &prior_deleted, &accounted, &deleted)?;
        check_retained_splits(prior_splits, splits)
    }
}

fn split_keys_of(solid: &NamedSolid) -> Option<&std::collections::BTreeMap<Vec<u8>, Vec<Vec<u8>>>> {
    match solid {
        NamedSolid::Derived(body) => Some(body.split_keys()),
        NamedSolid::Prism(_) => None,
    }
}

fn check_lineage_records(
    prior_live: &[Vec<u8>],
    prior_deleted: &[Vec<u8>],
    accounted: &BTreeSet<&Vec<u8>>,
    deleted: &[Vec<u8>],
) -> Result<(), String> {
    if let Some(key) = prior_live.iter().find(|k| !accounted.contains(k)) {
        return Err(format!(
            "input name {key:?}: expected a live, split, or deleted result record"
        ));
    }
    if let Some(key) = prior_deleted.iter().find(|k| !deleted.contains(k)) {
        return Err(format!(
            "deleted name {key:?}: expected a retained deletion record"
        ));
    }
    Ok(())
}

fn check_retained_splits(
    prior_splits: Option<&std::collections::BTreeMap<Vec<u8>, Vec<Vec<u8>>>>,
    splits: Option<&std::collections::BTreeMap<Vec<u8>, Vec<Vec<u8>>>>,
) -> Result<(), String> {
    for (parent, children) in prior_splits.into_iter().flatten() {
        if splits.and_then(|names| names.get(parent)) != Some(children) {
            return Err(format!(
                "split name {parent:?}: expected retained descendant names"
            ));
        }
    }
    Ok(())
}

fn sweep_fail(
    feature: FeatureId,
    kind: Kind,
    message: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Sweep
            .refused(kind, Entity::Body, message)
            .for_feature(feature),
    )
}

fn sweep_boolean_decline(
    feature: FeatureId,
    decline: BooleanFailure,
) -> PartFeatureFailure<EvaluationFailure> {
    match decline {
        BooleanFailure::UnchangedCut { faces, .. } => sweep_fail(
            feature,
            Kind::UnchangedCut,
            format!("The feature did not change the number of faces ({faces})."),
        ),
        BooleanFailure::Refused(msg) => sweep_fail(feature, Kind::InvalidResult, msg),
    }
}

/// The edges that stopped the blend stay in the failure as defects (#4405).
fn refused(phase: Phase, feature: FeatureId, refusal: BlendRefusal) -> EvaluationFailure {
    let defects = refusal.defects();
    failure(phase, feature, refusal.into()).with_defects(defects)
}

fn failure(phase: Phase, feature: FeatureId, message: String) -> EvaluationFailure {
    phase
        .refused(Kind::InvalidResult, Entity::Body, message)
        .for_feature(feature)
}
