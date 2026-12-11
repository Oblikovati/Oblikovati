// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated viewport diagnostic shader consuming `oblikovati-model::surfacing::diagnostics`
//! (`VISUAL-ANALYSIS-MATH.md`, Milestone M49 P3, #4255 / #4261).

use crate::{ViewportCamera, ViewportTriangle};
use oblikovati_model::surfacing::diagnostics::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShaderMode, DraftAngleConfig, IsophoteConfig,
    LightTunnelConfig, OrientationConfig, ZebraShaderConfig, eval_clay_ao_rgba,
    eval_curvature_color_rgba, eval_draft_angle_rgba, eval_isophote_rgba, eval_light_tunnel_rgba,
    eval_orientation_rgba, eval_zebra_screen_coord, zebra_band_rgba,
};

const GEOM_EPS: f64 = 1e-12;
const ZEBRA_CYCLES_PER_REPEAT: f64 = 8.0;
const FLAT_TARGET_BAND_CYCLES: f32 = 5.0;
const MAX_BANDS_PER_TRIANGLE: i64 = 64;

/// Active viewport diagnostic shading mode and calibrated parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportDiagnosticShader {
    pub mode: DiagnosticShaderMode,
    pub zebra: ZebraShaderConfig,
    pub light_tunnel: LightTunnelConfig,
    pub isophote: IsophoteConfig,
    pub draft: DraftAngleConfig,
    pub curvature: CurvatureColorConfig,
    pub orientation: OrientationConfig,
    pub clay_ao: ClayAoConfig,
}

impl ViewportDiagnosticShader {
    /// Construct a calibrated viewport diagnostic shader for `mode` using reference defaults.
    ///
    /// Example: `let shader = ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::Zebra);`
    pub fn from_mode(mode: DiagnosticShaderMode) -> Self {
        Self {
            mode,
            zebra: ZebraShaderConfig::default(),
            light_tunnel: LightTunnelConfig::default(),
            isophote: IsophoteConfig::default(),
            draft: DraftAngleConfig::default(),
            curvature: CurvatureColorConfig::default(),
            orientation: OrientationConfig::default(),
            clay_ao: ClayAoConfig::default(),
        }
    }

    /// Shade `triangles` for live viewport submission using the active `camera` view frame.
    ///
    /// Example: `let shaded = shader.shade_scene(&scene.triangles, ViewportCamera::default());`
    pub fn shade_scene(
        &self,
        triangles: &[ViewportTriangle],
        camera: ViewportCamera,
    ) -> Vec<ViewportTriangle> {
        let view_dir = camera_view_dir(camera);
        let view_up = camera_view_up(camera, view_dir);
        match self.mode {
            DiagnosticShaderMode::Zebra => self.shade_zebra(triangles, view_dir, view_up),
            _ => triangles
                .iter()
                .map(|tri| {
                    if is_diagnostic_exempt(tri) {
                        *tri
                    } else {
                        ViewportTriangle {
                            color: self.shade_triangle_color(tri, view_dir, view_up),
                            ..*tri
                        }
                    }
                })
                .collect(),
        }
    }

    fn shade_triangle_color(
        &self,
        tri: &ViewportTriangle,
        view_dir: [f64; 3],
        _view_up: [f64; 3],
    ) -> [f32; 4] {
        let normal = centroid_normal(tri);
        match self.mode {
            DiagnosticShaderMode::Zebra => tri.color,
            DiagnosticShaderMode::HighlightLines | DiagnosticShaderMode::LightTunnel => {
                eval_light_tunnel_rgba(normal, view_dir, &self.light_tunnel).unwrap_or(tri.color)
            }
            DiagnosticShaderMode::Isophote => {
                eval_isophote_rgba(normal, view_dir, &self.isophote).unwrap_or(tri.color)
            }
            DiagnosticShaderMode::GaussianCurvature => {
                let (_, _, _, k) = discrete_triangle_curvature(tri);
                eval_curvature_color_rgba(k, true, &self.curvature)
            }
            DiagnosticShaderMode::MeanCurvature => {
                let (_, _, h, _) = discrete_triangle_curvature(tri);
                eval_curvature_color_rgba(h, false, &self.curvature)
            }
            DiagnosticShaderMode::MinCurvature => {
                let (k1, _, _, _) = discrete_triangle_curvature(tri);
                eval_curvature_color_rgba(k1, false, &self.curvature)
            }
            DiagnosticShaderMode::MaxCurvature => {
                let (_, k2, _, _) = discrete_triangle_curvature(tri);
                eval_curvature_color_rgba(k2, false, &self.curvature)
            }
            DiagnosticShaderMode::DraftAngle => {
                eval_draft_angle_rgba(normal, &self.draft).unwrap_or(tri.color)
            }
            DiagnosticShaderMode::Orientation => {
                eval_orientation_rgba(normal, view_dir, &self.orientation).unwrap_or(tri.color)
            }
            DiagnosticShaderMode::ClayAo => {
                eval_clay_ao_rgba(normal, view_dir, None, &self.clay_ao).unwrap_or(tri.color)
            }
        }
    }

