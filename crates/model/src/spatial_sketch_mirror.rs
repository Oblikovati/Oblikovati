// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch geometry mirroring across origin or work planes.
use super::{SpatialSketch, SpatialSketchLine, SpatialSketchPoint};
use crate::sketch::SketchEntityId;
use std::collections::{BTreeMap, BTreeSet};

const NORMAL_LEN_EPS: f64 = 1e-12;
const COINCIDENT_EPS: f64 = 1e-6;

/// Mirror plane in model space defined by an origin point and a surface normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialMirrorPlane {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
}

impl SpatialMirrorPlane {
    /// Model-space XY origin plane (`z = 0`).
    /// Example: `SpatialMirrorPlane::xy()`.
    pub const fn xy() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        }
    }

    /// Model-space XZ origin plane (`y = 0`).
    /// Example: `SpatialMirrorPlane::xz()`.
    pub const fn xz() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
        }
    }

    /// Model-space YZ origin plane (`x = 0`).
    /// Example: `SpatialMirrorPlane::yz()`.
    pub const fn yz() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        }
    }
}

/// Reflect a 3D point across `plane`.
///
/// Returns `None` when `plane.normal` is degenerate (zero-length or non-finite).
/// Example: `mirror_point_across_plane([-5.0, -2.0, 8.0], SpatialMirrorPlane::yz())`.
pub fn mirror_point_across_plane(point: [f64; 3], plane: SpatialMirrorPlane) -> Option<[f64; 3]> {
    let n = plane.normal;
    let len_sq = n[0] * n[0] + n[1] * n[1] + n[2] * n[2];
    if !len_sq.is_finite() || len_sq <= NORMAL_LEN_EPS {
        return None;
    }
    let inv_len = 1.0 / len_sq.sqrt();
    let unit = [n[0] * inv_len, n[1] * inv_len, n[2] * inv_len];
    let delta = [
        point[0] - plane.origin[0],
        point[1] - plane.origin[1],
        point[2] - plane.origin[2],
    ];
    let signed_dist = delta[0] * unit[0] + delta[1] * unit[1] + delta[2] * unit[2];
    Some([
        point[0] - 2.0 * signed_dist * unit[0],
        point[1] - 2.0 * signed_dist * unit[1],
        point[2] - 2.0 * signed_dist * unit[2],
    ])
}

impl SpatialSketch {
    /// Mirror the selected 3D sketch lines across `plane`, adding mirrored copies to the sketch.
    ///
    /// Returns `Ok(None)` if `line_ids` contains no valid lines in this sketch or if `plane` is degenerate.
    /// Shared endpoints among selected lines remain shared in the mirrored output.
    /// Example: `sketch.mirror_lines(&[line_id], SpatialMirrorPlane::yz(), || Ok(next_id()))`.
    pub fn mirror_lines<F>(
        &self,
        line_ids: &[SketchEntityId],
        plane: SpatialMirrorPlane,
        mut alloc_id: F,
    ) -> Result<Option<(Self, Vec<SketchEntityId>)>, String>
    where
        F: FnMut() -> Result<SketchEntityId, String>,
    {
        if line_ids.is_empty() {
            return Ok(None);
        }
        let mut seen = BTreeSet::new();
        let mut selected_lines = Vec::new();
        for &id in line_ids {
            if seen.insert(id)
                && let Some(line) = self.line(id)
            {
                selected_lines.push(*line);
            }
        }
        if selected_lines.is_empty() {
            return Ok(None);
        }

        let mut points = self.points.clone();
        let mut lines = self.lines.clone();
        let mut mirrored_point_map: BTreeMap<SketchEntityId, SketchEntityId> = BTreeMap::new();
        let mut created_line_ids = Vec::new();

        for src in selected_lines {
            let Some(p0) = self.point(src.endpoints[0]) else {
                continue;
            };
            let Some(p1) = self.point(src.endpoints[1]) else {
                continue;
            };
            let Some(m0) = mirror_point_across_plane(p0.position, plane) else {
                return Ok(None);
            };
            let Some(m1) = mirror_point_across_plane(p1.position, plane) else {
                return Ok(None);
            };
            if dist_sq3(m0, m1) <= COINCIDENT_EPS * COINCIDENT_EPS {
                continue;
            }
            let id0 = match mirrored_point_map.get(&src.endpoints[0]).copied() {
                Some(existing) => existing,
                None => {
                    let id = alloc_id()?;
                    points.push(SpatialSketchPoint { id, position: m0 });
                    mirrored_point_map.insert(src.endpoints[0], id);
                    id
                }
            };
            let id1 = match mirrored_point_map.get(&src.endpoints[1]).copied() {
                Some(existing) => existing,
                None => {
                    let id = alloc_id()?;
                    points.push(SpatialSketchPoint { id, position: m1 });
                    mirrored_point_map.insert(src.endpoints[1], id);
                    id
                }
            };
            let line_id = alloc_id()?;
            lines.push(SpatialSketchLine {
                id: line_id,
                endpoints: [id0, id1],
                construction: src.construction,
            });
            created_line_ids.push(line_id);
        }

        if created_line_ids.is_empty() {
            return Ok(None);
        }

        let updated = Self::build_validated(
            self.id,
            self.name.clone(),
            points,
            lines,
            self.arcs.clone(),
            self.splines.clone(),
            self.center_points.clone(),
            self.helices.clone(),
            self.constraints.clone(),
            self.axis_constraints.clone(),
            self.fix_constraints.clone(),
            self.colinear_constraints.clone(),
            self.equal_constraints.clone(),
            self.parallel_constraints.clone(),
            self.perpendicular_constraints.clone(),
            self.tangent_constraints.clone(),
            self.length_annotations.clone(),
            self.radius_annotations.clone(),
            self.visible,
        )?;
        Ok(Some((updated, created_line_ids)))
    }
}

fn dist_sq3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}
