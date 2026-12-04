// SPDX-License-Identifier: GPL-2.0-only
//! Per-feature runtime performance telemetry wire projection and `features.perf` query.

use crate::{Error, PartTopologyAccess, part_owner::active_part};
use oblikovati_model::feature::{FeatureId, part::FeaturePerfRecord};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Automation / Lua wire method for querying per-feature runtime performance telemetry.
pub const METHOD_FEATURES_PERF: &str = "features.perf";

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    perf: Option<FeaturePerfRecord>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FeaturePerfListResult {
    features: Vec<FeaturePerfEntry>,
}

/// Attach the latest runtime `perf` record (if available) to a JSON feature response.
///
/// Supports both flat feature responses (`features.add`: `{ "id": ..., ... }`) and wrapped
/// `FeatureDetailResult` responses (`features.get`, `features.edit`: `{ "feature": { "id": ..., ... } }`).
pub(crate) fn attach_perf_to_response<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    encoded: Vec<u8>,
) -> Result<Vec<u8>, Error> {
    let Ok(document) = active_part(files) else {
        return Ok(encoded);
    };
    let Ok(session) = files.workspace().session(document) else {
        return Ok(encoded);
    };
    let Ok(mut value) = serde_json::from_slice::<Value>(&encoded) else {
        return Ok(encoded);
    };
    let Some(obj) = value.as_object_mut() else {
        return Ok(encoded);
    };
    let feature_id = obj
        .get("id")
        .and_then(Value::as_u64)
        .or_else(|| {
            obj.get("feature")
                .and_then(|f| f.get("id"))
                .and_then(Value::as_u64)
        });
    let Some(id) = feature_id else {
        return Ok(encoded);
    };
    let Some(perf) = session.current_feature_perf(FeatureId(id)) else {
        return Ok(encoded);
    };
    let perf_json = serde_json::to_value(perf).map_err(|cause| Error(cause.to_string()))?;
    if let Some(inner) = obj.get_mut("feature").and_then(Value::as_object_mut) {
        inner.insert("perf".into(), perf_json.clone());
    }
    obj.insert("perf".into(), perf_json);
    serde_json::to_vec(&value).map_err(|cause| Error(cause.to_string()))
}

/// Handle `features.perf`: query runtime timing and geometry telemetry for one feature or all features.
pub(crate) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    access: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let document = active_part(files)?;
    let args: FeaturePerfArgs = if encoded.is_empty() {
        FeaturePerfArgs::default()
    } else {
        crate::decode(METHOD_FEATURES_PERF, encoded)?
    };
    if let Some(owner) = access.as_deref_mut() {
        owner.ensure_part(files, document).map_err(Error)?;
    }
    let session = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?;
    let snapshot = session.snapshot();
    if let Some(id) = args.id {
        let feature = snapshot
            .work_geometry
            .get(FeatureId(id))
            .map_err(|_| Error(format!("features.perf id {id}: expected an existing feature")))?;
        return crate::encode(&FeaturePerfEntry {
            id,
            name: feature.name().into(),
            kind: feature.definition().kind().into(),
            perf: session.current_feature_perf(FeatureId(id)),
        });
    }
    if let Some(name) = args.name {
        let feature = snapshot
            .work_geometry
            .features()
            .iter()
            .find(|feature| feature.name() == name)
            .ok_or_else(|| {
                Error(format!(
                    "features.perf name {name:?}: expected an existing feature"
                ))
            })?;
        return crate::encode(&FeaturePerfEntry {
            id: feature.id().0,
            name: feature.name().into(),
            kind: feature.definition().kind().into(),
            perf: session.current_feature_perf(feature.id()),
        });
    }
    let features = snapshot
        .work_geometry
        .features()
        .iter()
        .map(|feature| FeaturePerfEntry {
            id: feature.id().0,
            name: feature.name().into(),
            kind: feature.definition().kind().into(),
            perf: session.current_feature_perf(feature.id()),
        })
        .collect();
    crate::encode(&FeaturePerfListResult { features })
}
