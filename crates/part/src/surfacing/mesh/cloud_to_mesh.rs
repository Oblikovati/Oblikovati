// SPDX-License-Identifier: GPL-2.0-only
//! Point-cloud tolerance estimation and 2.5D Delaunay triangulation for Cloud-to-Mesh
//! (Milestone M49, #4258, #4261).

use super::{
    MeshError,
    io::{PointCloud3D, TriangleMesh},
    repair::weld_duplicate_vertices,
};
use crate::surfacing::primary_surfaces::{vec_cross, vec_dot, vec_norm, vec_normalize, vec_sub};
use serde::{Deserialize, Serialize};

/// Configuration for converting a 3D point cloud into a triangle mesh.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudToMeshOptions {
    /// Vertices closer than this distance are welded (`0.0` disables welding).
    pub vertex_tolerance: f64,
    /// Maximum 3D triangle edge length allowed (`<= 0.0` disables edge-length filtering).
    pub grouping_tolerance: f64,
    /// When `true`, triangle winding is oriented consistently against the cloud's fitted normal.
    pub unify_normals: bool,
    /// Maximum boundary edge count eligible for automatic hole filling.
    pub max_hole_edges: usize,
}

impl Default for CloudToMeshOptions {
    fn default() -> Self {
        Self {
            vertex_tolerance: 0.0,
            grouping_tolerance: 2.0,
            unify_normals: true,
            max_hole_edges: 50,
        }
    }
}

/// Estimated tolerances derived from a point cloud's median nearest-neighbor spacing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EstimatedCloudTolerances {
    pub median_spacing: f64,
    pub vertex_tolerance: f64,
    pub grouping_tolerance: f64,
}

/// Derive vertex and grouping tolerances from a known median point spacing (`0.5 * s`, `4.0 * s`).
pub fn estimate_cloud_tolerances_from_spacing(
    median_spacing: f64,
) -> Result<EstimatedCloudTolerances, MeshError> {
    if !median_spacing.is_finite() || median_spacing <= 0.0 {
        return Err(MeshError::InvalidParameter(format!(
            "median_spacing must be finite and > 0, got {median_spacing}"
        )));
    }
    Ok(EstimatedCloudTolerances {
        median_spacing,
        vertex_tolerance: 0.5 * median_spacing,
        grouping_tolerance: 4.0 * median_spacing,
    })
}

/// Estimate vertex and grouping tolerances directly from `cloud` using its median
/// nearest-neighbor Euclidean spacing.
pub fn estimate_cloud_tolerances(
    cloud: &PointCloud3D,
) -> Result<EstimatedCloudTolerances, MeshError> {
    if cloud.points.len() < 2 {
        return Err(MeshError::InvalidMesh(
            "point cloud needs at least 2 points to estimate tolerances".into(),
        ));
    }
    let mut nearest = Vec::with_capacity(cloud.points.len());
    for (i, &p) in cloud.points.iter().enumerate() {
        let mut best_sq = f64::INFINITY;
        for (j, &q) in cloud.points.iter().enumerate() {
            if i == j {
                continue;
            }
            let d = vec_sub(q, p);
            let sq = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if sq < best_sq {
                best_sq = sq;
            }
        }
        if !best_sq.is_finite() || best_sq <= 0.0 {
            continue;
        }
        nearest.push(best_sq.sqrt());
    }
    if nearest.is_empty() {
        return Err(MeshError::InvalidMesh(
            "point cloud contains only coincident points".into(),
        ));
    }
    nearest.sort_by(|a, b| a.total_cmp(b));
    let mid = nearest.len() / 2;
    let median = if nearest.len() % 2 == 1 {
        nearest[mid]
    } else {
        0.5 * (nearest[mid - 1] + nearest[mid])
    };
    estimate_cloud_tolerances_from_spacing(median)
}

