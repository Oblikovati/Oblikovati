// SPDX-License-Identifier: GPL-2.0-only
//! A point of an attached laser scan that a work point follows (#4432).
use crate::feature::work_geometry::WorkGeometryError;

/// The start of the panel text of a scan point.
const CLOUD_ITEM: &str = "cloud:";

/// One point of a scan. The scans are not in the replay of the features, thus the document writes
/// the new place here after each change of a scan.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloudAnchor {
    /// The name of the scan.
    pub cloud: String,
    /// The number of the point in the scan file.
    pub index: usize,
    /// The place in the model, or nothing when the part has no such scan point now.
    pub place: Option<[f64; 3]>,
}

impl CloudAnchor {
    pub(crate) fn resolve(&self) -> Result<[f64; 3], WorkGeometryError> {
        let place = self
            .place
            .filter(|at| at.iter().all(|cell| cell.is_finite()));
        place.ok_or_else(|| {
            let Self { cloud, index, .. } = self;
            WorkGeometryError::BodyReference(format!(
                "point {index} of the point cloud {cloud:?}: expected a scan that the part has now"
            ))
        })
    }

    /// The text of this point in a selection field.
    pub(crate) fn item(&self) -> String {
        cloud_item(&self.cloud, self.index)
    }
}

/// The selection text of a scan point; example: `cloud_item("Cloud1", 7)` is `cloud:7:Cloud1`.
pub(crate) fn cloud_item(cloud: &str, index: usize) -> String {
    format!("{CLOUD_ITEM}{index}:{cloud}")
}

/// The scan and the number in a text of [`cloud_item`]. The name is last, because it can have a colon.
pub(crate) fn cloud_of_item(item: &str) -> Option<(&str, usize)> {
    let (index, cloud) = item.strip_prefix(CLOUD_ITEM)?.split_once(':')?;
    Some((cloud, index.parse().ok()?))
}

#[cfg(test)]
#[path = "cloud_anchor_tests.rs"]
mod tests;
