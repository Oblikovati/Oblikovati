// SPDX-License-Identifier: GPL-2.0-only
//! The measured results of a surface tool for the wire: `FeatureOutputs.surfaceReport` (#4405).
//! A value that the feature did not measure is absent, because zero is a measured value.
use super::achieved::{current_operation, is_measured, joint, largest_distance, reached, source};
use crate::{
    document::PartDocument,
    feature::{FeatureId, surfacing_feature::SurfacingOperation},
    surfacing::{
        ContinuityOrder,
        align_rebuild::surface_align::SurfaceEdgeContinuityReport,
        fillets_blends::{SurfaceFilletSpec, measured_radius_stations},
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_api::wire::{RadiusStationReport, SurfaceAlignmentReport, SurfaceReport};

const MM_PER_CM: f64 = 10.0;

/// The report of a feature that measures its result.
///
/// # Example
/// `let deviation = surface_report(doc, id).and_then(|report| report.max_deviation);`
pub(crate) fn surface_report(doc: &PartDocument, id: FeatureId) -> Option<SurfaceReport> {
    let current = current_operation(doc, id, is_reported)?;
    if let SurfacingOperation::SurfaceFillet { spec } = &current {
        return fillet_report(spec);
    }
    let result = current.build_patch().ok()?;
    let deviation = source(&current).map(|source| largest_distance(source, &result));
    Some(SurfaceReport {
        max_deviation: deviation.map(Box::new),
        alignment: alignment(&current, &result).map(Box::new),
        ..SurfaceReport::default()
    })
}

fn is_reported(operation: &SurfacingOperation) -> bool {
    is_measured(operation) || matches!(operation, SurfacingOperation::SurfaceFillet { .. })
}

/// The report uses cm, and the joint gives its gap in mm.
fn alignment(
    operation: &SurfacingOperation,
    result: &NurbsSurfacePatch,
) -> Option<SurfaceAlignmentReport> {
    let SurfacingOperation::AlignSurface { continuity, .. } = operation else {
        return None;
    };
    let found = joint(operation, result)?;
    Some(alignment_of(contract_continuity(*continuity), &found))
}

pub(super) fn alignment_of(
    requested: &str,
    found: &SurfaceEdgeContinuityReport,
) -> SurfaceAlignmentReport {
    SurfaceAlignmentReport {
        requested: requested.into(),
        achieved: reached(found).to_lowercase(),
        max_g0_gap: found.max_position_gap_mm / MM_PER_CM,
        max_g1_angle_deg: found.max_tangent_angle_deg,
        max_g2_curv_diff: found.max_curvature_rel_err,
        max_g3_rate_diff: Some(Box::new(found.max_curvature_rate_rel_err)),
        ..SurfaceAlignmentReport::default()
    }
}

fn contract_continuity(order: ContinuityOrder) -> &'static str {
    match order {
        ContinuityOrder::G0Position => "g0",
        ContinuityOrder::G1Tangent => "g1",
        ContinuityOrder::G2Curvature => "g2",
        ContinuityOrder::G3CurvatureRate => "g3",
        _ => "none",
    }
}

/// Only a circular section has a radius.
fn fillet_report(spec: &SurfaceFilletSpec) -> Option<SurfaceReport> {
    let stations = measured_radius_stations(spec)?;
    let stations = stations
        .into_iter()
        .map(|(position, radius)| RadiusStationReport { position, radius });
    Some(SurfaceReport {
        radius_stations: Some(stations.collect()),
        ..SurfaceReport::default()
    })
}
