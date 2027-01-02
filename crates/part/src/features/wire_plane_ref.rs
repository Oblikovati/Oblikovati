// SPDX-License-Identifier: GPL-2.0-only
//! Uniform origin-plane and custom work-plane resolution for Part wire handlers.

use crate::{
    document::PartDocument,
    feature::{FeatureId, hole::HoleOriginPlane},
    features::{wire_helpers::wire_err, wire_index::WorkList},
};
use oblikovati_foundation::DomainError;

/// Resolved plane reference accepted by Part feature wire handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResolvedPlaneRef {
    Origin(HoleOriginPlane),
    WorkPlane(FeatureId),
}

/// Resolve an origin plane (`XY`/`XZ`/`YZ`, `origin/plane/...`) or custom work plane
/// (`plane/<id>`, a wire index, or custom work-plane name).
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
    if let Ok(index) = trimmed.parse::<i64>() {
        return WorkList::Planes.feature_at(doc, index).ok();
    }
    let lower = trimmed.to_ascii_lowercase();
    let prefixes = ["plane/", "plane:", "workplane:"];
    let identity = prefixes.iter().find_map(|text| lower.strip_prefix(text));
    if let Some(identity) = identity.and_then(|text| text.parse().ok()) {
        let feature = doc.features().get(FeatureId(identity)).ok()?;
        return (feature.definition().kind() == "work-plane").then(|| feature.id());
    }
    doc.features()
        .features()
        .iter()
        .find(|f| f.definition().kind() == "work-plane" && f.name().eq_ignore_ascii_case(trimmed))
        .map(|f| f.id())
}

impl PartDocument {
    /// The reference text of the work plane at a wire index, such as `origin/plane/xy` or `plane/7`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let id = DocumentId::new(1).unwrap();
    /// let doc = PartDocument::new(id, "Part1");
    /// assert_eq!(doc.work_plane_reference(2).unwrap(), "origin/plane/xy");
    /// assert!(doc.work_plane_reference(3).is_err());
    /// ```
    pub fn work_plane_reference(&self, index: i64) -> Result<String, DomainError> {
        Ok(match plane_at_index(self, index)? {
            ResolvedPlaneRef::Origin(plane) => origin_plane_ref(plane).to_owned(),
            ResolvedPlaneRef::WorkPlane(id) => format!("plane/{}", id.0),
        })
    }
}

/// The plane at a wire index. The first three are the origin planes, in the order of the list.
pub(crate) fn plane_at_index(
    doc: &PartDocument,
    index: i64,
) -> Result<ResolvedPlaneRef, DomainError> {
    let origin = [
        HoleOriginPlane::Yz,
        HoleOriginPlane::Xz,
        HoleOriginPlane::Xy,
    ];
    let place = usize::try_from(index).ok();
    if let Some(plane) = place.and_then(|place| origin.get(place)) {
        return Ok(ResolvedPlaneRef::Origin(*plane));
    }
    let feature = WorkList::Planes.feature_at(doc, index)?;
    Ok(ResolvedPlaneRef::WorkPlane(feature))
}

#[cfg(test)]
#[path = "wire_plane_ref_tests.rs"]
mod tests;
