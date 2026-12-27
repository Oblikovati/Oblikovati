// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Split features during ordered part replay (#3918).
use super::*;
use crate::feature::split::{ResolvedSplit, SplitKeepSide, SplitMode};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_split(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSplit,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let cands = match body {
            NamedSolid::Prism(b) => {
                b.split_candidates(self.history, self.document, feature, &input)
            }
            NamedSolid::Derived(b) => {
                b.split_candidates(self.history, self.document, feature, &input)
            }
        }
        .map_err(|m| split_failure(feature, m))?;
        let multi = input.mode == SplitMode::Solid && input.keep_side == SplitKeepSide::Both;
        cands
            .into_iter()
            .enumerate()
            .map(|(i, c)| self.finalize_split_candidate(feature, body, c, multi, i))
            .collect()
    }

    fn finalize_split_candidate(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        candidate: BlendCandidate,
        multi_body: bool,
        index: usize,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let named = if multi_body {
            let tag = if index == 0 { "split-a" } else { "split-b" };
            candidate.name_split_body_topology(self.history, self.document, feature, tag)
        } else {
            candidate.name_topology(self.history, self.document, feature)
        }
        .map_err(|m| split_failure(feature, m))?;
        let solid = NamedSolid::Derived(Box::new(named));
        if multi_body {
            self.keep_display(body, solid)
                .map_err(PartFeatureFailure::BodyReference)
        } else {
            self.verify_and_return(body, solid)
        }
    }
}

fn split_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
