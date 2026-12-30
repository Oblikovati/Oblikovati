// SPDX-License-Identifier: GPL-2.0-only
//! The text that tells the user why a feature has no result.
use super::EvaluatedPart;
use crate::{
    document::PartDocument,
    feature::{FeatureEvaluationStatus, FeatureId},
};
use oblikovati_foundation::DomainError;
use std::{collections::BTreeMap, sync::Arc};

/// The names that the features had at the evaluation.
#[derive(Clone, Default)]
pub(super) struct FeatureNames(Arc<BTreeMap<u64, String>>);

impl FeatureNames {
    /// An error of the evaluation knows only the number of a feature, such as `FeatureId(7)`. The
    /// user knows only its name, and a feature without a name in the document keeps its number.
    fn put_in(&self, text: &str) -> String {
        const START: &str = "FeatureId(";
        let mut parts = text.split(START);
        let mut named = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let found = part.split_once(')').and_then(|(number, rest)| {
                let name = self.0.get(&number.parse().ok()?)?;
                Some((name, rest))
            });
            match found {
                Some((name, rest)) => named.extend([name, rest]),
                None => named.extend([START, part]),
            }
        }
        named
    }

    fn of(&self, features: &[FeatureId]) -> String {
        let names = features.iter().map(|id| self.put_in(&format!("{id:?}")));
        names.collect::<Vec<_>>().join(", ")
    }
}

impl EvaluatedPart {
    pub(super) fn with_names_of(mut self, doc: &PartDocument) -> Self {
        let features = doc.features().features().iter();
        let names = features.map(|it| (it.id().0, it.name().to_owned()));
        self.names = FeatureNames(Arc::new(names.collect()));
        self
    }

    /// Why `feature` has no result, with the names of the other features. The text is empty when
    /// the feature is healthy or suppressed.
    ///
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.feature_health_summary(DatumFeatureId(7)).is_empty());
    /// ```
    pub fn feature_health_summary(&self, feature: FeatureId) -> String {
        let Some(rec) = self.health().iter().find(|r| r.feature == feature) else {
            return String::new();
        };
        match &rec.status {
            FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed => String::new(),
            FeatureEvaluationStatus::Failed(err) => self.names.put_in(&err.to_string()),
            FeatureEvaluationStatus::ConditionFailed(err) => self.names.put_in(&err.to_string()),
            FeatureEvaluationStatus::Blocked { drivers } => {
                format!("blocked by {}", self.names.of(drivers))
            }
        }
    }

    /// Why a datum has no geometry: the cause of its failure, or else `missing`.
    pub(crate) fn datum_reason(&self, feature: FeatureId, missing: &DomainError) -> String {
        let cause = self.feature_health_summary(feature);
        match cause.is_empty() {
            true => self.names.put_in(&missing.to_string()),
            false => cause,
        }
    }
}

#[cfg(test)]
#[path = "health_text_tests.rs"]
mod tests;
