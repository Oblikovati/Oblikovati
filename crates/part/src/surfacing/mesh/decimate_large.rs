// SPDX-License-Identifier: GPL-2.0-only
//! Fast O(T) spatial vertex-clustering decimation for large triangle meshes
//! (e.g., 1,000,000-triangle scan meshes; Milestone M49 Step 9B, #4258).

use super::{
    decimate_border::hold_border, decimate_flat::without_flat_triangles, io::TriangleMesh,
};
use std::collections::BTreeMap;

/// Decimate a large triangle mesh toward `target_triangles` using Rossignac-Borrel uniform
/// spatial vertex clustering, preserving surface shape by placing each clustered vertex at the
/// centroid of its cell's original vertices.
pub(crate) fn decimate_mesh_spatial_clustering(mesh: &TriangleMesh, target: usize) -> TriangleMesh {
    let area = mesh.surface_area();
    if mesh.triangles.len() <= target
        || target == 0
        || area <= crate::tolerances::SQUARED_LENGTH_TOL
    {
        return mesh.clone();
    }
    let Some((lo, hi)) = mesh.bounding_box() else {
        return mesh.clone();
    };
    let cell = (2.0 * area / (target as f64))
        .sqrt()
        .max(crate::tolerances::DIRECTION_TOL);
    let best = cluster_pass(mesh, lo, hi, cell);
    refine_cluster_pass(mesh, (lo, hi), cell, target, best)
}

fn refine_cluster_pass(
    mesh: &TriangleMesh,
    (lo, hi): ([f64; 3], [f64; 3]),
    cell: f64,
    target: usize,
    best: TriangleMesh,
) -> TriangleMesh {
    let actual = best.triangles.len();
    let ratio = (actual as f64) / (target as f64);
    if actual == 0 || (0.88..=1.12).contains(&ratio) {
        return best;
    }
    let refined = cluster_pass(mesh, lo, hi, cell * ratio.sqrt());
    let better = !refined.triangles.is_empty()
        && refined.triangles.len().abs_diff(target) < actual.abs_diff(target);
    if better { refined } else { best }
}

fn cluster_pass(mesh: &TriangleMesh, lo: [f64; 3], hi: [f64; 3], cell: f64) -> TriangleMesh {
    let inv = 1.0 / cell;
    let dims = [0, 1, 2].map(|a| (((hi[a] - lo[a]) * inv).floor() as usize) + 1);
    let total = (dims[0] as u128)
        .saturating_mul(dims[1] as u128)
        .saturating_mul(dims[2] as u128);
    let (remap, sums, counts) = if total <= 8_000_000 {
        cluster_dense(&mesh.vertices, lo, inv, dims, total as usize)
    } else {
        cluster_sparse(&mesh.vertices, lo, inv)
    };
    let mut made = assemble_clustered_mesh(&mesh.triangles, &remap, sums, counts);
    hold_border(mesh, &remap, &mut made.vertices);
    without_flat_triangles(&mut made);
    made
}

fn assemble_clustered_mesh(
    orig_tris: &[[usize; 3]],
    remap: &[usize],
    sums: Vec<[f64; 3]>,
    counts: Vec<u32>,
) -> TriangleMesh {
    let vertices = sums
        .into_iter()
        .zip(counts)
        .map(|(s, c)| {
            let k = 1.0 / (c as f64);
            [s[0] * k, s[1] * k, s[2] * k]
        })
        .collect();
    let triangles = remap_triangles(orig_tris, remap);
    TriangleMesh {
        vertices,
        triangles,
    }
}

fn remap_triangles(orig_tris: &[[usize; 3]], remap: &[usize]) -> Vec<[usize; 3]> {
    orig_tris
        .iter()
        .filter_map(|&[a, b, c]| {
            let (ra, rb, rc) = (remap[a], remap[b], remap[c]);
            (ra != rb && rb != rc && rc != ra).then_some([ra, rb, rc])
        })
        .collect()
}

fn cluster_dense(
    verts: &[[f64; 3]],
    lo: [f64; 3],
    inv: f64,
    [nx, ny, nz]: [usize; 3],
    total: usize,
) -> (Vec<usize>, Vec<[f64; 3]>, Vec<u32>) {
    let mut grid = vec![u32::MAX; total];
    let (mut remap, mut sums, mut counts) = (vec![0; verts.len()], Vec::new(), Vec::new());
    for (vi, &p) in verts.iter().enumerate() {
        let [ix, iy, iz] =
            [0, 1, 2].map(|a| (((p[a] - lo[a]) * inv).floor() as usize).min([nx, ny, nz][a] - 1));
        let slot = &mut grid[ix + iy * nx + iz * nx * ny];
        remap[vi] = assign_dense_slot(slot, p, &mut sums, &mut counts);
    }
    (remap, sums, counts)
}

fn assign_dense_slot(
    slot: &mut u32,
    p: [f64; 3],
    sums: &mut Vec<[f64; 3]>,
    counts: &mut Vec<u32>,
) -> usize {
    if *slot == u32::MAX {
        let id = sums.len();
        *slot = id as u32;
        sums.push(p);
        counts.push(1);
        id
    } else {
        let id = *slot as usize;
        add_to_cluster(&mut sums[id], &mut counts[id], p);
        id
    }
}

fn cluster_sparse(
    verts: &[[f64; 3]],
    lo: [f64; 3],
    inv: f64,
) -> (Vec<usize>, Vec<[f64; 3]>, Vec<u32>) {
    let (mut grid, mut remap, mut sums, mut counts) = (
        BTreeMap::new(),
        vec![0; verts.len()],
        Vec::new(),
        Vec::new(),
    );
    for (vi, &p) in verts.iter().enumerate() {
        let k = [0, 1, 2].map(|a| ((p[a] - lo[a]) * inv).floor() as i64);
        remap[vi] = assign_sparse_slot(&mut grid, (k[0], k[1], k[2]), p, &mut sums, &mut counts);
    }
    (remap, sums, counts)
}

fn assign_sparse_slot(
    grid: &mut BTreeMap<(i64, i64, i64), usize>,
    key: (i64, i64, i64),
    p: [f64; 3],
    sums: &mut Vec<[f64; 3]>,
    counts: &mut Vec<u32>,
) -> usize {
    if let Some(&id) = grid.get(&key) {
        add_to_cluster(&mut sums[id], &mut counts[id], p);
        return id;
    }
    let id = sums.len();
    grid.insert(key, id);
    sums.push(p);
    counts.push(1);
    id
}

fn add_to_cluster(sum: &mut [f64; 3], count: &mut u32, p: [f64; 3]) {
    sum[0] += p[0];
    sum[1] += p[1];
    sum[2] += p[2];
    *count += 1;
}
