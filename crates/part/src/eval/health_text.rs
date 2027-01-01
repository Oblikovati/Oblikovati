// SPDX-License-Identifier: GPL-2.0-only
//! The text that tells the user why a feature has no result.
use super::{EvaluatedPart, PartEvaluationService};
use crate::{
    document::PartDocument,
    feature::{
        FeatureEvaluationStatus, FeatureId,
        part::{PartFeatureDefinition, PartFeatureFailure},
    },
};
use oblikovati_foundation::{Defect, DomainError};
use std::{collections::BTreeMap, sync::Arc};

/// The state of a surface that stays after the user deleted one of its inputs.
const HISTORY_BROKEN: &str = "History broken";

const NO_CAUSE: &str = "the feature failed, and its evaluation gave no cause";

/// The features that lost an input before the evaluation, and what the user reads about it (#4405).
#[derive(Clone, Default)]
pub(super) struct BrokenHistories(Arc<BTreeMap<FeatureId, String>>);

/// What `definition` lost when the user deleted an object that it used.
fn lost_input(definition: &PartFeatureDefinition) -> Option<String> {
    match definition {
        PartFeatureDefinition::NonParametricBase(base) => {
            base.is_history_broken().then(|| HISTORY_BROKEN.into())
        }
        PartFeatureDefinition::WorkPoint(point) => point.lost_reference().map(|name| {
            format!("lost reference: {name} is deleted, and the point keeps its last place")
        }),
        _ => None,
    }
}

impl BrokenHistories {
    fn in_part(doc: &PartDocument) -> Self {
        let features = doc.features().features().iter();
        let broken = features.filter_map(|it| Some((it.id(), lost_input(it.definition())?)));
        Self(Arc::new(broken.collect()))
    }
}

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

    /// An empty text means a healthy feature, thus a failure always has a text (#4405).
    fn of_cause(&self, cause: &str) -> String {
        match cause.trim() {
            "" => NO_CAUSE.into(),
            cause => self.put_in(cause),
        }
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
        self.broken = BrokenHistories::in_part(doc);
        self
    }

    /// The text beside `feature` in the browser and in the API: why it has no result, or else that
    /// it has a result but lost its inputs. The text is empty for a feature without a defect.
    ///
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.feature_defect_text(DatumFeatureId(7)).is_empty());
    /// ```
    pub fn feature_defect_text(&self, feature: FeatureId) -> String {
        let failure = self.feature_health_summary(feature);
        match self.broken.0.get(&feature) {
            Some(lost) if failure.is_empty() => lost.clone(),
            _ => failure,
        }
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
            FeatureEvaluationStatus::Failed(err) => self.names.of_cause(&err.to_string()),
            FeatureEvaluationStatus::ConditionFailed(err) => self.names.of_cause(&err.to_string()),
            FeatureEvaluationStatus::Blocked { drivers } => {
                format!("blocked by {}", self.names.of(drivers))
            }
        }
    }

    /// The entities of the model that stop `feature`, such as the edges that a fillet cannot
    /// follow. The entity of each defect is the text that a selection field has for it.
    ///
    /// ```
    /// use oblikovati_foundation::{DatumFeatureId, DocumentId};
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.feature_defects(DatumFeatureId(7)).is_empty());
    /// ```
    pub fn feature_defects(&self, feature: FeatureId) -> Vec<Defect> {
        let record = self.health().iter().find(|it| it.feature == feature);
        match record.map(|it| &it.status) {
            Some(FeatureEvaluationStatus::Failed(PartFeatureFailure::Kernel(cause))) => {
                cause.defects().to_vec()
            }
            _ => Vec::new(),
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

impl PartEvaluationService {
    /// [`EvaluatedPart::feature_defects`] of the last feature in the newest result. A panel makes
    /// its feature last, thus these are the defects of a feature that the panel could not make.
    ///
    /// ```
    /// use oblikovati_part::PartEvaluationService;
    /// assert!(PartEvaluationService::new().last_defects().is_empty());
    /// ```
    pub fn last_defects(&self) -> Vec<Defect> {
        let Some(result) = &self.published_result else {
            return Vec::new();
        };
        let last = result.health().last();
        last.map_or_else(Vec::new, |record| result.feature_defects(record.feature))
    }
}

#[cfg(test)]
#[path = "health_text_tests.rs"]
mod tests;