    fn shade_zebra(
        &self,
        triangles: &[ViewportTriangle],
        view_dir: [f64; 3],
        view_up: [f64; 3],
    ) -> Vec<ViewportTriangle> {
        let flat_scale = adaptive_flat_cycle_scale(triangles);
        let repeats = self.zebra.repeats.max(1e-6);
        let duty = self.zebra.thickness.clamp(0.01, 0.99) as f32;
        let mut out = Vec::with_capacity(triangles.len().saturating_mul(2));
        for tri in triangles {
            if is_diagnostic_exempt(tri) {
                out.push(*tri);
                continue;
            }
            let normals = vertex_normals(tri);
            let coords = [0, 1, 2].map(|i| {
                eval_zebra_screen_coord(normals[i], view_dir, view_up, &self.zebra).unwrap_or(0.0)
                    * ZEBRA_CYCLES_PER_REPEAT
                    * repeats
            });
            let min_c = coords[0].min(coords[1]).min(coords[2]);
            let max_c = coords[0].max(coords[1]).max(coords[2]);
            let cycle_coords = if (max_c - min_c) > 1e-4 {
                coords.map(|c| c as f32)
            } else {
                // Planar face with uniform normal: project finite-distance reflection parallax
                // across the face so planar solids still display alternating zebra bands.
                [0, 1, 2].map(|i| {
                    let p = tri.positions[i];
                    coords[0] as f32 + (p[0] + p[1] + p[2]) * flat_scale * repeats as f32
                })
            };
            slice_zebra_triangle(tri, cycle_coords, duty, self.zebra.color_scheme, &mut out);
        }
        out
    }
}

#[derive(Clone, Copy)]
struct BandVertex {
    pos: [f32; 3],
    norm: Option<[f32; 3]>,
    coord: f32,
}

fn slice_zebra_triangle(
    tri: &ViewportTriangle,
    cycle_coords: [f32; 3],
    duty: f32,
    scheme: oblikovati_model::surfacing::diagnostics::ZebraColorScheme,
    out: &mut Vec<ViewportTriangle>,
) {
    let verts = [0, 1, 2].map(|i| BandVertex {
        pos: tri.positions[i],
        norm: tri.normals.map(|ns| ns[i]),
        coord: cycle_coords[i],
    });
    let min_c = cycle_coords[0].min(cycle_coords[1]).min(cycle_coords[2]);
    let max_c = cycle_coords[0].max(cycle_coords[1]).max(cycle_coords[2]);
    if !min_c.is_finite() || !max_c.is_finite() {
        out.push(*tri);
        return;
    }
    let cyc_min = min_c.floor() as i64;
    let cyc_max = max_c.floor() as i64;
    if (cyc_max - cyc_min) * 2 > MAX_BANDS_PER_TRIANGLE {
        let phase = min_c.rem_euclid(1.0);
        let color = zebra_band_rgba(phase < duty, scheme);
        out.push(ViewportTriangle { color, ..*tri });
        return;
    }
    for cyc in cyc_min..=cyc_max {
        let base = cyc as f32;
        let split = base + duty;
        let next = base + 1.0;
        emit_clipped_band(
            &verts,
            base,
            split,
            zebra_band_rgba(true, scheme),
            tri.face_index,
            out,
        );
        emit_clipped_band(
            &verts,
            split,
            next,
            zebra_band_rgba(false, scheme),
            tri.face_index,
            out,
        );
    }
}

fn emit_clipped_band(
    verts: &[BandVertex; 3],
    lo: f32,
    hi: f32,
    color: [f32; 4],
    face_index: Option<usize>,
    out: &mut Vec<ViewportTriangle>,
) {
    let clipped_lo = clip_polygon(verts, |v| v.coord >= lo, lo);
    if clipped_lo.len() < 3 {
        return;
    }
    let clipped = clip_polygon(&clipped_lo, |v| v.coord <= hi, hi);
    if clipped.len() < 3 {
        return;
    }
    let anchor = clipped[0];
    for pair in clipped[1..].windows(2) {
        let normals = anchor
            .norm
            .zip(pair[0].norm)
            .zip(pair[1].norm)
            .map(|((n0, n1), n2)| [n0, n1, n2]);
        out.push(ViewportTriangle {
            positions: [anchor.pos, pair[0].pos, pair[1].pos],
            normals,
            color,
            face_index,
        });
    }
}

fn clip_polygon(
    poly: &[BandVertex],
    inside: impl Fn(BandVertex) -> bool,
    plane: f32,
) -> Vec<BandVertex> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    let Some(&last) = poly.last() else {
        return out;
    };
    let mut prev = last;
    let mut prev_in = inside(prev);
    for &curr in poly {
        let curr_in = inside(curr);
        if curr_in != prev_in {
            out.push(lerp_vertex(prev, curr, plane));
        }
        if curr_in {
            out.push(curr);
        }
        prev = curr;
        prev_in = curr_in;
    }
    out
}