/// Triangulate a 3D point cloud into a `TriangleMesh` via 2.5D Bowyer-Watson Delaunay
/// triangulation on the cloud's dominant tangent plane, with optional edge-length filtering,
/// vertex welding, and normal unification.
pub fn triangulate_point_cloud(
    cloud: &PointCloud3D,
    options: &CloudToMeshOptions,
) -> Result<TriangleMesh, MeshError> {
    if cloud.points.len() < 3 {
        return Err(MeshError::InvalidMesh(
            "point cloud needs at least 3 points to triangulate".into(),
        ));
    }
    if !options.vertex_tolerance.is_finite() || options.vertex_tolerance < 0.0 {
        return Err(MeshError::InvalidParameter(format!(
            "vertex_tolerance must be finite and >= 0, got {}",
            options.vertex_tolerance
        )));
    }
    if !options.grouping_tolerance.is_finite() || options.grouping_tolerance < 0.0 {
        return Err(MeshError::InvalidParameter(format!(
            "grouping_tolerance must be finite and >= 0, got {}",
            options.grouping_tolerance
        )));
    }

    let (origin, u_axis, v_axis, normal) = dominant_plane_frame(&cloud.points);
    let pts_2d: Vec<[f64; 2]> = cloud
        .points
        .iter()
        .map(|&p| {
            let d = vec_sub(p, origin);
            [vec_dot(d, u_axis), vec_dot(d, v_axis)]
        })
        .collect();

    let mut tris = bowyer_watson_2d(&pts_2d)?;
    if options.grouping_tolerance > 0.0 {
        let max_len = options.grouping_tolerance;
        tris.retain(|&[a, b, c]| {
            let pa = cloud.points[a];
            let pb = cloud.points[b];
            let pc = cloud.points[c];
            vec_norm(vec_sub(pb, pa)) <= max_len
                && vec_norm(vec_sub(pc, pb)) <= max_len
                && vec_norm(vec_sub(pa, pc)) <= max_len
        });
    }
    if options.unify_normals {
        for tri in &mut tris {
            let pa = cloud.points[tri[0]];
            let pb = cloud.points[tri[1]];
            let pc = cloud.points[tri[2]];
            let n = vec_cross(vec_sub(pb, pa), vec_sub(pc, pa));
            if vec_dot(n, normal) < 0.0 {
                tri.swap(1, 2);
            }
        }
    }

    let raw = TriangleMesh::new(cloud.points.clone(), tris)?;
    if options.vertex_tolerance > 0.0 {
        weld_duplicate_vertices(&raw, options.vertex_tolerance)
    } else {
        Ok(raw)
    }
}

/// Choose an orthonormal `(origin, u, v, normal)` frame aligned with the two coordinate axes
/// of largest bounding-box extent so planar or gently curved scan panels project cleanly.
fn dominant_plane_frame(points: &[[f64; 3]]) -> ([f64; 3], [f64; 3], [f64; 3], [f64; 3]) {
    let mut lo = points[0];
    let mut hi = points[0];
    let mut sum = [0.0; 3];
    for &p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
            sum[k] += p[k];
        }
    }
    let inv = 1.0 / (points.len() as f64);
    let centroid = [sum[0] * inv, sum[1] * inv, sum[2] * inv];
    let extents = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let min_axis = if extents[0] <= extents[1] && extents[0] <= extents[2] {
        0
    } else if extents[1] <= extents[2] {
        1
    } else {
        2
    };
    let (u, v, n) = match min_axis {
        0 => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        1 => ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        _ => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    };
    let normal = vec_normalize(n).unwrap_or([0.0, 0.0, 1.0]);
    (centroid, u, v, normal)
}

