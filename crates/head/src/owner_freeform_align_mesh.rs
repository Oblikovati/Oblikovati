// SPDX-License-Identifier: GPL-2.0-only
//! Control-cage vertex & symmetry-plane extraction, picking, rigid alignment math, and overlays (#3918).
use super::mesh::{build_box_control_cage, local_to_world, normalize3, push_world_quad, scale3};
use oblikovati_model::{
    feature::freeform::{FreeformBoxDirection, FreeformBoxSpec},
    sketch::SketchPlane,
};
use oblikovati_viewport::ViewportTriangle;

/// Highlight color for the selected freeform vertex marker.
pub(crate) const VERTEX_HIGHLIGHT_COLOR: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
/// Highlight color for the selected symmetry plane quad.
pub(crate) const SYMMETRY_HIGHLIGHT_COLOR: [f32; 4] = [0.98, 0.75, 0.18, 0.72];
/// Translucent indicator color for the selected target reference plane during preview.
pub(crate) const TARGET_PLANE_COLOR: [f32; 4] = [0.24, 0.65, 0.98, 0.42];

const VERTEX_PICK_RADIUS_CM: f64 = 1.25;

/// Rigid 3D transform (3x3 orthogonal rotation + world-space translation in cm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AlignTransform {
    pub(crate) rotation: [[f64; 3]; 3],
    pub(crate) translation: [f64; 3],
}

impl Default for AlignTransform {
    fn default() -> Self {
        Self::identity()
    }
}

impl AlignTransform {
    pub(crate) fn identity() -> Self {
        Self {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [0.0, 0.0, 0.0],
        }
    }

    pub(crate) fn is_identity(&self) -> bool {
        let t_zero = self.translation.iter().all(|v| v.abs() <= 1e-9);
        let r_ident = (0..3).all(|r| {
            (0..3).all(|c| {
                let target = if r == c { 1.0 } else { 0.0 };
                (self.rotation[r][c] - target).abs() <= 1e-9
            })
        });
        t_zero && r_ident
    }

    pub(crate) fn apply_point(&self, p: [f64; 3]) -> [f64; 3] {
        let r = self.apply_dir(p);
        [
            r[0] + self.translation[0],
            r[1] + self.translation[1],
            r[2] + self.translation[2],
        ]
    }

    pub(crate) fn apply_dir(&self, d: [f64; 3]) -> [f64; 3] {
        [
            self.rotation[0][0] * d[0] + self.rotation[0][1] * d[1] + self.rotation[0][2] * d[2],
            self.rotation[1][0] * d[0] + self.rotation[1][1] * d[1] + self.rotation[1][2] * d[2],
            self.rotation[2][0] * d[0] + self.rotation[2][1] * d[1] + self.rotation[2][2] * d[2],
        ]
    }

    /// Compose `self` after `first`: `p -> self(first(p))`.
    pub(crate) fn compose(&self, first: &Self) -> Self {
        let mut rotation = [[0.0; 3]; 3];
        for (r, row) in rotation.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = self.rotation[r][0] * first.rotation[0][c]
                    + self.rotation[r][1] * first.rotation[1][c]
                    + self.rotation[r][2] * first.rotation[2][c];
            }
        }
        let rot_t = self.apply_dir(first.translation);
        let translation = [
            rot_t[0] + self.translation[0],
            rot_t[1] + self.translation[1],
            rot_t[2] + self.translation[2],
        ];
        Self {
            rotation,
            translation,
        }
    }

    pub(crate) fn apply_triangles(&self, triangles: &mut [ViewportTriangle]) {
        if self.is_identity() {
            return;
        }
        for tri in triangles {
            for pos in &mut tri.positions {
                let p = self.apply_point([pos[0] as f64, pos[1] as f64, pos[2] as f64]);
                *pos = [p[0] as f32, p[1] as f32, p[2] as f32];
            }
            if let Some(norms) = &mut tri.normals {
                for n in norms {
                    let d = normalize3(self.apply_dir([n[0] as f64, n[1] as f64, n[2] as f64]));
                    *n = [d[0] as f32, d[1] as f32, d[2] as f32];
                }
            }
        }
    }
}

