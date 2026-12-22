// SPDX-License-Identifier: GPL-2.0-only
//! Uniform origin-plane and custom work-plane resolution for Part wire handlers.

use crate::{
    document::PartDocument,
    feature::{FeatureId, hole::HoleOriginPlane},
    features::wire_helpers::wire_err,
};
use oblikovati_foundation::DomainError;

/// Resolved plane reference accepted by Part feature wire handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResolvedPlaneRef {
    Origin(HoleOriginPlane),
    WorkPlane(FeatureId),
}

/// Resolve an origin plane (`XY`/`XZ`/`YZ`, `origin/plane/...`) or custom work plane
/// (`plane/<id>`, numeric work-plane id/index, or custom work-plane name).
pub(crate) fn resolve_origin_or_work_plane(
    doc: &PartDocument,
    raw: &str,
    subject: &str,
) -> Result<ResolvedPlaneRef, DomainError> {
    let trimmed = raw.trim();
    if let Some(origin) = parse_origin_plane_name(trimmed) {
        return Ok(ResolvedPlaneRef::Origin(origin));
    }
    if let Some(id) = find_work_plane_by_ref_or_name(doc, trimmed) {
        return Ok(ResolvedPlaneRef::WorkPlane(id));
    }
    Err(wire_err(
        format!("{subject} {trimmed:?}"),
        "origin plane (XY, XZ, YZ, origin/plane/...) or existing work plane (plane/<id>, index, or name)",
    ))
}

/// Resolve a numeric work-plane feature ID or 0-based work-plane index on `doc`.
pub(crate) fn resolve_work_plane_id(
    doc: &PartDocument,
    index_or_id: u64,
    subject: &str,
) -> Result<FeatureId, DomainError> {
    find_work_plane_by_number(doc, index_or_id).ok_or_else(|| {
        wire_err(
            format!("{subject} {index_or_id}"),
            "existing work plane id or index",
        )
    })
}

/// The reference text of an origin plane.
pub(crate) fn origin_plane_ref(plane: HoleOriginPlane) -> &'static str {
    match plane {
        HoleOriginPlane::Xy => "origin/plane/xy",
        HoleOriginPlane::Xz => "origin/plane/xz",
        HoleOriginPlane::Yz => "origin/plane/yz",
    }
}

fn parse_origin_plane_name(raw: &str) -> Option<HoleOriginPlane> {
    match raw.to_ascii_lowercase().as_str() {
        "xy" | "xy plane" | "origin/plane/xy" => Some(HoleOriginPlane::Xy),
        "xz" | "xz plane" | "origin/plane/xz" => Some(HoleOriginPlane::Xz),
        "yz" | "yz plane" | "origin/plane/yz" => Some(HoleOriginPlane::Yz),
        _ => None,
    }
}

fn find_work_plane_by_ref_or_name(doc: &PartDocument, trimmed: &str) -> Option<FeatureId> {
    let lower = trimmed.to_ascii_lowercase();
    let numeric = lower
        .strip_prefix("plane/")
        .or_else(|| lower.strip_prefix("plane:"))
        .or_else(|| lower.strip_prefix("workplane:"))
        .unwrap_or(&lower);
    if let Ok(num) = numeric.parse::<u64>() {
        return find_work_plane_by_number(doc, num);
    }
    doc.features()
        .features()
        .iter()
        .find(|f| f.definition().kind() == "work-plane" && f.name().eq_ignore_ascii_case(trimmed))
        .map(|f| f.id())
}

fn find_work_plane_by_number(doc: &PartDocument, num: u64) -> Option<FeatureId> {
    if let Ok(feat) = doc.features().get(FeatureId(num))
        && feat.definition().kind() == "work-plane"
    {
        return Some(feat.id());
    }
    let idx = usize::try_from(num).ok()?;
    doc.features()
        .features()
        .iter()
        .filter(|f| f.definition().kind() == "work-plane")
        .nth(idx)
        .map(|f| f.id())
}
