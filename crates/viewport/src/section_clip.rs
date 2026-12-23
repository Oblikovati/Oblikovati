// SPDX-License-Identifier: GPL-2.0-only
//! Geometric mesh clipping and planar cut-surface capping for Section View (#4207).
#[path = "section_cap.rs"]
mod cap;

use crate::{ViewportScene, ViewportTriangle};
pub(crate) use cap::build_cap_triangles;

/// Distinct cut-surface appearance for section caps (vivid magenta-rose tone).
pub const SECTION_CAP_COLOR: [f32; 4] = [0.96, 0.08, 0.58, 1.0];

/// Sectioning mode for half, quarter, and three-quarter viewport clips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionClipMode {
    Half,
    Quarter,
    ThreeQuarter,
}

/// One clipping plane in model space; `dot(p - origin, normal) > 0` is removed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SectionClipPlane {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub u_axis: [f64; 3],
}

impl SectionClipPlane {
    /// Build a plane from a point and any nonzero normal; `None` when no unit normal exists.
    /// Example: `SectionClipPlane::new([0.0; 3], [0.0, 0.0, 2.0])`.
    pub fn new(origin: [f64; 3], normal: [f64; 3]) -> Option<Self> {
        let length = vec_len(normal);
        let usable = length.is_normal() && origin.iter().all(|c| c.is_finite());
        if !usable {
            return None;
        }
        let normal = normal.map(|c| c / length);
        // The axis least aligned with the normal gives the best-conditioned in-plane direction.
        let smallest = (0..3).min_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs()))?;
        let mut seed = [0.0; 3];
        seed[smallest] = 1.0;
        Some(Self {
            origin,
            normal,
            u_axis: normalize(cross(seed, normal)),
        })
    }

    fn flipped(self) -> Self {
        Self {
            origin: self.origin,
            normal: neg(self.normal),
            u_axis: self.u_axis,
        }
    }

    fn v_axis(self) -> [f64; 3] {
        normalize(cross(self.normal, self.u_axis))
    }

    /// The distance of `p` from the plane, positive on the side of the normal.
    ///
    /// # Example
    /// ```
    /// use oblikovati_viewport::SectionClipPlane;
    /// let floor = SectionClipPlane::new([0., 0., 1.], [0., 0., 1.]).unwrap();
    /// assert_eq!(floor.signed_dist([5., 5., 3.]), 2.);
    /// ```
    pub fn signed_dist(self, p: [f64; 3]) -> f64 {
        dot(sub(p, self.origin), self.normal)
    }

    pub(super) fn project_2d(self, p: [f64; 3]) -> [f64; 2] {
        let d = sub(p, self.origin);
        [dot(d, self.u_axis), dot(d, self.v_axis())]
    }

    pub(super) fn lift_3d(self, uv: [f64; 2]) -> [f64; 3] {
        let v = self.v_axis();
        [
            self.origin[0] + self.u_axis[0] * uv[0] + v[0] * uv[1],
            self.origin[1] + self.u_axis[1] * uv[0] + v[1] * uv[1],
            self.origin[2] + self.u_axis[2] * uv[0] + v[2] * uv[1],
        ]
    }
}

/// Clip `scene` by 1 or 2 section planes and append distinct cut-surface caps.
/// Example: `clip_scene_with_section(&scene, SectionClipMode::Half, &[plane])`.
pub fn clip_scene_with_section(
    scene: &ViewportScene,
    mode: SectionClipMode,
    planes: &[SectionClipPlane],
) -> ViewportScene {
    if planes.is_empty() || scene.triangles.is_empty() {
        return scene.clone();
    }
    let p1 = effective_plane(&scene.triangles, planes[0]);
    let mut out = Vec::with_capacity(scene.triangles.len());
    match (mode, planes.get(1).copied()) {
        (SectionClipMode::Half, _) | (_, None) => {
            for tri in &scene.triangles {
                let (kept, _) = split_triangle(*tri, p1);
                out.extend(kept);
            }
            out.extend(build_cap_triangles(&scene.triangles, p1));
        }
        (SectionClipMode::Quarter, Some(raw_p2)) => {
            let p2 = effective_plane(&scene.triangles, raw_p2);
            for tri in &scene.triangles {
                let (in1, _) = split_triangle(*tri, p1);
                for sub_tri in in1 {
                    let (in12, _) = split_triangle(sub_tri, p2);
                    out.extend(in12);
                }
            }
            for cap in build_cap_triangles(&scene.triangles, p1) {
                let (kept, _) = split_triangle(cap, p2);
                out.extend(kept);
            }
            for cap in build_cap_triangles(&scene.triangles, p2) {
                let (kept, _) = split_triangle(cap, p1);
                out.extend(kept);
            }
        }
        (SectionClipMode::ThreeQuarter, Some(raw_p2)) => {
            let p1_cuts_interior = cuts_interior(&scene.triangles, planes[0]);
            let p2_cuts_interior = cuts_interior(&scene.triangles, raw_p2);
            let p2 = effective_plane(&scene.triangles, raw_p2);
            for tri in &scene.triangles {
                if (!p1_cuts_interior && triangle_coplanar(*tri, planes[0]))
                    || (!p2_cuts_interior && triangle_coplanar(*tri, raw_p2))
                {
                    continue;
                }
                let (in1, out1) = split_triangle(*tri, p1);
                out.extend(in1);
                for sub_tri in out1 {
                    let (in2, _) = split_triangle(sub_tri, p2);
                    out.extend(in2);
                }
            }
            let p2_flip = p2.flipped();
            for cap in build_cap_triangles(&scene.triangles, p1) {
                if p2_cuts_interior {
                    let (kept, _) = split_triangle(cap, p2_flip);
                    out.extend(kept);
                } else {
                    out.push(cap);
                }
            }
            let p1_flip = p1.flipped();
            for cap in build_cap_triangles(&scene.triangles, p2) {
                if p1_cuts_interior {
                    let (kept, _) = split_triangle(cap, p1_flip);
                    out.extend(kept);
                } else {
                    out.push(cap);
                }
            }
        }
    }
    ViewportScene {
        background: scene.background,
        triangles: out,
    }
}

