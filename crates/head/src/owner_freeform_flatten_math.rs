// SPDX-License-Identifier: GPL-2.0-only
//! Pure geometric math and preview mesh builders for Freeform Flatten (#3918).
use super::mesh::{normalize3, push_ribbon_segment, scale3};
use oblikovati_model::sketch::SketchPlane;
use oblikovati_viewport::ViewportTriangle;

/// Amber marker tint for selected control-cage vertices during Flatten.
pub(crate) const FLATTEN_VERTEX_COLOR: [f32; 4] = [0.98, 0.72, 0.16, 1.0];
/// Teal target marker tint for Auto Fit projected vertex positions.
pub(crate) const FLATTEN_TARGET_AUTO_FIT_COLOR: [f32; 4] = [0.10, 0.85, 0.75, 1.0];
/// Sky-blue target marker tint for Parallel Plane projected vertex positions.
pub(crate) const FLATTEN_TARGET_PARALLEL_COLOR: [f32; 4] = [0.20, 0.65, 1.0, 1.0];
/// Projection guide ribbon tint connecting each selected vertex to its target.
pub(crate) const FLATTEN_GUIDE_COLOR: [f32; 4] = [0.98, 0.50, 0.12, 0.95];

/// Compute the centroid of a non-empty set of 3D points.
pub(crate) fn centroid(points: &[[f64; 3]]) -> [f64; 3] {
    if points.is_empty() {
        return [0.0; 3];
    }
    let mut sum = [0.0; 3];
    for p in points {
        sum[0] += p[0];
        sum[1] += p[1];
        sum[2] += p[2];
    }
    scale3(sum, 1.0 / points.len() as f64)
}

/// Compute the best-fit plane normal for `points` via a deterministic 3x3 Jacobi eigensolver.
pub(crate) fn fit_plane_normal(points: &[[f64; 3]]) -> [f64; 3] {
    if points.len() < 3 {
        return [0.0, 0.0, 1.0];
    }
    let c = centroid(points);
    let mut a = [[0.0_f64; 3]; 3];
    for p in points {
        let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        for r in 0..3 {
            for col in 0..3 {
                a[r][col] += d[r] * d[col];
            }
        }
    }
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..24 {
        let (p, q) = largest_off_diagonal(&a);
        if a[p][q].abs() <= 1e-12 {
            break;
        }
        jacobi_rotate(&mut a, &mut v, p, q);
    }
    let mut best = 0;
    for col in 1..3 {
        if a[col][col] < a[best][best] {
            best = col;
        }
    }
    let n = [v[0][best], v[1][best], v[2][best]];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len <= 1e-12 {
        [0.0, 0.0, 1.0]
    } else {
        scale3(n, 1.0 / len)
    }
}

fn largest_off_diagonal(a: &[[f64; 3]; 3]) -> (usize, usize) {
    let pairs = [(0, 1), (0, 2), (1, 2)];
    let mut best = pairs[0];
    for pair in pairs {
        if a[pair.0][pair.1].abs() > a[best.0][best.1].abs() {
            best = pair;
        }
    }
    best
}

fn jacobi_rotate(a: &mut [[f64; 3]; 3], v: &mut [[f64; 3]; 3], p: usize, q: usize) {
    let tau = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
    let t = if tau >= 0.0 {
        1.0 / (tau + (1.0 + tau * tau).sqrt())
    } else {
        -1.0 / (-tau + (1.0 + tau * tau).sqrt())
    };
    let c = 1.0 / (1.0 + t * t).sqrt();
    let s = t * c;
    let app = a[p][p];
    let aqq = a[q][q];
    let apq = a[p][q];
    a[p][p] = c * c * app - 2.0 * s * c * apq + s * s * aqq;
    a[q][q] = s * s * app + 2.0 * s * c * apq + c * c * aqq;
    a[p][q] = 0.0;
    a[q][p] = 0.0;
    for r in 0..3 {
        if r != p && r != q {
            let arp = a[r][p];
            let arq = a[r][q];
            a[r][p] = c * arp - s * arq;
            a[p][r] = a[r][p];
            a[r][q] = s * arp + c * arq;
            a[q][r] = a[r][q];
        }
        let vrp = v[r][p];
        let vrq = v[r][q];
        v[r][p] = c * vrp - s * vrq;
        v[r][q] = s * vrp + c * vrq;
    }
}

/// Project `points` orthogonally onto the plane through their centroid with normal `normal`.
pub(crate) fn project_points_onto_plane(points: &[[f64; 3]], normal: [f64; 3]) -> Vec<[f64; 3]> {
    let c = centroid(points);
    let n = normalize3(normal);
    points
        .iter()
        .map(|&p| {
            let d = (p[0] - c[0]) * n[0] + (p[1] - c[1]) * n[1] + (p[2] - c[2]) * n[2];
            [p[0] - d * n[0], p[1] - d * n[1], p[2] - d * n[2]]
        })
        .collect()
}

/// Convert a world-space point back into a Freeform Box's local coordinate frame.
pub(crate) fn world_to_local(
    plane: &SketchPlane,
    center_cm: [f64; 2],
    world: [f64; 3],
) -> [f64; 3] {
    let recipe = plane.recipe();
    let o = recipe.origin;
    let rel = [world[0] - o[0], world[1] - o[1], world[2] - o[2]];
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    [
        rel[0] * x[0] + rel[1] * x[1] + rel[2] * x[2] - center_cm[0],
        rel[0] * y[0] + rel[1] * y[1] + rel[2] * y[2] - center_cm[1],
        rel[0] * n[0] + rel[1] * n[1] + rel[2] * n[2],
    ]
}

