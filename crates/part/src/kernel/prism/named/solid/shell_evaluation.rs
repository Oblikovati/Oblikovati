// SPDX-License-Identifier: GPL-2.0-only
//! Construct a named Shell during ordered part replay (#4106).
use super::*;
use crate::feature::shell::ResolvedShell;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_shell(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        openings: &[Vec<u8>],
        input: ResolvedShell,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let cand = match body {
            NamedSolid::Prism(b) => {
                b.shell_v2_candidate(self.history, self.document, openings, &input)
            }
            NamedSolid::Derived(b) => {
                b.shell_v2_candidate(self.history, self.document, openings, &input)
            }
        }
        .map_err(|m| shell_failure(feature, m))?;
        let named = cand
            .name_topology(self.history, self.document, feature)
            .map_err(|m| shell_failure(feature, m))?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }
}

fn shell_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Shell
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