fn triangle_coplanar(tri: ViewportTriangle, plane: SectionClipPlane) -> bool {
    tri.positions.iter().all(|p| {
        plane
            .signed_dist([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])
            .abs()
            <= 1e-4
    })
}

fn cuts_interior(triangles: &[ViewportTriangle], plane: SectionClipPlane) -> bool {
    let mut min_d = f64::INFINITY;
    let mut max_d = f64::NEG_INFINITY;
    for tri in triangles {
        for p in tri.positions {
            let d = plane.signed_dist([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]);
            min_d = min_d.min(d);
            max_d = max_d.max(d);
        }
    }
    min_d < -1e-3 && max_d > 1e-3
}

/// If a plane lies flush on a boundary face of the kept side (offset 0), nudge it
/// inward by 0.01 mm (0.001 cm) so the coplanar face is sliced and capped cleanly.
fn effective_plane(triangles: &[ViewportTriangle], plane: SectionClipPlane) -> SectionClipPlane {
    let mut min_d = f64::INFINITY;
    let mut max_d = f64::NEG_INFINITY;
    for tri in triangles {
        for p in tri.positions {
            let d = plane.signed_dist([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]);
            min_d = min_d.min(d);
            max_d = max_d.max(d);
        }
    }
    if max_d.abs() <= 1e-4 && min_d < -1e-3 {
        let eps = 1e-3;
        return SectionClipPlane {
            origin: [
                plane.origin[0] - plane.normal[0] * eps,
                plane.origin[1] - plane.normal[1] * eps,
                plane.origin[2] - plane.normal[2] * eps,
            ],
            ..plane
        };
    }
    plane
}

#[derive(Clone, Copy)]
struct ClipVert {
    pos: [f64; 3],
    norm: Option<[f64; 3]>,
}

pub(crate) fn split_triangle(
    tri: ViewportTriangle,
    plane: SectionClipPlane,
) -> (Vec<ViewportTriangle>, Vec<ViewportTriangle>) {
    let verts: [ClipVert; 3] = std::array::from_fn(|i| ClipVert {
        pos: tri.positions[i].map(f64::from),
        norm: tri.normals.map(|ns| ns[i].map(f64::from)),
    });
    let dists = verts.map(|v| plane.signed_dist(v.pos));
    let mut in_poly = Vec::with_capacity(4);
    let mut out_poly = Vec::with_capacity(4);
    for i in 0..3 {
        let j = (i + 1) % 3;
        let (vi, di) = (verts[i], dists[i]);
        let (vj, dj) = (verts[j], dists[j]);
        let i_in = di <= 0.0;
        let j_in = dj <= 0.0;
        if i_in {
            in_poly.push(vi);
        } else {
            out_poly.push(vi);
        }
        if i_in != j_in {
            let denom = di - dj;
            if denom.abs() > 1e-12 {
                let t = (di / denom).clamp(0.0, 1.0);
                // Two triangles with this side in opposite directions must get the same point,
                // else the picture has an edge between them.
                let mid = if vi.pos.partial_cmp(&vj.pos) == Some(std::cmp::Ordering::Greater) {
                    lerp_vert(vj, vi, (dj / -denom).clamp(0.0, 1.0))
                } else {
                    lerp_vert(vi, vj, t)
                };
                in_poly.push(mid);
                out_poly.push(mid);
            }
        }
    }
    (
        fan_triangles(&in_poly, tri.color, tri.face_index),
        fan_triangles(&out_poly, tri.color, tri.face_index),
    )
}

fn lerp_vert(a: ClipVert, b: ClipVert, t: f64) -> ClipVert {
    let pos = std::array::from_fn(|k| a.pos[k] + (b.pos[k] - a.pos[k]) * t);
    let norm = match (a.norm, b.norm) {
        (Some(na), Some(nb)) => Some(normalize(std::array::from_fn(|k| {
            na[k] + (nb[k] - na[k]) * t
        }))),
        _ => None,
    };
    ClipVert { pos, norm }
}