/// Find the control-cage vertex closest to the viewport pick ray `[origin, direction]`.
pub(crate) fn pick_nearest_vertex(
    line: [[f64; 3]; 2],
    world_verts: &[[f64; 3]],
    selected: &[usize],
) -> Option<usize> {
    let p0 = line[0];
    let dir = normalize3(line[1]);
    let mut best: Option<(usize, f64)> = None;
    for (idx, &v) in world_verts.iter().enumerate() {
        let w = [v[0] - p0[0], v[1] - p0[1], v[2] - p0[2]];
        let t = w[0] * dir[0] + w[1] * dir[1] + w[2] * dir[2];
        let perp_vec = [w[0] - t * dir[0], w[1] - t * dir[1], w[2] - t * dir[2]];
        let perp =
            (perp_vec[0] * perp_vec[0] + perp_vec[1] * perp_vec[1] + perp_vec[2] * perp_vec[2])
                .sqrt();
        if perp > 1.75 {
            continue;
        }
        let already_penalty = if selected.contains(&idx) { 0.5 } else { 0.0 };
        let score = perp + 0.005 * t.max(0.0) + already_penalty;
        if best.is_none_or(|(_, best_score)| score < best_score) {
            best = Some((idx, score));
        }
    }
    best.map(|(idx, _)| idx)
}

/// Build viewport preview triangles for selected vertices and optional flattened target positions.
pub(crate) fn build_flatten_preview_triangles(
    selected_world: &[[f64; 3]],
    targets_world: Option<&[[f64; 3]]>,
    is_parallel: bool,
) -> Vec<ViewportTriangle> {
    let mut out = Vec::with_capacity(selected_world.len() * 18);
    for &p in selected_world {
        push_octahedron(&mut out, p, 0.22, FLATTEN_VERTEX_COLOR);
    }
    if let Some(targets) = targets_world {
        let target_color = if is_parallel {
            FLATTEN_TARGET_PARALLEL_COLOR
        } else {
            FLATTEN_TARGET_AUTO_FIT_COLOR
        };
        for (&src, &dst) in selected_world.iter().zip(targets.iter()) {
            push_octahedron(&mut out, dst, 0.20, target_color);
            let d = [dst[0] - src[0], dst[1] - src[1], dst[2] - src[2]];
            if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 1e-8 {
                push_ribbon_segment(&mut out, src, dst, 0.045, FLATTEN_GUIDE_COLOR);
            }
        }
    }
    out
}

fn push_octahedron(out: &mut Vec<ViewportTriangle>, c: [f64; 3], r: f64, color: [f32; 4]) {
    let top = [c[0] as f32, c[1] as f32, (c[2] + r) as f32];
    let bot = [c[0] as f32, c[1] as f32, (c[2] - r) as f32];
    let ring = [
        [(c[0] + r) as f32, c[1] as f32, c[2] as f32],
        [c[0] as f32, (c[1] + r) as f32, c[2] as f32],
        [(c[0] - r) as f32, c[1] as f32, c[2] as f32],
        [c[0] as f32, (c[1] - r) as f32, c[2] as f32],
    ];
    for i in 0..4 {
        let next = (i + 1) % 4;
        out.push(ViewportTriangle {
            positions: [top, ring[i], ring[next]],
            normals: None,
            color,
            face_index: None,
        });
        out.push(ViewportTriangle {
            positions: [bot, ring[next], ring[i]],
            normals: None,
            color,
            face_index: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::mesh::local_to_world;
    use super::*;

    #[test]
    fn auto_fit_and_parallel_plane_produce_distinct_coplanar_targets() {
        let pts = [
            [3.75, -2.5, 0.0],
            [3.75, 2.5, 0.0],
            [3.75, 2.5, 2.5],
            [0.0, 2.5, 2.5],
        ];
        let auto_normal = fit_plane_normal(&pts);
        let auto_targets = project_points_onto_plane(&pts, auto_normal);
        let xy_targets = project_points_onto_plane(&pts, [0.0, 0.0, 1.0]);

        let c = centroid(&pts);
        for p in &xy_targets {
            assert!(
                (p[2] - c[2]).abs() < 1e-9,
                "expected coplanar on z={}",
                c[2]
            );
        }
        let max_diff = auto_targets
            .iter()
            .zip(xy_targets.iter())
            .map(|(a, b)| {
                ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
            })
            .fold(0.0_f64, f64::max);
        assert!(
            max_diff > 0.2,
            "expected Auto Fit and XY Parallel Plane targets to differ, max_diff={max_diff}"
        );
    }

    #[test]
    fn world_to_local_round_trips_local_to_world() {
        let plane = SketchPlane::xy();
        let center = [1.5, -0.75];
        let local = [3.75, 2.5, 1.25];
        let world = local_to_world(&plane, center, local);
        let back = world_to_local(&plane, center, world);
        for axis in 0..3 {
            assert!((back[axis] - local[axis]).abs() < 1e-12);
        }
    }

    #[test]
    fn pick_nearest_vertex_selects_closest_vertex_along_ray() {
        let verts = vec![[0.0, 0.0, 0.0], [3.75, 2.5, 2.5], [3.75, 2.5, 0.0]];
        let ray = [[3.75, 2.5, 10.0], [0.0, 0.0, -1.0]];
        assert_eq!(pick_nearest_vertex(ray, &verts, &[]), Some(1));
    }
}
