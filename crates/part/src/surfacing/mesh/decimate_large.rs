// SPDX-License-Identifier: GPL-2.0-only
//! Fast O(T) spatial vertex-clustering decimation for large triangle meshes
//! (e.g., 1,000,000-triangle scan meshes; Milestone M49 Step 9B, #4258).

use super::io::TriangleMesh;
use std::collections::BTreeMap;

/// Decimate a large triangle mesh toward `target_triangles` using Rossignac-Borrel uniform
/// spatial vertex clustering, preserving surface shape by placing each clustered vertex at the
/// centroid of its cell's original vertices.
pub(crate) fn decimate_mesh_spatial_clustering(
    mesh: &TriangleMesh,
    target_triangles: usize,
) -> TriangleMesh {
    let orig_tris = mesh.triangles.len();
    if orig_tris <= target_triangles || target_triangles == 0 {
        return mesh.clone();
    }
    let Some((lo, hi)) = mesh.bounding_box() else {
        return mesh.clone();
    };
    let area = mesh.surface_area();
    if area <= crate::tolerances::SQUARED_LENGTH_TOL {
        return mesh.clone();
    }

    // For a triangulated 2D manifold in 3D, each occupied grid cell of edge h covers ~h^2 area
    // and yields ~2 triangles, so h ≈ sqrt(2 * area / target_triangles).
    let mut cell = (2.0 * area / (target_triangles as f64))
        .sqrt()
        .max(crate::tolerances::DIRECTION_TOL);
    let mut best = cluster_pass(mesh, lo, hi, cell);

    // One quick refinement pass if the triangle count deviated by more than 12% from target.
    let actual = best.triangles.len();
    if actual > 0 {
        let ratio = (actual as f64) / (target_triangles as f64);
        if !(0.88..=1.12).contains(&ratio) {
            cell *= ratio.sqrt();
            let refined = cluster_pass(mesh, lo, hi, cell);
            if !refined.triangles.is_empty()
                && refined.triangles.len().abs_diff(target_triangles)
                    < best.triangles.len().abs_diff(target_triangles)
            {
                best = refined;
            }
        }
    }
    best
}

fn cluster_pass(mesh: &TriangleMesh, lo: [f64; 3], hi: [f64; 3], cell: f64) -> TriangleMesh {
    let inv = 1.0 / cell;
    let nx = (((hi[0] - lo[0]) * inv).floor() as usize) + 1;
    let ny = (((hi[1] - lo[1]) * inv).floor() as usize) + 1;
    let nz = (((hi[2] - lo[2]) * inv).floor() as usize) + 1;
    let total_cells = (nx as u128)
        .saturating_mul(ny as u128)
        .saturating_mul(nz as u128);

    let v_count = mesh.vertices.len();
    let mut remap = vec![0usize; v_count];
    let mut sums: Vec<[f64; 3]> = Vec::new();
    let mut counts: Vec<u32> = Vec::new();

    if total_cells <= 8_000_000 {
        let mut grid = vec![u32::MAX; total_cells as usize];
        let stride_y = nx;
        let stride_z = nx * ny;
        for (vi, &p) in mesh.vertices.iter().enumerate() {
            let ix = (((p[0] - lo[0]) * inv).floor() as usize).min(nx - 1);
            let iy = (((p[1] - lo[1]) * inv).floor() as usize).min(ny - 1);
            let iz = (((p[2] - lo[2]) * inv).floor() as usize).min(nz - 1);
            let flat = ix + iy * stride_y + iz * stride_z;
            let rep = if grid[flat] == u32::MAX {
                let id = sums.len();
                grid[flat] = id as u32;
                sums.push(p);
                counts.push(1);
                id
            } else {
                let id = grid[flat] as usize;
                sums[id][0] += p[0];
                sums[id][1] += p[1];
                sums[id][2] += p[2];
                counts[id] += 1;
                id
            };
            remap[vi] = rep;
        }
    } else {
        let mut grid: BTreeMap<(i64, i64, i64), usize> = BTreeMap::new();
        for (vi, &p) in mesh.vertices.iter().enumerate() {
            let key = (
                ((p[0] - lo[0]) * inv).floor() as i64,
                ((p[1] - lo[1]) * inv).floor() as i64,
                ((p[2] - lo[2]) * inv).floor() as i64,
            );
            let rep = match grid.get(&key) {
                Some(&id) => {
                    sums[id][0] += p[0];
                    sums[id][1] += p[1];
                    sums[id][2] += p[2];
                    counts[id] += 1;
                    id
                }
                None => {
                    let id = sums.len();
                    grid.insert(key, id);
                    sums.push(p);
                    counts.push(1);
                    id
                }
            };
            remap[vi] = rep;
        }
    }

    let vertices: Vec<[f64; 3]> = sums
        .into_iter()
        .zip(counts)
        .map(|(s, c)| {
            let inv_c = 1.0 / (c as f64);
            [s[0] * inv_c, s[1] * inv_c, s[2] * inv_c]
        })
        .collect();

    let mut triangles = Vec::with_capacity(mesh.triangles.len() / 4);
    for &[a, b, c] in &mesh.triangles {
        let (ra, rb, rc) = (remap[a], remap[b], remap[c]);
        if ra != rb && rb != rc && rc != ra {
            triangles.push([ra, rb, rc]);
        }
    }

    TriangleMesh {
        vertices,
        triangles,
    }
}