fn fan_triangles(
    poly: &[ClipVert],
    color: [f32; 4],
    face_index: Option<usize>,
) -> Vec<ViewportTriangle> {
    if poly.len() < 3 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(poly.len() - 2);
    for i in 1..(poly.len() - 1) {
        let triple = [poly[0], poly[i], poly[i + 1]];
        let area2 = vec_len(cross(
            sub(triple[1].pos, triple[0].pos),
            sub(triple[2].pos, triple[0].pos),
        ));
        if area2 < 1e-11 {
            continue;
        }
        let normals = match (triple[0].norm, triple[1].norm, triple[2].norm) {
            (Some(n0), Some(n1), Some(n2)) => Some([
                n0.map(|v| v as f32),
                n1.map(|v| v as f32),
                n2.map(|v| v as f32),
            ]),
            _ => None,
        };
        out.push(ViewportTriangle {
            positions: triple.map(|v| v.pos.map(|c| c as f32)),
            normals,
            color,
            face_index,
        });
    }
    out
}

pub(super) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn neg(a: [f64; 3]) -> [f64; 3] {
    [-a[0], -a[1], -a[2]]
}
pub(super) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(super) fn vec_len(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}
fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = vec_len(v);
    if len < 1e-12 {
        return v;
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

#[cfg(test)]
pub(crate) use tests::unit_box_scene;

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn unit_box_scene() -> ViewportScene {
        let color = [0.7, 0.7, 0.7, 1.0];
        let v = [
            [-1.0_f32, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [1.0, 1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
            [1.0, -1.0, 1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
        ];
        let quads = [
            ([0, 3, 2, 1], [0.0, 0.0, -1.0]),
            ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
            ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
            ([2, 3, 7, 6], [0.0, 1.0, 0.0]),
            ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
            ([3, 0, 4, 7], [-1.0, 0.0, 0.0]),
        ];
        let mut triangles = Vec::new();
        for (q, n) in quads {
            triangles.push(ViewportTriangle {
                positions: [v[q[0]], v[q[1]], v[q[2]]],
                normals: Some([n; 3]),
                color,
                face_index: None,
            });
            triangles.push(ViewportTriangle {
                positions: [v[q[0]], v[q[2]], v[q[3]]],
                normals: Some([n; 3]),
                color,
                face_index: None,
            });
        }
        ViewportScene {
            background: [0.1, 0.1, 0.1],
            triangles,
        }
    }

    #[test]
    fn half_quarter_and_three_quarter_clip_and_cap_box() {
        let box_scene = unit_box_scene();
        let px = SectionClipPlane {
            origin: [0.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
            u_axis: [0.0, 1.0, 0.0],
        };
        let py = SectionClipPlane {
            origin: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            u_axis: [0.0, 0.0, 1.0],
        };
        let half = clip_scene_with_section(&box_scene, SectionClipMode::Half, &[px]);
        let half_caps: Vec<_> = half
            .triangles
            .iter()
            .filter(|t| t.color == SECTION_CAP_COLOR)
            .collect();
        assert!(
            !half_caps.is_empty(),
            "expected cap triangles on half section"
        );
        assert!(
            half.triangles
                .iter()
                .all(|t| t.positions.iter().all(|p| p[0] <= 1e-4))
        );

        let quarter = clip_scene_with_section(&box_scene, SectionClipMode::Quarter, &[px, py]);
        let quarter_caps = quarter
            .triangles
            .iter()
            .filter(|t| t.color == SECTION_CAP_COLOR)
            .count();
        assert!(quarter_caps >= 4, "expected caps on both quarter planes");
        assert!(
            quarter
                .triangles
                .iter()
                .all(|t| t.positions.iter().all(|p| p[0] <= 1e-4 && p[1] <= 1e-4))
        );

        let three_q = clip_scene_with_section(&box_scene, SectionClipMode::ThreeQuarter, &[px, py]);
        let three_q_caps = three_q
            .triangles
            .iter()
            .filter(|t| t.color == SECTION_CAP_COLOR)
            .count();
        assert!(
            three_q_caps >= 4,
            "expected caps on both three-quarter planes"
        );
        assert!(three_q.triangles.len() > quarter.triangles.len());
    }

    #[test]
    fn boundary_face_at_zero_offset_produces_visible_cap() {
        let box_scene = unit_box_scene();
        let top = SectionClipPlane {
            origin: [0.0, 0.0, 1.0],
            normal: [0.0, 0.0, 1.0],
            u_axis: [1.0, 0.0, 0.0],
        };
        let clipped = clip_scene_with_section(&box_scene, SectionClipMode::Half, &[top]);
        let caps = clipped
            .triangles
            .iter()
            .filter(|t| t.color == SECTION_CAP_COLOR)
            .count();
        assert!(caps >= 2, "expected cap at boundary face");
    }
}
