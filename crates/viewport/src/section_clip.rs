// SPDX-License-Identifier: GPL-2.0-only
//! Geometric mesh clipping and planar cut-surface capping for Section View (#4207).
#[path = "section_cap.rs"]
mod cap;

use crate::{ViewportScene, ViewportTriangle};
pub(crate) use cap::build_cap_triangles;
use oblikovati_foundation::Defect;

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

/// A scene after a cut, and the cuts that have no cap.
#[derive(Clone, Debug, PartialEq)]
pub struct ClippedScene {
    pub scene: ViewportScene,
    pub defects: Vec<Defect>,
}

/// Clip `scene` by 1 or 2 section planes and close the cut surfaces with caps.
/// Example: `clip_scene_with_section(&scene, SectionClipMode::Half, &[plane]).scene`.
pub fn clip_scene_with_section(
    scene: &ViewportScene,
    mode: SectionClipMode,
    planes: &[SectionClipPlane],
) -> ClippedScene {
    let (triangles, defects) = cut(&scene.triangles, mode, planes);
    let scene = ViewportScene {
        background: scene.background,
        dotted_faces: scene.dotted_faces.clone(),
        edge_colors: scene.edge_colors.clone(),
        triangles,
    };
    ClippedScene { scene, defects }
}

fn cut(whole: &[ViewportTriangle], mode: SectionClipMode, planes: &[SectionClipPlane]) -> Cut {
    match (mode, planes) {
        (_, []) => (whole.to_vec(), Vec::new()),
        (SectionClipMode::Half, [first, ..]) | (_, [first]) => half_section(whole, *first),
        (SectionClipMode::Quarter, [first, second, ..]) => quarter(whole, [*first, *second]),
        (SectionClipMode::ThreeQuarter, [first, second, ..]) => {
            three_quarters(whole, [*first, *second])
        }
    }
}

fn half_section(whole: &[ViewportTriangle], first: SectionClipPlane) -> Cut {
    let first = effective_plane(whole, first);
    let (caps, defects) = build_cap_triangles(whole, first);
    ([keep_inside(whole, first), caps].concat(), defects)
}

type Cut = (Vec<ViewportTriangle>, Vec<Defect>);

pub(crate) fn keep_inside(
    triangles: &[ViewportTriangle],
    plane: SectionClipPlane,
) -> Vec<ViewportTriangle> {
    triangles
        .iter()
        .flat_map(|triangle| split_triangle(*triangle, plane).0)
        .collect()
}

fn quarter(whole: &[ViewportTriangle], planes: [SectionClipPlane; 2]) -> Cut {
    let planes = planes.map(|plane| effective_plane(whole, plane));
    let mut kept = keep_inside(&keep_inside(whole, planes[0]), planes[1]);
    let mut defects = Vec::new();
    for (own, other) in [(0, 1), (1, 0)] {
        let (caps, missing) = build_cap_triangles(whole, planes[own]);
        kept.extend(keep_inside(&caps, planes[other]));
        defects.extend(missing);
    }
    (kept, defects)
}

fn three_quarters(whole: &[ViewportTriangle], raw: [SectionClipPlane; 2]) -> Cut {
    let cuts = raw.map(|plane| cuts_interior(whole, plane));
    let planes = raw.map(|plane| effective_plane(whole, plane));
    let mut kept = Vec::with_capacity(whole.len());
    for triangle in whole {
        let on_border = |at: usize| !cuts[at] && triangle_coplanar(*triangle, raw[at]);
        if on_border(0) || on_border(1) {
            continue;
        }
        let (inside, outside) = split_triangle(*triangle, planes[0]);
        kept.extend(inside);
        kept.extend(keep_inside(&outside, planes[1]));
    }
    let defects = append_three_quarter_caps(whole, planes, cuts, &mut kept);
    (kept, defects)
}

fn append_three_quarter_caps(
    whole: &[ViewportTriangle],
    planes: [SectionClipPlane; 2],
    cuts: [bool; 2],
    kept: &mut Vec<ViewportTriangle>,
) -> Vec<Defect> {
    let mut defects = Vec::new();
    for (own, other) in [(0, 1), (1, 0)] {
        let (caps, missing) = build_cap_triangles(whole, planes[own]);
        defects.extend(missing);
        // The cap is visible only where the other plane removes the material.
        match cuts[other] {
            true => kept.extend(keep_inside(&caps, planes[other].flipped())),
            false => kept.extend(caps),
        }
    }
    defects
}

fn triangle_coplanar(tri: ViewportTriangle, plane: SectionClipPlane) -> bool {
    tri.positions.iter().all(|p| {
        plane
            .signed_dist([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])
            .abs()
            <= 1e-4
    })
}

