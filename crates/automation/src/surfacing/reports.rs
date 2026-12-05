// SPDX-License-Identifier: GPL-2.0-only
//! Optional surfacing feedback reports (`alignReport`, `trimReport`, `fairReport`,
//! `rebuildReport`) attached to `features.add` responses (Gaps 20, 25, 28; #4253, #4254).

use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId, surfacing_feature::SurfacingOperation, work_geometry::WorkGeometryDefinition,
    },
    surfacing::{
        align_rebuild::{
            align_surface_edge_with_report, fair_surface_with_report, rebuild_surface_with_report,
        },
        trim_extend::compute_trim_report,
    },
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{
    TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver,
};
use serde_json::Value;

/// Attach optional `alignReport` (for `alignSurface`) or `trimReport` (for `trimSurface`) to a
/// committed `features.add` JSON response without breaking existing typed callers.
pub(super) fn attach_surfacing_report<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    document: u64,
    encoded: Vec<u8>,
) -> Result<Vec<u8>, Error> {
    let Ok(session) = files.workspace().session(document) else {
        return Ok(encoded);
    };
    let Ok(mut value) = serde_json::from_slice::<Value>(&encoded) else {
        return Ok(encoded);
    };
    let Some(obj) = value.as_object_mut() else {
        return Ok(encoded);
    };
    let Some(id) = obj.get("id").and_then(Value::as_u64) else {
        return Ok(encoded);
    };
    let Ok(feature) = session.snapshot().work_geometry.get(FeatureId(id)) else {
        return Ok(encoded);
    };
    let WorkGeometryDefinition::Surfacing(def) = feature.definition() else {
        return Ok(encoded);
    };

    match def.operation() {
        SurfacingOperation::AlignSurface {
            master_surface,
            master_edge,
            slave_surface,
            slave_edge,
            continuity,
            options,
            ..
        } => {
            if let Ok((_, report)) = align_surface_edge_with_report(
                master_surface,
                *master_edge,
                slave_surface,
                *slave_edge,
                *continuity,
                options.unwrap_or_default(),
            ) && let Ok(report_json) = serde_json::to_value(report)
            {
                obj.insert("alignReport".into(), report_json);
                return serde_json::to_vec(&value).map_err(|cause| Error(cause.to_string()));
            }
        }
        op @ SurfacingOperation::TrimSurface { .. } => {
            if let Ok(body) = op.build_body_model() {
                let report = compute_trim_report(&body);
                if let Ok(report_json) = serde_json::to_value(report) {
                    obj.insert("trimReport".into(), report_json);
                    return serde_json::to_vec(&value).map_err(|cause| Error(cause.to_string()));
                }
            }
        }
        SurfacingOperation::FairSurface {
            base_surface,
            smoothing_factor,
            iterations,
            lock_boundary,
            smooth_u,
            smooth_v,
            edge_influence,
        } => {
            if let Ok((_, report)) = fair_surface_with_report(
                base_surface,
                *smoothing_factor,
                *iterations,
                *lock_boundary,
                *smooth_u,
                *smooth_v,
                *edge_influence,
            ) && let Ok(report_json) = serde_json::to_value(report)
            {
                obj.insert("fairReport".into(), report_json);
                return serde_json::to_vec(&value).map_err(|cause| Error(cause.to_string()));
            }
        }
        SurfacingOperation::RebuildSurface {
            base_surface,
            u_degree,
            v_degree,
            u_spans,
            v_spans,
            non_rational,
            max_deviation,
        } => {
            if let Ok((_, report)) = rebuild_surface_with_report(
                base_surface,
                *u_degree,
                *v_degree,
                *u_spans,
                *v_spans,
                *non_rational,
                *max_deviation,
            ) && let Ok(report_json) = serde_json::to_value(report)
            {
                obj.insert("rebuildReport".into(), report_json);
                return serde_json::to_vec(&value).map_err(|cause| Error(cause.to_string()));
            }
        }
        _ => {}
    }

    Ok(encoded)
}