fn lerp_vertex(a: BandVertex, b: BandVertex, plane: f32) -> BandVertex {
    let denom = b.coord - a.coord;
    let t = if denom.abs() > 1e-6 {
        ((plane - a.coord) / denom).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let pos = std::array::from_fn(|i| a.pos[i] + (b.pos[i] - a.pos[i]) * t);
    let norm = a
        .norm
        .zip(b.norm)
        .map(|(na, nb)| std::array::from_fn(|i| na[i] + (nb[i] - na[i]) * t));
    BandVertex {
        pos,
        norm,
        coord: plane,
    }
}

/// Non-face viewport overlays (isoparms, CVs, hulls, curves, arrows, section caps) carry no
/// B-rep face index or smooth vertex normals and must retain their unshaded colors under
/// Zebra and all other diagnostic shading modes (M49 Section 5j, #4255).
fn is_diagnostic_exempt(tri: &ViewportTriangle) -> bool {
    tri.face_index.is_none() && tri.normals.is_none()
}

fn adaptive_flat_cycle_scale(triangles: &[ViewportTriangle]) -> f32 {
    let mut min_p = f32::INFINITY;
    let mut max_p = f32::NEG_INFINITY;
    for tri in triangles {
        if is_diagnostic_exempt(tri) {
            continue;
        }
        for pos in tri.positions {
            let p = pos[0] + pos[1] + pos[2];
            if p.is_finite() {
                min_p = min_p.min(p);
                max_p = max_p.max(p);
            }
        }
    }
    let span = max_p - min_p;
    if span.is_finite() && span > 1e-6 {
        FLAT_TARGET_BAND_CYCLES / span
    } else {
        1.0
    }
}

fn vertex_normals(tri: &ViewportTriangle) -> [[f64; 3]; 3] {
    let raw = tri
        .normals
        .unwrap_or_else(|| [crate::render_normal::triangle_normal(tri.positions); 3]);
    raw.map(|n| n.map(f64::from))
}

fn centroid_normal(tri: &ViewportTriangle) -> [f64; 3] {
    let ns = vertex_normals(tri);
    let sum = [
        ns[0][0] + ns[1][0] + ns[2][0],
        ns[0][1] + ns[1][1] + ns[2][1],
        ns[0][2] + ns[1][2] + ns[2][2],
    ];
    vec3_normalize(sum, GEOM_EPS).unwrap_or(ns[0])
}

/// Estimate discrete `(k1, k2, mean_H, gaussian_K)` on a triangle using its first and second
/// fundamental forms in the Alias sign convention (outward convex sphere -> `k < 0`, `K > 0`).
fn discrete_triangle_curvature(tri: &ViewportTriangle) -> (f64, f64, f64, f64) {
    let p = tri.positions.map(|v| v.map(f64::from));
    let n = vertex_normals(tri);
    let e1 = vec3_sub(p[1], p[0]);
    let e2 = vec3_sub(p[2], p[0]);
    let dn1 = vec3_sub(n[1], n[0]);
    let dn2 = vec3_sub(n[2], n[0]);
    let first_e = vec3_dot(e1, e1);
    let first_f = vec3_dot(e1, e2);
    let first_g = vec3_dot(e2, e2);
    let det_i = first_e * first_g - first_f * first_f;
    if !det_i.is_finite() || det_i <= GEOM_EPS {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let sec_l = -vec3_dot(e1, dn1);
    let sec_m = -0.5 * (vec3_dot(e1, dn2) + vec3_dot(e2, dn1));
    let sec_n = -vec3_dot(e2, dn2);
    let gaussian = (sec_l * sec_n - sec_m * sec_m) / det_i;
    let mean = (first_e * sec_n - 2.0 * first_f * sec_m + first_g * sec_l) / (2.0 * det_i);
    let disc = (mean * mean - gaussian).max(0.0).sqrt();
    let k1 = mean - disc;
    let k2 = mean + disc;
    (k1, k2, mean, gaussian)
}

fn camera_view_dir(camera: ViewportCamera) -> [f64; 3] {
    let delta = std::array::from_fn(|i| camera.eye[i] - camera.target[i]);
    vec3_normalize(delta, GEOM_EPS).unwrap_or([0.0, 0.0, 1.0])
}

fn camera_view_up(camera: ViewportCamera, view_dir: [f64; 3]) -> [f64; 3] {
    if let Some(up) = vec3_normalize(camera.up, GEOM_EPS)
        && vec3_cross(up, view_dir).iter().map(|v| v * v).sum::<f64>() > GEOM_EPS
    {
        return up;
    }
    if view_dir[1].abs() < 0.95 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn vec3_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn vec3_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn vec3_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn vec3_normalize(v: [f64; 3], tol: f64) -> Option<[f64; 3]> {
    let len = vec3_dot(v, v).sqrt();
    (len.is_finite() && len > tol).then(|| [v[0] / len, v[1] / len, v[2] / len])
}
