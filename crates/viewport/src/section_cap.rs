// SPDX-License-Identifier: GPL-2.0-only
//! Planar cut-surface cap generation and 2D ear-clipping triangulation (#4207).
use super::{SECTION_CAP_COLOR, SectionClipPlane, cross, dot, sub, vec_len};
use crate::ViewportTriangle;

pub(super) fn build_cap_triangles(
    triangles: &[ViewportTriangle],
    plane: SectionClipPlane,
) -> Vec<ViewportTriangle> {
    let mut segments: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for tri in triangles {
        if let Some(seg) = triangle_plane_segment(*tri, plane) {
            segments.push(seg);
        }
    }
    let loops = chain_segments_into_loops(segments);
    let cap_n = plane.normal.map(|v| v as f32);
    let mut caps = Vec::new();
    for poly in loops {
        for [a, b, c] in triangulate_polygon(&poly) {
            let p0 = plane.lift_3d(a).map(|v| v as f32);
            let p1 = plane.lift_3d(b).map(|v| v as f32);
            let p2 = plane.lift_3d(c).map(|v| v as f32);
            caps.push(ViewportTriangle {
                positions: [p0, p1, p2],
                normals: Some([cap_n; 3]),
                color: SECTION_CAP_COLOR,
                face_index: None,
            });
        }
    }
    caps
}

fn triangle_plane_segment(
    tri: ViewportTriangle,
    plane: SectionClipPlane,
) -> Option<([f64; 2], [f64; 2])> {
    let pts = tri.positions.map(|p| p.map(f64::from));
    let ds = pts.map(|p| plane.signed_dist(p));
    let mut hits = Vec::with_capacity(2);
    for i in 0..3 {
        let j = (i + 1) % 3;
        let (di, dj) = (ds[i], ds[j]);
        if (di <= 0.0 && dj > 0.0) || (di > 0.0 && dj <= 0.0) {
            let denom = di - dj;
            if denom.abs() > 1e-12 {
                let t = (di / denom).clamp(0.0, 1.0);
                let p = std::array::from_fn(|k| pts[i][k] + (pts[j][k] - pts[i][k]) * t);
                hits.push(p);
            }
        }
    }
    if hits.len() != 2 {
        return None;
    }
    let (mut a, mut b) = (hits[0], hits[1]);
    if vec_len(sub(b, a)) < 1e-6 {
        return None;
    }
    let face_n = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]));
    let expected_dir = cross(plane.normal, face_n);
    if dot(sub(b, a), expected_dir) < 0.0 {
        std::mem::swap(&mut a, &mut b);
    }
    Some((plane.project_2d(a), plane.project_2d(b)))
}

fn chain_segments_into_loops(mut segments: Vec<([f64; 2], [f64; 2])>) -> Vec<Vec<[f64; 2]>> {
    const SNAP: f64 = 1e-3;
    let mut loops = Vec::new();
    while let Some((start, mut cur)) = segments.pop() {
        let mut poly = vec![start, cur];
        loop {
            if dist2(cur, start) <= SNAP * SNAP && poly.len() >= 3 {
                poly.pop();
                break;
            }
            let next = segments
                .iter()
                .enumerate()
                .min_by(|(_, (a1, _)), (_, (a2, _))| dist2(cur, *a1).total_cmp(&dist2(cur, *a2)))
                .filter(|(_, (a, _))| dist2(cur, *a) <= SNAP * SNAP)
                .map(|(idx, _)| idx);
            let Some(idx) = next else {
                break;
            };
            let (_, end) = segments.swap_remove(idx);
            if dist2(end, cur) > 1e-10 {
                poly.push(end);
                cur = end;
            }
        }
        let cleaned = remove_collinear(poly);
        if cleaned.len() >= 3 {
            loops.push(cleaned);
        }
    }
    loops
}

fn remove_collinear(mut poly: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    if poly.len() < 3 {
        return poly;
    }
    let mut changed = true;
    while changed && poly.len() >= 3 {
        changed = false;
        let n = poly.len();
        for i in 0..n {
            let prev = poly[(i + n - 1) % n];
            let curr = poly[i];
            let next = poly[(i + 1) % n];
            if cross2(sub2(curr, prev), sub2(next, curr)).abs() < 1e-8 {
                poly.remove(i);
                changed = true;
                break;
            }
        }
    }
    poly
}

fn triangulate_polygon(poly: &[[f64; 2]]) -> Vec<[[f64; 2]; 3]> {
    if poly.len() < 3 {
        return Vec::new();
    }
    let mut verts = poly.to_vec();
    if signed_area_2d(&verts) < 0.0 {
        verts.reverse();
    }
    let mut out = Vec::with_capacity(verts.len().saturating_sub(2));
    let mut guard = verts.len() * verts.len() + 8;
    while verts.len() > 3 && guard > 0 {
        guard -= 1;
        let n = verts.len();
        let mut clipped = false;
        for i in 0..n {
            let a = verts[(i + n - 1) % n];
            let b = verts[i];
            let c = verts[(i + 1) % n];
            if cross2(sub2(b, a), sub2(c, a)) <= 1e-10 {
                continue;
            }
            let any_inside = (0..n).any(|k| {
                k != (i + n - 1) % n
                    && k != i
                    && k != (i + 1) % n
                    && point_in_tri(verts[k], a, b, c)
            });
            if !any_inside {
                out.push([a, b, c]);
                verts.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if verts.len() == 3 {
        out.push([verts[0], verts[1], verts[2]]);
    }
    out
}

fn signed_area_2d(poly: &[[f64; 2]]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let a = poly[i];
            let b = poly[(i + 1) % n];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        * 0.5
}

fn point_in_tri(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let c1 = cross2(sub2(b, a), sub2(p, a));
    let c2 = cross2(sub2(c, b), sub2(p, b));
    let c3 = cross2(sub2(a, c), sub2(p, c));
    c1 >= -1e-9 && c2 >= -1e-9 && c3 >= -1e-9
}

fn sub2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = sub2(a, b);
    d[0] * d[0] + d[1] * d[1]
}
