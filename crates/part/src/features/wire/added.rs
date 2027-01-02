// SPDX-License-Identifier: GPL-2.0-only
//! The reply of `features.add`, and the outputs of a feature that measures its result (#4405).

use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::FeatureId,
    features::{
        surfacing_slices::{
            achieved::surface_report, contour::report::section_report,
            surface_curve::report::curve_report, zero_transforms::transforms_report,
        },
        wire_helpers::wire_err,
        wire_surfacing::build_feature_outputs,
    },
};
use oblikovati_api::wire::{FeatureInfo, FeatureOutputs, SurfaceReport};
use oblikovati_foundation::DomainError;
use serde::Serialize;
use std::cell::OnceCell;

pub(super) fn refuse_wrapped(doc: &mut PartDocument, id: FeatureId, health: String) -> DomainError {
    let _ = doc.delete_feature(id);
    wire_err("wrapped cylinder extrude", health)
}

pub(super) fn added_feature_reply(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
    name: String,
    kind: String,
) -> AddedFeatureReply {
    let health = evaluated.feature_health_summary(id);
    AddedFeatureReply {
        feature: name.clone(),
        bodies: evaluated.body_count(),
        healthy: health.is_empty(),
        reason: health.clone(),
        outputs: measured_outputs(doc, evaluated, id),
        info: active_feature_info(id, name, kind, health),
    }
}

/// The reply of `features.add`; add-ins read `healthy` to know that the kernel made the feature.
#[derive(Serialize)]
pub(super) struct AddedFeatureReply {
    #[serde(flatten)]
    info: FeatureInfo,
    feature: String,
    bodies: usize,
    healthy: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    outputs: Option<Box<FeatureOutputs>>,
}

/// The outputs of a feature that measured its result (#4405).
pub(super) fn measured_outputs(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Option<Box<FeatureOutputs>> {
    if !evaluated.feature_health_summary(id).is_empty() || doc.feature_suppressed(id).ok()? {
        return None;
    }
    // A mesh has millions of keys and no report, thus only a report makes the keys.
    let made = OnceCell::new();
    let outputs = || made.get_or_init(|| build_feature_outputs(id, evaluated));
    let edge_keys = || outputs().edge_keys.as_deref().unwrap_or_default();
    let report = section_report(doc, evaluated, id, edge_keys);
    let report = report.or_else(|| other_report(doc, evaluated, id))?;
    Some(Box::new(FeatureOutputs {
        surface_report: Some(Box::new(report)),
        ..outputs().clone()
    }))
}

fn other_report(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Option<SurfaceReport> {
    curve_report(doc, evaluated, id)
        .or_else(|| transforms_report(doc, evaluated, id))
        .or_else(|| surface_report(doc, evaluated, id))
}

fn active_feature_info(id: FeatureId, name: String, kind: String, health: String) -> FeatureInfo {
    FeatureInfo {
        id: id.0,
        name,
        kind,
        suppressed: false,
        health,
    }
}
