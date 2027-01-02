// SPDX-License-Identifier: GPL-2.0-only
//! Datum health projection from part-feature evaluation records.
use super::PartFeatureFailure;
use crate::feature::{
    FeatureEvaluationStatus, FeatureHealthRecord, work_geometry::WorkGeometryError,
};

pub(super) fn datum_health<Failure>(
    record: &FeatureHealthRecord<PartFeatureFailure<Failure>>,
) -> Option<FeatureHealthRecord<WorkGeometryError>> {
    Some(FeatureHealthRecord {
        feature: record.feature,
        status: datum_status(&record.status)?,
    })
}

fn datum_status<Failure>(
    status: &FeatureEvaluationStatus<PartFeatureFailure<Failure>>,
) -> Option<FeatureEvaluationStatus<WorkGeometryError>> {
    use FeatureEvaluationStatus as S;
    match status {
        S::Healthy => Some(S::Healthy),
        S::Suppressed => Some(S::Suppressed),
        S::ConditionFailed(e) => Some(S::ConditionFailed(e.clone())),
        S::Blocked { drivers } => Some(S::Blocked {
            drivers: drivers.clone(),
        }),
        S::Failed(PartFeatureFailure::Datum(e) | PartFeatureFailure::Metadata(e)) => {
            Some(S::Failed((**e).clone()))
        }
        S::Failed(_) => None,
    }
}