/// Oriented reference plane frame in world coordinates (cm).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AlignPlaneFrame {
    pub(crate) origin: [f64; 3],
    pub(crate) normal: [f64; 3],
    pub(crate) x_axis: [f64; 3],
    pub(crate) y_axis: [f64; 3],
    pub(crate) label: &'static str,
}

impl AlignPlaneFrame {
    pub(crate) fn from_sketch_plane(plane: &SketchPlane, label: &'static str) -> Self {
        let recipe = plane.recipe();
        Self {
            origin: recipe.origin,
            normal: normalize3(plane.normal()),
            x_axis: normalize3(recipe.x_axis),
            y_axis: normalize3(recipe.y_axis),
            label,
        }
    }
}

/// World-space symmetry plane quad extracted from a freeform Box primitive.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SymmetryPlaneQuad {
    pub(crate) frame: AlignPlaneFrame,
    pub(crate) corners: [[f64; 3]; 4],
}

/// Extract world-space control-cage vertices for a freeform Box after applying `transform`.
pub(crate) fn extract_box_control_vertices(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    transform: &AlignTransform,
) -> Vec<[f64; 3]> {
    let (verts, _) = build_box_control_cage(spec);
    verts
        .into_iter()
        .map(|p| transform.apply_point(local_to_world(plane, spec.center_cm, p)))
        .collect()
}

/// Extract displayed symmetry plane quads for a freeform Box after applying `transform`.
pub(crate) fn extract_box_symmetry_planes(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    transform: &AlignTransform,
) -> Vec<SymmetryPlaneQuad> {
    let hx = spec.length_cm * 0.65;
    let hy = spec.width_cm * 0.65;
    let (z0, z1) = match spec.direction {
        FreeformBoxDirection::OneSide => (-spec.height_cm * 0.15, spec.height_cm * 1.15),
        FreeformBoxDirection::Symmetric => (-spec.height_cm * 0.65, spec.height_cm * 0.65),
    };
    let z_mid = (z0 + z1) * 0.5;
    let to_world = |p: [f64; 3]| transform.apply_point(local_to_world(plane, spec.center_cm, p));
    let recipe = plane.recipe();
    let wx = normalize3(transform.apply_dir(recipe.x_axis));
    let wy = normalize3(transform.apply_dir(recipe.y_axis));
    let wn = normalize3(transform.apply_dir(plane.normal()));

    let mut out = Vec::new();
    if spec.symmetry_length {
        out.push(SymmetryPlaneQuad {
            frame: AlignPlaneFrame {
                origin: to_world([0.0, 0.0, z_mid]),
                normal: wx,
                x_axis: wy,
                y_axis: wn,
                label: "Length Symmetry",
            },
            corners: [
                to_world([0.0, -hy, z0]),
                to_world([0.0, hy, z0]),
                to_world([0.0, hy, z1]),
                to_world([0.0, -hy, z1]),
            ],
        });
    }
    if spec.symmetry_width {
        out.push(SymmetryPlaneQuad {
            frame: AlignPlaneFrame {
                origin: to_world([0.0, 0.0, z_mid]),
                normal: wy,
                x_axis: wx,
                y_axis: wn,
                label: "Width Symmetry",
            },
            corners: [
                to_world([-hx, 0.0, z0]),
                to_world([hx, 0.0, z0]),
                to_world([hx, 0.0, z1]),
                to_world([-hx, 0.0, z1]),
            ],
        });
    }
    if spec.symmetry_height {
        out.push(SymmetryPlaneQuad {
            frame: AlignPlaneFrame {
                origin: to_world([0.0, 0.0, z_mid]),
                normal: wn,
                x_axis: wx,
                y_axis: wy,
                label: "Height Symmetry",
            },
            corners: [
                to_world([-hx, -hy, z_mid]),
                to_world([hx, -hy, z_mid]),
                to_world([hx, hy, z_mid]),
                to_world([-hx, hy, z_mid]),
            ],
        });
    }
    out
}

