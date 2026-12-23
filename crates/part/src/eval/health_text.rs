// SPDX-License-Identifier: GPL-2.0-only
//! The text that tells the user why a feature has no result.
use super::EvaluatedPart;
use crate::feature::{FeatureEvaluationStatus, FeatureId};
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// Format the live evaluation health string for `feature` (empty when healthy or suppressed).
    pub(crate) fn feature_health_summary(&self, feature: FeatureId) -> String {
        let Some(rec) = self.health().iter().find(|r| r.feature == feature) else {
            return String::new();
        };
        match &rec.status {
            FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed => String::new(),
            FeatureEvaluationStatus::Failed(err) => err.to_string(),
            FeatureEvaluationStatus::ConditionFailed(err) => err.to_string(),
            FeatureEvaluationStatus::Blocked { drivers } => format!("blocked by {drivers:?}"),
        }
    }

    /// Why a datum has no geometry: the cause of its failure, or else `missing`.
    pub(crate) fn datum_reason(&self, feature: FeatureId, missing: &DomainError) -> String {
        let cause = self.feature_health_summary(feature);
        match cause.is_empty() {
            true => missing.to_string(),
            false => cause,
        }
    }
}
