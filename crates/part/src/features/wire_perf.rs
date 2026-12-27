// SPDX-License-Identifier: GPL-2.0-only
//! `features.perf`: the recompute telemetry of the last evaluation, per feature.

use super::{
    wire_ext::{decode_json, encode_json},
    wire_helpers::wire_err,
    wire_lifecycle::METHOD_FEATURES_PERF,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        AuthoredFeature,
        part::{FeaturePerfRecord, PartFeatureDefinition},
    },
};
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};

type PartFeature = AuthoredFeature<PartFeatureDefinition>;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FeaturePerfArgs {
    #[serde(default)]
    id: Option<u64>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FeaturePerfEntry {
    id: u64,
    name: String,
    kind: String,
    /// Absent for a feature that the evaluation did not run, such as a suppressed one.
    #[serde(skip_serializing_if = "Option::is_none")]
    perf: Option<FeaturePerfTelemetry>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FeaturePerfTelemetry {
    wall_ms: f64,
    input_cv_count: usize,
    output_face_count: usize,
    facet_count: usize,
}

#[derive(Serialize)]
struct FeaturePerfListResult {
    features: Vec<FeaturePerfEntry>,
}

fn find_perf_feature<'a>(
    features: &'a [PartFeature],
    args: &FeaturePerfArgs,
) -> Result<&'a PartFeature, DomainError> {
    let wanted = |feature: &&PartFeature| match args.id {
        Some(id) => feature.id().0 == id,
        None => args.name.as_deref() == Some(feature.name()),
    };
    features.iter().find(wanted).ok_or_else(|| {
        let detail = format!(
            "id={:?}, name={:?}: expected an existing feature",
            args.id, args.name
        );
        wire_err(METHOD_FEATURES_PERF, detail)
    })
}

/// One feature when the request has an `id` or a `name`; else all features.
pub(super) fn handle_perf(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FeaturePerfArgs = decode_json(METHOD_FEATURES_PERF, json)?;
    let evaluated = eval.evaluate(doc)?;
    let entry =
        |feature: &PartFeature| perf_entry(feature, evaluated.evaluation().perf(feature.id()));
    let features = doc.features().features();
    if args.id.is_none() && args.name.is_none() {
        let features = features.iter().map(entry).collect();
        return encode_json(&FeaturePerfListResult { features });
    }
    encode_json(&entry(find_perf_feature(features, &args)?))
}

fn perf_entry(feature: &PartFeature, record: Option<&FeaturePerfRecord>) -> FeaturePerfEntry {
    FeaturePerfEntry {
        id: feature.id().0,
        name: feature.name().to_owned(),
        kind: feature.definition().kind().to_owned(),
        perf: record.map(|record| FeaturePerfTelemetry {
            wall_ms: record.wall_ms,
            input_cv_count: record.input_cv_count,
            output_face_count: record.output_face_count,
            facet_count: record.facet_count,
        }),
    }
}