/// Pick the control-cage vertex nearest to the viewport pick ray (`[origin, dir]`).
pub(crate) fn pick_nearest_vertex(line: [[f64; 3]; 2], vertices: &[[f64; 3]]) -> Option<[f64; 3]> {
    let dir = normalize3(line[1]);
    let mut best: Option<(f64, f64, [f64; 3])> = None;
    for &v in vertices {
        let rel = sub3(v, line[0]);
        let t = dot3(rel, dir);
        let closest = add3(line[0], scale3(dir, t));
        let dist = len3(sub3(v, closest));
        if dist <= VERTEX_PICK_RADIUS_CM {
            let better = match best {
                None => true,
                Some((best_dist, best_t, _)) => {
                    dist < best_dist - 1e-4 || ((dist - best_dist).abs() <= 1e-4 && t < best_t)
                }
            };
            if better {
                best = Some((dist, t, v));
            }
        }
    }
    best.map(|(_, _, v)| v)
}

/// Pick the symmetry plane quad hit closest along the viewport pick ray (`[origin, dir]`).
/// Handles both oblique hits (ray-triangle intersection) and edge-on orthographic views.
pub(crate) fn pick_nearest_symmetry_plane(
    line: [[f64; 3]; 2],
    planes: &[SymmetryPlaneQuad],
) -> Option<SymmetryPlaneQuad> {
    let dir = normalize3(line[1]);
    let mut best: Option<(f64, &SymmetryPlaneQuad)> = None;
    for quad in planes {
        let c = quad.corners;
        for tri in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
            if let Some(t) = ray_triangle_intersect(line[0], dir, tri)
                && best.is_none_or(|(best_t, _)| t < best_t)
            {
                best = Some((t, quad));
            }
        }
    }
    if let Some((_, q)) = best {
        return Some(q.clone());
    }
    pick_edge_on_symmetry_plane(line[0], dir, planes)
}

fn pick_edge_on_symmetry_plane(
    origin: [f64; 3],
    dir: [f64; 3],
    planes: &[SymmetryPlaneQuad],
) -> Option<SymmetryPlaneQuad> {
    let mut best: Option<(f64, &SymmetryPlaneQuad)> = None;
    for quad in planes {
        let n = normalize3(quad.frame.normal);
        let plane_dist = dot3(sub3(origin, quad.frame.origin), n).abs();
        if plane_dist > 0.6 {
            continue;
        }
        let t = dot3(sub3(quad.frame.origin, origin), dir);
        let closest = add3(origin, scale3(dir, t));
        let rel = sub3(closest, quad.frame.origin);
        let u_half = len3(sub3(quad.corners[1], quad.corners[0])) * 0.5 + 0.6;
        let v_half = len3(sub3(quad.corners[3], quad.corners[0])) * 0.5 + 0.6;
        let u = dot3(rel, normalize3(quad.frame.x_axis)).abs();
        let v = dot3(rel, normalize3(quad.frame.y_axis)).abs();
        if u <= u_half && v <= v_half && best.is_none_or(|(best_d, _)| plane_dist < best_d) {
            best = Some((plane_dist, quad));
        }
    }
    best.map(|(_, q)| q.clone())
}

/// Compute the rigid transform moving `vertex_world` orthogonally onto `target`.
pub(crate) fn compute_vertex_align_transform(
    vertex_world: [f64; 3],
    target: &AlignPlaneFrame,
    flip: bool,
) -> AlignTransform {
    let n = normalize3(target.normal);
    let dist = dot3(sub3(vertex_world, target.origin), n);
    let translate = scale3(n, -dist);
    if !flip {
        return AlignTransform {
            rotation: AlignTransform::identity().rotation,
            translation: translate,
        };
    }
    let aligned_pt = add3(vertex_world, translate);
    let rot = axis_angle_matrix(normalize3(target.x_axis), std::f64::consts::PI);
    let rot_pt = mat_mul_vec(rot, vertex_world);
    AlignTransform {
        rotation: rot,
        translation: sub3(aligned_pt, rot_pt),
    }
}

