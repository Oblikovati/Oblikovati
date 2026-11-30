// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::wire::{FeatureHealth, ModelHealthResult};

impl DesktopPartScenes {
    pub(super) fn current_model_health<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<ModelHealthResult, String> {
        let session = files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let evaluation = self.current(session)?;
        let entries = health_entries(&session.snapshot().work_geometry, evaluation.health())?;
        aggregate(entries)
    }
}

fn health_entries(
    features: &oblikovati_model::feature::FeatureSequence<
        oblikovati_model::feature::part::PartFeatureDefinition,
    >,
    records: &[oblikovati_model::feature::FeatureHealthRecord<
        oblikovati_model::feature::part::PartFeatureFailure<
            oblikovati_martensite::EvaluationFailure,
        >,
    >],
) -> Result<Vec<FeatureHealth>, String> {
    records
        .iter()
        .filter_map(|record| health_entry(features, record).transpose())
        .collect()
}

fn health_entry(
    features: &oblikovati_model::feature::FeatureSequence<
        oblikovati_model::feature::part::PartFeatureDefinition,
    >,
    record: &oblikovati_model::feature::FeatureHealthRecord<
        oblikovati_model::feature::part::PartFeatureFailure<
            oblikovati_martensite::EvaluationFailure,
        >,
    >,
) -> Result<Option<FeatureHealth>, String> {
    let feature = features.get(record.feature).map_err(|cause| {
        format!(
            "feature health {:?}: expected an authored feature: {cause}",
            record.feature
        )
    })?;
    match &record.status {
        oblikovati_model::feature::FeatureEvaluationStatus::Healthy => Ok(None),
        oblikovati_model::feature::FeatureEvaluationStatus::Suppressed => Ok(Some(FeatureHealth {
            name: feature.name().into(),
            status: "suppressed".into(),
            reason: String::new(),
        })),
        status => Ok(Some(FeatureHealth {
            name: feature.name().into(),
            status: "sick".into(),
            reason: status_reason(status),
        })),
    }
}

fn status_reason(
    status: &oblikovati_model::feature::FeatureEvaluationStatus<
        oblikovati_model::feature::part::PartFeatureFailure<
            oblikovati_martensite::EvaluationFailure,
        >,
    >,
) -> String {
    use oblikovati_model::feature::{FeatureEvaluationStatus, part::PartFeatureFailure};
    match status {
        FeatureEvaluationStatus::Failed(PartFeatureFailure::Datum(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::Metadata(cause)) => cause.to_string(),
        FeatureEvaluationStatus::Failed(PartFeatureFailure::Inputs(cause)) => cause.to_string(),
        FeatureEvaluationStatus::Failed(PartFeatureFailure::LoftInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::CoilInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::EmbossInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::RibInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::DecalInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::DerivedPartInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::ImportedModelInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::UnwrapInput(cause)) => cause.clone(),
        FeatureEvaluationStatus::Failed(PartFeatureFailure::RevolveInput(cause)) => {
            cause.to_string()
        }
        FeatureEvaluationStatus::Failed(PartFeatureFailure::SweepInput(cause)) => cause.to_string(),
        FeatureEvaluationStatus::Failed(PartFeatureFailure::Kernel(cause)) => cause.to_string(),
        FeatureEvaluationStatus::Failed(PartFeatureFailure::BodyReference(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::FilletInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::ChamferInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::HoleInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::DraftInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::ThreadInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::DeleteFaceInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::ReplaceFaceInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::DirectEditInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::SplitInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::StitchInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::SurfaceTrimInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::SculptInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::MarkInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::FinishInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::IMateInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::RuledSurfaceInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::ShellInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::SimplifyInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::MoveBodyInput(cause))
        | FeatureEvaluationStatus::Failed(PartFeatureFailure::Unsupported(cause)) => cause.clone(),
        FeatureEvaluationStatus::ConditionFailed(cause) => cause.to_string(),
        FeatureEvaluationStatus::Blocked { drivers } => {
            format!("blocked by unavailable features {drivers:?}")
        }
        FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed => String::new(),
    }
}

fn aggregate(unhealthy: Vec<FeatureHealth>) -> Result<ModelHealthResult, String> {
    let sick_count = sick_count(&unhealthy)?;
    Ok(ModelHealthResult {
        overall: if sick_count == 0 { "ok" } else { "sick" }.into(),
        sick_count,
        unhealthy: (!unhealthy.is_empty()).then_some(unhealthy),
    })
}

fn sick_count(entries: &[FeatureHealth]) -> Result<i64, String> {
    let count = entries
        .iter()
        .filter(|entry| entry.status == "sick")
        .count();
    i64::try_from(count).map_err(|cause| format!("sick feature count {count}: {cause}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::{
        AuthoredFeature, FeatureEvaluationStatus, FeatureHealthRecord, FeatureId,
        FeatureReadFootprint, FeatureSequence,
        part::{PartFeatureDefinition, PartFeatureFailure},
        work_geometry::DatumLength,
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    };

    #[test]
    fn kernel_reference_derivation_failure_marks_model_health_sick() {
        let mut features = FeatureSequence::default();
        features
            .append(AuthoredFeature::new(
                FeatureId(10),
                "Extrude10",
                PartFeatureDefinition::Offset {
                    base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
                    distance: DatumLength::Constant(1.0),
                },
                FeatureReadFootprint::default(),
            ))
            .expect("append feature");
        let records = [FeatureHealthRecord {
            feature: FeatureId(10),
            status: FeatureEvaluationStatus::Failed(PartFeatureFailure::BodyReference(
                "derived reference depth 8, bytes 112: expected depth below 8 and bounded bytes"
                    .into(),
            )),
        }];
        let entries = health_entries(&features, &records).expect("health entries");
        let result = aggregate(entries).expect("aggregate health");
        assert_eq!(result.overall, "sick");
        assert_eq!(result.sick_count, 1);
        let unhealthy = result.unhealthy.expect("expected unhealthy list");
        assert_eq!(unhealthy.len(), 1);
        assert_eq!(unhealthy[0].name, "Extrude10");
        assert_eq!(unhealthy[0].status, "sick");
        assert!(
            unhealthy[0].reason.contains("derived reference depth 8"),
            "expected derivation cause in reason, got {:?}",
            unhealthy[0].reason
        );
    }
}
