// SPDX-License-Identifier: GPL-2.0-only
use crate::sketch::SketchEntityId;
use std::collections::BTreeSet;

/// Boundary inclusion rule for a rectangular sketch pattern.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SketchPatternBoundaryInclusion {
    #[default]
    Geometry,
    Centroids,
    OccurrenceBasePoints,
}

/// Optional boundary-fill configuration for a rectangular sketch pattern.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchRectangularPatternBoundary {
    /// Selected closed boundary regions (each is a circle or a closed loop of lines).
    #[serde(default)]
    pub regions: Vec<Vec<SketchEntityId>>,
    #[serde(default)]
    pub inclusion: SketchPatternBoundaryInclusion,
    /// Optional seed base point in sketch coordinates (cm) for `OccurrenceBasePoints`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_point: Option<[f64; 2]>,
    /// Optional seed point entity ID for the occurrence base point.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_point_entity: Option<SketchEntityId>,
}

/// Extended rectangular sketch pattern options; default preserves legacy serialized recipes.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchRectangularPatternOptions {
    #[serde(default)]
    pub symmetric: [bool; 2],
    #[serde(default)]
    pub direction2_enabled: bool,
    /// Authored fractional counts (e.g. `2.5`) retained for editor display and fitted preview.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count_values: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary: Option<SketchRectangularPatternBoundary>,
    /// Grid indices excluded by boundary inclusion rules.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub boundary_excluded: BTreeSet<[u32; 2]>,
}

impl SketchRectangularPatternOptions {
    /// Return whether all rectangular pattern options match their default values.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Signed step index for an axis; index `0` is always the seed (`0`).
pub fn axis_step_index(index: u32, count: u32, symmetric: bool) -> i32 {
    if !symmetric || index == 0 {
        return index as i32;
    }
    let half_pos = count / 2;
    if index <= half_pos {
        index as i32
    } else {
        -((index - half_pos) as i32)
    }
}

/// Scalar multiplier along one axis for `index`, supporting fitted, symmetric, and fractional preview.
pub fn axis_factor(
    index: u32,
    count: u32,
    fitted: bool,
    symmetric: bool,
    preview_count: Option<f64>,
) -> f64 {
    let k = f64::from(axis_step_index(index, count, symmetric));
    if fitted && count > 1 {
        let denom = preview_count
            .filter(|&c| c > 1.0 && c.is_finite())
            .map_or_else(|| f64::from(count - 1), |c| c - 1.0);
        k / denom
    } else {
        k
    }
}