/// Compute the rigid transform aligning `source` symmetry plane onto `target` plane.
pub(crate) fn compute_plane_align_transform(
    source: &AlignPlaneFrame,
    target: &AlignPlaneFrame,
    flip: bool,
) -> AlignTransform {
    let src_n = normalize3(source.normal);
    let dst_n = if flip {
        scale3(normalize3(target.normal), -1.0)
    } else {
        normalize3(target.normal)
    };
    let rot = rotation_between_vectors(src_n, dst_n, source.x_axis);
    let rot_origin = mat_mul_vec(rot, source.origin);
    AlignTransform {
        rotation: rot,
        translation: sub3(target.origin, rot_origin),
    }
}

/// Push a small cube marker at `center` so the picked vertex is visible.
pub(crate) fn push_vertex_marker(
    out: &mut Vec<ViewportTriangle>,
    center: [f64; 3],
    h: f64,
    color: [f32; 4],
) {
    let [cx, cy, cz] = center;
    let p = |[dx, dy, dz]: [f64; 3]| [cx + dx, cy + dy, cz + dz];
    let faces = [
        [[-h, -h, h], [h, -h, h], [h, h, h], [-h, h, h]],
        [[-h, -h, -h], [-h, h, -h], [h, h, -h], [h, -h, -h]],
        [[-h, -h, -h], [h, -h, -h], [h, -h, h], [-h, -h, h]],
        [[-h, h, -h], [-h, h, h], [h, h, h], [h, h, -h]],
    ];
    for f in faces {
        push_world_quad(out, f.map(p), color);
    }
}

/// Push a translucent quad indicator representing the selected target reference plane.
pub(crate) fn push_target_plane_indicator(
    out: &mut Vec<ViewportTriangle>,
    target: &AlignPlaneFrame,
    half_extent: f64,
    color: [f32; 4],
) {
    let u = scale3(normalize3(target.x_axis), half_extent);
    let v = scale3(normalize3(target.y_axis), half_extent);
    let o = target.origin;
    push_world_quad(
        out,
        [
            sub3(sub3(o, u), v),
            sub3(add3(o, u), v),
            add3(add3(o, u), v),
            add3(sub3(o, u), v),
        ],
        color,
    );
}

fn rotation_between_vectors(
    from: [f64; 3],
    to: [f64; 3],
    fallback_axis: [f64; 3],
) -> [[f64; 3]; 3] {
    let cos_theta = dot3(from, to).clamp(-1.0, 1.0);
    if cos_theta > 1.0 - 1e-9 {
        return AlignTransform::identity().rotation;
    }
    if cos_theta < -1.0 + 1e-9 {
        return axis_angle_matrix(normalize3(fallback_axis), std::f64::consts::PI);
    }
    let axis = normalize3(cross3(from, to));
    axis_angle_matrix(axis, cos_theta.acos())
}

fn axis_angle_matrix(axis: [f64; 3], angle: f64) -> [[f64; 3]; 3] {
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    let [x, y, z] = axis;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

fn mat_mul_vec(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn ray_triangle_intersect(origin: [f64; 3], dir: [f64; 3], tri: [[f64; 3]; 3]) -> Option<f64> {
    let e1 = sub3(tri[1], tri[0]);
    let e2 = sub3(tri[2], tri[0]);
    let pvec = cross3(dir, e2);
    let det = dot3(e1, pvec);
    if det.abs() <= 1e-9 {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = sub3(origin, tri[0]);
    let u = dot3(tvec, pvec) * inv_det;
    if !(-1e-6..=1.0 + 1e-6).contains(&u) {
        return None;
    }
    let qvec = cross3(tvec, e1);
    let v = dot3(dir, qvec) * inv_det;
    if v < -1e-6 || u + v > 1.0 + 1e-6 {
        return None;
    }
    let t = dot3(e2, qvec) * inv_det;
    t.is_finite().then_some(t)
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

#[cfg(test)]
#[path = "owner_freeform_align_mesh_tests.rs"]
mod tests;
