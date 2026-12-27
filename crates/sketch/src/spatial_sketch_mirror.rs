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
        let selected = self.unique_selected_lines(line_ids);
        if selected.is_empty() {
            return Ok(None);
        }
        let mut next = self.clone();
        match self.append_mirrored_lines(&selected, plane, &mut next, &mut alloc_id)? {
            Some(ids) if !ids.is_empty() => Ok(Some((next.rebuild_core_validated()?, ids))),
            _ => Ok(None),
        }
    }

    fn unique_selected_lines(&self, line_ids: &[SketchEntityId]) -> Vec<SpatialSketchLine> {
        let mut seen = BTreeSet::new();
        line_ids
            .iter()
            .filter(|&&id| seen.insert(id))
            .filter_map(|&id| self.line(id).copied())
            .collect()
    }

    fn append_mirrored_lines(
        &self,
        selected: &[SpatialSketchLine],
        plane: SpatialMirrorPlane,
        next: &mut Self,
        alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
    ) -> Result<Option<Vec<SketchEntityId>>, String> {
        let mut point_map = BTreeMap::new();
        let mut created = Vec::new();
        for &src in selected {
            let Some((m0, m1)) = self.mirrored_line_endpoints(src, plane) else {
                return Ok(None);
            };
            if let Some(id) =
                Self::push_mirrored_line(src, (m0, m1), &mut point_map, next, alloc_id)?
            {
                created.push(id);
            }
        }
        Ok(Some(created))
    }

    fn push_mirrored_line(
        src: SpatialSketchLine,
        (m0, m1): ([f64; 3], [f64; 3]),
        point_map: &mut BTreeMap<SketchEntityId, SketchEntityId>,
        next: &mut Self,
        alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
    ) -> Result<Option<SketchEntityId>, String> {
        if dist_sq3(m0, m1) <= COINCIDENT_EPS * COINCIDENT_EPS {
            return Ok(None);
        }
        let id0 = mirrored_point_id(src.endpoints[0], m0, point_map, &mut next.points, alloc_id)?;
        let id1 = mirrored_point_id(src.endpoints[1], m1, point_map, &mut next.points, alloc_id)?;
        let id = alloc_id()?;
        next.lines.push(SpatialSketchLine {
            id,
            endpoints: [id0, id1],
            construction: src.construction,
        });
        Ok(Some(id))
    }

    fn mirrored_line_endpoints(
        &self,
        src: SpatialSketchLine,
        plane: SpatialMirrorPlane,
    ) -> Option<([f64; 3], [f64; 3])> {
        let (p0, p1) = (self.point(src.endpoints[0])?, self.point(src.endpoints[1])?);
        Some((
            mirror_point_across_plane(p0.position, plane)?,
            mirror_point_across_plane(p1.position, plane)?,
        ))
    }
}

fn mirrored_point_id(
    src_id: SketchEntityId,
    pos: [f64; 3],
    map: &mut BTreeMap<SketchEntityId, SketchEntityId>,
    points: &mut Vec<SpatialSketchPoint>,
    alloc_id: &mut impl FnMut() -> Result<SketchEntityId, String>,
) -> Result<SketchEntityId, String> {
    if let Some(&existing) = map.get(&src_id) {
        return Ok(existing);
    }
    let id = alloc_id()?;
    points.push(SpatialSketchPoint { id, position: pos });
    map.insert(src_id, id);
    Ok(id)
}

fn dist_sq3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}
