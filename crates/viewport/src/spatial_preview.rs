// SPDX-License-Identifier: GPL-2.0-only

/// Transient world-space presentation for a spatial sketch edit.
/// Example: a proposed point and the segments affected by moving it.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportSpatialPreview {
    pub points: Vec<[f64; 3]>,
    pub segments: Vec<[[f64; 3]; 2]>,
}