/// 2D Bowyer-Watson Delaunay triangulation returning CCW triangles indexed into `pts`.
fn bowyer_watson_2d(pts: &[[f64; 2]]) -> Result<Vec<[usize; 3]>, MeshError> {
    let n = pts.len();
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &[x, y] in pts {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let dx = (max_x - min_x).max(1.0);
    let dy = (max_y - min_y).max(1.0);
    let dmax = dx.max(dy);
    let mid_x = 0.5 * (min_x + max_x);
    let mid_y = 0.5 * (min_y + max_y);

    let mut all = pts.to_vec();
    all.push([mid_x - 20.0 * dmax, mid_y - dmax]);
    all.push([mid_x, mid_y + 20.0 * dmax]);
    all.push([mid_x + 20.0 * dmax, mid_y - dmax]);
    let mut triangles: Vec<[usize; 3]> = vec![[n, n + 1, n + 2]];

    for p_idx in 0..n {
        let p = all[p_idx];
        let mut bad = Vec::new();
        for (ti, &tri) in triangles.iter().enumerate() {
            if point_in_circumcircle(p, all[tri[0]], all[tri[1]], all[tri[2]]) {
                bad.push(ti);
            }
        }
        let mut polygon: Vec<(usize, usize)> = Vec::new();
        for &ti in &bad {
            let [a, b, c] = triangles[ti];
            for (u, v) in [(a, b), (b, c), (c, a)] {
                if let Some(pos) = polygon.iter().position(|&(eu, ev)| eu == v && ev == u) {
                    polygon.swap_remove(pos);
                } else {
                    polygon.push((u, v));
                }
            }
        }
        for &ti in bad.iter().rev() {
            triangles.swap_remove(ti);
        }
        for (u, v) in polygon {
            let mut tri = [u, v, p_idx];
            if orient2d(all[tri[0]], all[tri[1]], all[tri[2]]) < 0.0 {
                tri.swap(1, 2);
            }
            triangles.push(tri);
        }
    }

    triangles.retain(|&[a, b, c]| {
        a < n
            && b < n
            && c < n
            && orient2d(all[a], all[b], all[c]).abs() > 1e-12
    });
    Ok(triangles)
}

fn orient2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn point_in_circumcircle(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let (ax, ay) = (a[0] - p[0], a[1] - p[1]);
    let (bx, by) = (b[0] - p[0], b[1] - p[1]);
    let (cx, cy) = (c[0] - p[0], c[1] - p[1]);
    let det = (ax * ax + ay * ay) * (bx * cy - cx * by)
        - (bx * bx + by * by) * (ax * cy - cx * ay)
        + (cx * cx + cy * cy) * (ax * by - bx * ay);
    let area = orient2d(a, b, c);
    if area > 0.0 { det > 1e-12 } else { det < -1e-12 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimate_tolerances_from_spacing_scales_half_and_four_x() {
        let est = estimate_cloud_tolerances_from_spacing(0.5).expect("valid spacing");
        assert!((est.vertex_tolerance - 0.25).abs() < 1e-12);
        assert!((est.grouping_tolerance - 2.0).abs() < 1e-12);
    }

    #[test]
    fn estimate_tolerances_from_grid_cloud_recovers_spacing() {
        let mut pts = Vec::new();
        for ix in 0..4 {
            for iy in 0..4 {
                pts.push([ix as f64 * 0.5, iy as f64 * 0.5, 0.0]);
            }
        }
        let cloud = PointCloud3D::new(pts).expect("cloud");
        let est = estimate_cloud_tolerances(&cloud).expect("estimated");
        assert!((est.median_spacing - 0.5).abs() < 1e-12);
        assert!((est.vertex_tolerance - 0.25).abs() < 1e-12);
        assert!((est.grouping_tolerance - 2.0).abs() < 1e-12);
    }

    #[test]
    fn triangulate_point_cloud_meshes_curved_panel_with_unified_normals() {
        let mut pts = Vec::new();
        for ix in 0..4 {
            for iy in 0..4 {
                let x = ix as f64 * 2.0;
                let y = iy as f64 * 2.0;
                let z = 0.2 * (x * 0.2).sin();
                pts.push([x, y, z]);
            }
        }
        let cloud = PointCloud3D::new(pts).expect("cloud");
        let est = estimate_cloud_tolerances(&cloud).expect("est");
        let opts = CloudToMeshOptions {
            vertex_tolerance: 0.0,
            grouping_tolerance: est.grouping_tolerance,
            unify_normals: true,
            max_hole_edges: 50,
        };
        let mesh = triangulate_point_cloud(&cloud, &opts).expect("triangulated mesh");
        assert_eq!(mesh.vertices.len(), cloud.points.len());
        assert_eq!(mesh.triangles.len(), 18);
        assert!(mesh.face_normals().iter().all(|n| n[2] > 0.0));
    }
}