fn signed_dist_range(triangles: &[ViewportTriangle], plane: SectionClipPlane) -> (f64, f64) {
    let mut min_d = f64::INFINITY;
    let mut max_d = f64::NEG_INFINITY;
    for tri in triangles {
        for p in tri.positions {
            let d = plane.signed_dist([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]);
            min_d = min_d.min(d);
            max_d = max_d.max(d);
        }
    }
    (min_d, max_d)
}

fn cuts_interior(triangles: &[ViewportTriangle], plane: SectionClipPlane) -> bool {
    let (min_d, max_d) = signed_dist_range(triangles, plane);
    min_d < -1e-3 && max_d > 1e-3
}

/// If a plane lies flush on a boundary face of the kept side (offset 0), nudge it
/// inward by 0.01 mm (0.001 cm) so the coplanar face is sliced and capped cleanly.
fn effective_plane(triangles: &[ViewportTriangle], plane: SectionClipPlane) -> SectionClipPlane {
    let (min_d, max_d) = signed_dist_range(triangles, plane);
    if max_d.abs() <= 1e-4 && min_d < -1e-3 {
        let eps = 1e-3;
        return SectionClipPlane {
            origin: std::array::from_fn(|k| plane.origin[k] - plane.normal[k] * eps),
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
    let verts = clip_verts(tri);
    let dists = verts.map(|v| plane.signed_dist(v.pos));
    let (mut in_poly, mut out_poly) = (Vec::with_capacity(4), Vec::with_capacity(4));
    for i in 0..3 {
        let pair = (
            (verts[i], dists[i]),
            (verts[(i + 1) % 3], dists[(i + 1) % 3]),
        );
        clip_edge(pair.0, pair.1, &mut in_poly, &mut out_poly);
    }
    (
        fan_triangles(&in_poly, tri.color, tri.face_index),
        fan_triangles(&out_poly, tri.color, tri.face_index),
    )
}

fn clip_verts(tri: ViewportTriangle) -> [ClipVert; 3] {
    std::array::from_fn(|i| ClipVert {
        pos: tri.positions[i].map(f64::from),
        norm: tri.normals.map(|ns| ns[i].map(f64::from)),
    })
}

fn clip_edge(
    (vi, di): (ClipVert, f64),
    (vj, dj): (ClipVert, f64),
    in_poly: &mut Vec<ClipVert>,
    out_poly: &mut Vec<ClipVert>,
) {
    let (i_in, j_in) = (di <= 0.0, dj <= 0.0);
    if i_in {
        in_poly.push(vi);
    } else {
        out_poly.push(vi);
    }
    if i_in != j_in
        && let Some(mid) = crossing_vert((vi, di), (vj, dj))
    {
        in_poly.push(mid);
        out_poly.push(mid);
    }
}

fn crossing_vert((vi, di): (ClipVert, f64), (vj, dj): (ClipVert, f64)) -> Option<ClipVert> {
    let denom = di - dj;
    if denom.abs() <= 1e-12 {
        return None;
    }
    // Two triangles with this side in opposite directions must get the same point,
    // else the picture has an edge between them.
    if vi.pos.partial_cmp(&vj.pos) == Some(std::cmp::Ordering::Greater) {
        Some(lerp_vert(vj, vi, (dj / -denom).clamp(0.0, 1.0)))
    } else {
        Some(lerp_vert(vi, vj, (di / denom).clamp(0.0, 1.0)))
    }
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
    (1..(poly.len() - 1))
        .filter_map(|i| fan_triangle([poly[0], poly[i], poly[i + 1]], color, face_index))
        .collect()
}

fn fan_triangle(
    triple: [ClipVert; 3],
    color: [f32; 4],
    face_index: Option<usize>,
) -> Option<ViewportTriangle> {
    let e1 = sub(triple[1].pos, triple[0].pos);
    let e2 = sub(triple[2].pos, triple[0].pos);
    if vec_len(cross(e1, e2)) < 1e-11 {
        return None;
    }
    let normals = triple_normals(triple);
    let positions = triple.map(|v| v.pos.map(|c| c as f32));
    Some(ViewportTriangle {
        positions,
        normals,
        color,
        face_index,
    })
}

fn triple_normals(triple: [ClipVert; 3]) -> Option<[[f32; 3]; 3]> {
    match (triple[0].norm, triple[1].norm, triple[2].norm) {
        (Some(n0), Some(n1), Some(n2)) => Some([n0, n1, n2].map(|n| n.map(|v| v as f32))),
        _ => None,
    }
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
#[path = "section_clip_tests.rs"]
mod tests;
#[cfg(test)]
pub(crate) use tests::{cap_area, unit_box_scene};
