// SPDX-License-Identifier: GPL-2.0-only
//! Calibrated viewport diagnostic shader backed by shared `oblikovati-foundation` math
//! (decoupled from `oblikovati-model`; `VISUAL-ANALYSIS-MATH.md`, #4255 / #4261 / #4304).

pub use oblikovati_foundation::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShaderMode, DraftAngleConfig,
    DraftClassification, IsophoteConfig, LightTunnelConfig, OrientationConfig, ZebraColorScheme,
    ZebraDirection, ZebraShaderConfig,
};

use crate::{ViewportCamera, ViewportTriangle};
use oblikovati_foundation::{DiagnosticShader, Vec3};

const GEOM_EPS: f64 = DiagnosticShader::GEOM_EPS;
const ZEBRA_CYCLES_PER_REPEAT: f64 = DiagnosticShader::ZEBRA_CYCLES_PER_REPEAT;

/// Return the dark or light RGBA colour for a Zebra stripe.
pub const fn zebra_band_rgba(is_dark: bool, scheme: ZebraColorScheme) -> [f32; 4] {
    DiagnosticShader::zebra_band_rgba(is_dark, scheme)
}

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
        if self.mode == DiagnosticShaderMode::Zebra {
            return self.shade_zebra(triangles, view_dir, view_up);
        }
        triangles
            .iter()
            .map(|tri| self.shade_non_zebra_triangle(tri, view_dir))
            .collect()
    }

    fn shade_non_zebra_triangle(
        &self,
        tri: &ViewportTriangle,
        view_dir: [f64; 3],
    ) -> ViewportTriangle {
        if is_diagnostic_exempt(tri) {
            return *tri;
        }
        ViewportTriangle {
            color: self.shade_triangle_color(tri, view_dir),
            ..*tri
        }
    }

    fn shade_triangle_color(&self, tri: &ViewportTriangle, view_dir: [f64; 3]) -> [f32; 4] {
        if let Some(rgba) = self.shade_curvature_mode(tri) {
            return rgba;
        }
        self.shade_reflection_or_angle_mode(centroid_normal(tri), view_dir, tri.color)
    }

    fn shade_curvature_mode(&self, tri: &ViewportTriangle) -> Option<[f32; 4]> {
        let (scalar, is_gaussian) = match self.mode {
            DiagnosticShaderMode::GaussianCurvature => (discrete_triangle_curvature(tri).3, true),
            DiagnosticShaderMode::MeanCurvature => (discrete_triangle_curvature(tri).2, false),
            DiagnosticShaderMode::MinCurvature => (discrete_triangle_curvature(tri).0, false),
            DiagnosticShaderMode::MaxCurvature => (discrete_triangle_curvature(tri).1, false),
            _ => return None,
        };
        Some(DiagnosticShader::eval_curvature_color_rgba(
            scalar,
            is_gaussian,
            &self.curvature,
        ))
    }

    fn shade_reflection_or_angle_mode(
        &self,
        normal: [f64; 3],
        view_dir: [f64; 3],
        fallback: [f32; 4],
    ) -> [f32; 4] {
        self.eval_reflection_or_angle(normal, view_dir)
            .unwrap_or(fallback)
    }

    fn eval_reflection_or_angle(&self, normal: [f64; 3], view_dir: [f64; 3]) -> Option<[f32; 4]> {
        use DiagnosticShaderMode::{
            ClayAo, DraftAngle, HighlightLines, Isophote, LightTunnel, Orientation,
        };
        match self.mode {
            HighlightLines | LightTunnel => {
                DiagnosticShader::eval_light_tunnel_rgba(normal, view_dir, &self.light_tunnel)
            }
            Isophote => DiagnosticShader::eval_isophote_rgba(normal, view_dir, &self.isophote),
            DraftAngle => DiagnosticShader::eval_draft_angle_rgba(normal, &self.draft),
            Orientation => {
                DiagnosticShader::eval_orientation_rgba(normal, view_dir, &self.orientation)
            }
            ClayAo => DiagnosticShader::eval_clay_ao_rgba(normal, view_dir, None, &self.clay_ao),
            _ => None,
        }
    }

    fn shade_zebra(
        &self,
        triangles: &[ViewportTriangle],
        view_dir: [f64; 3],
        view_up: [f64; 3],
    ) -> Vec<ViewportTriangle> {
        let flat_scale = adaptive_flat_cycle_scale(triangles);
        let duty = self.zebra.thickness.clamp(0.01, 0.99) as f32;
        let mut out = Vec::with_capacity(triangles.len().saturating_mul(2));
        for tri in triangles {
            if is_diagnostic_exempt(tri) {
                out.push(*tri);
                continue;
            }
            let coords = self.zebra_triangle_cycles(tri, view_dir, view_up, flat_scale);
            slice_zebra_triangle(tri, coords, duty, self.zebra.color_scheme, &mut out);
        }
        out
    }

    fn zebra_triangle_cycles(
        &self,
        tri: &ViewportTriangle,
        view_dir: [f64; 3],
        view_up: [f64; 3],
        flat_scale: f32,
    ) -> [f32; 3] {
        let repeats = self.zebra.repeats.max(1e-6);
        let normals = vertex_normals(tri);
        let coords = normals.map(|n| self.zebra_vertex_cycle(n, view_dir, view_up, repeats));
        let span =
            coords[0].max(coords[1]).max(coords[2]) - coords[0].min(coords[1]).min(coords[2]);
        if span > 1e-4 {
            return coords.map(|c| c as f32);
        }
        // Planar face with uniform normal: project reflection parallax so flat faces show bands.
        let step = flat_scale * repeats as f32;
        tri.positions
            .map(|p| coords[0] as f32 + (p[0] + p[1] + p[2]) * step)
    }

    fn zebra_vertex_cycle(
        &self,
        normal: [f64; 3],
        view_dir: [f64; 3],
        view_up: [f64; 3],
        repeats: f64,
    ) -> f64 {
        DiagnosticShader::eval_zebra_screen_coord(normal, view_dir, view_up, &self.zebra)
            .unwrap_or(0.0)
            * ZEBRA_CYCLES_PER_REPEAT
            * repeats
    }
}

#[derive(Clone, Copy)]
struct BandVertex {
    pos: [f32; 3],
    norm: Option<[f32; 3]>,
    coord: f32,
}

#[derive(Clone, Copy)]
struct BandEmitSpec {
    lo: f32,
    hi: f32,
    color: [f32; 4],
    face_index: Option<usize>,
}

impl BandEmitSpec {
    /// One zebra band `[lo, hi]` in cycle coordinates, painted `color` and tagged with its face.
    fn new(lo: f32, hi: f32, color: [f32; 4], face_index: Option<usize>) -> Self {
        Self {
            lo,
            hi,
            color,
            face_index,
        }
    }
}

fn slice_zebra_triangle(
    tri: &ViewportTriangle,
    coords: [f32; 3],
    duty: f32,
    scheme: ZebraColorScheme,
    out: &mut Vec<ViewportTriangle>,
) {
    let min_c = coords[0].min(coords[1]).min(coords[2]);
    let max_c = coords[0].max(coords[1]).max(coords[2]);
    if !min_c.is_finite() || !max_c.is_finite() {
        return out.push(*tri);
    }
    let (cyc_min, cyc_max) = (min_c.floor() as i64, max_c.floor() as i64);
    if (cyc_max - cyc_min) * 2 > MAX_BANDS_PER_TRIANGLE {
        let color = zebra_band_rgba(min_c.rem_euclid(1.0) < duty, scheme);
        return out.push(ViewportTriangle { color, ..*tri });
    }
    emit_zebra_cycles(tri, coords, cyc_min..=cyc_max, duty, scheme, out);
}

fn emit_zebra_cycles(
    tri: &ViewportTriangle,
    coords: [f32; 3],
    cycles: std::ops::RangeInclusive<i64>,
    duty: f32,
    scheme: ZebraColorScheme,
    out: &mut Vec<ViewportTriangle>,
) {
    let verts = band_vertices(tri, coords);
    for cyc in cycles {
        emit_one_zebra_cycle(&verts, cyc as f32, duty, scheme, tri.face_index, out);
    }
}

fn band_vertices(tri: &ViewportTriangle, coords: [f32; 3]) -> [BandVertex; 3] {
    [0, 1, 2].map(|i| BandVertex {
        pos: tri.positions[i],
        norm: tri.normals.map(|ns| ns[i]),
        coord: coords[i],
    })
}

fn emit_one_zebra_cycle(
    verts: &[BandVertex; 3],
    base: f32,
    duty: f32,
    scheme: ZebraColorScheme,
    face_index: Option<usize>,
    out: &mut Vec<ViewportTriangle>,
) {
    let split = base + duty;
    let dark = zebra_band_rgba(true, scheme);
    let light = zebra_band_rgba(false, scheme);
    emit_clipped_band(verts, BandEmitSpec::new(base, split, dark, face_index), out);
    emit_clipped_band(
        verts,
        BandEmitSpec::new(split, base + 1.0, light, face_index),
        out,
    );
}

fn emit_clipped_band(verts: &[BandVertex; 3], spec: BandEmitSpec, out: &mut Vec<ViewportTriangle>) {
    let clipped_lo = clip_polygon(verts, |v| v.coord >= spec.lo, spec.lo);
    if clipped_lo.len() < 3 {
        return;
    }
    let clipped = clip_polygon(&clipped_lo, |v| v.coord <= spec.hi, spec.hi);
    if clipped.len() >= 3 {
        triangulate_clipped_fan(&clipped, spec, out);
    }
}

fn triangulate_clipped_fan(
    clipped: &[BandVertex],
    spec: BandEmitSpec,
    out: &mut Vec<ViewportTriangle>,
) {
    let a = clipped[0];
    for p in clipped[1..].windows(2) {
        let normals = a
            .norm
            .zip(p[0].norm)
            .zip(p[1].norm)
            .map(|((n0, n1), n2)| [n0, n1, n2]);
        out.push(ViewportTriangle {
            positions: [a.pos, p[0].pos, p[1].pos],
            normals,
            color: spec.color,
            face_index: spec.face_index,
        });
    }
}

fn clip_polygon(
    poly: &[BandVertex],
    inside: impl Fn(BandVertex) -> bool,
    plane: f32,
) -> Vec<BandVertex> {
    let Some(&first_prev) = poly.last() else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(poly.len() + 1);
    let mut prev = first_prev;
    for &curr in poly {
        push_clipped_edge(&mut out, prev, curr, &inside, plane);
        prev = curr;
    }
    out
}

fn push_clipped_edge(
    out: &mut Vec<BandVertex>,
    prev: BandVertex,
    curr: BandVertex,
    inside: &impl Fn(BandVertex) -> bool,
    plane: f32,
) {
    let (prev_in, curr_in) = (inside(prev), inside(curr));
    if curr_in != prev_in {
        out.push(lerp_vertex(prev, curr, plane));
    }
    if curr_in {
        out.push(curr);
    }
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
    let mut bounds = (f32::INFINITY, f32::NEG_INFINITY);
    for tri in triangles.iter().filter(|t| !is_diagnostic_exempt(t)) {
        bounds = extend_sum_bounds(bounds, &tri.positions);
    }
    let span = bounds.1 - bounds.0;
    if span.is_finite() && span > 1e-6 {
        FLAT_TARGET_BAND_CYCLES / span
    } else {
        1.0
    }
}

fn extend_sum_bounds(mut bounds: (f32, f32), positions: &[[f32; 3]; 3]) -> (f32, f32) {
    for pos in positions {
        let p = pos[0] + pos[1] + pos[2];
        if p.is_finite() {
            bounds.0 = bounds.0.min(p);
            bounds.1 = bounds.1.max(p);
        }
    }
    bounds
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
    Vec3::normalize(sum, GEOM_EPS).unwrap_or(ns[0])
}

/// Estimate discrete `(k1, k2, mean_H, gaussian_K)` on a triangle using its first and second
/// fundamental forms in the Alias sign convention (outward convex sphere -> `k < 0`, `K > 0`).
fn discrete_triangle_curvature(tri: &ViewportTriangle) -> (f64, f64, f64, f64) {
    let p = tri.positions.map(|v| v.map(f64::from));
    let n = vertex_normals(tri);
    let (e1, e2) = (Vec3::sub(p[1], p[0]), Vec3::sub(p[2], p[0]));
    let (dn1, dn2) = (Vec3::sub(n[1], n[0]), Vec3::sub(n[2], n[0]));
    let i_form = [Vec3::dot(e1, e1), Vec3::dot(e1, e2), Vec3::dot(e2, e2)];
    let ii_form = [
        -Vec3::dot(e1, dn1),
        -0.5 * (Vec3::dot(e1, dn2) + Vec3::dot(e2, dn1)),
        -Vec3::dot(e2, dn2),
    ];
    principal_curvatures_from_forms(i_form, ii_form)
}

fn principal_curvatures_from_forms(
    [e, f, g]: [f64; 3],
    [l, m, n]: [f64; 3],
) -> (f64, f64, f64, f64) {
    let det_i = e * g - f * f;
    if !det_i.is_finite() || det_i <= GEOM_EPS {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let gaussian = (l * n - m * m) / det_i;
    let mean = (e * n - 2.0 * f * m + g * l) / (2.0 * det_i);
    let disc = (mean * mean - gaussian).max(0.0).sqrt();
    (mean - disc, mean + disc, mean, gaussian)
}

fn camera_view_dir(camera: ViewportCamera) -> [f64; 3] {
    let delta = std::array::from_fn(|i| camera.eye[i] - camera.target[i]);
    Vec3::normalize(delta, GEOM_EPS).unwrap_or([0.0, 0.0, 1.0])
}

fn camera_view_up(camera: ViewportCamera, view_dir: [f64; 3]) -> [f64; 3] {
    if let Some(up) = Vec3::normalize(camera.up, GEOM_EPS)
        && Vec3::cross(up, view_dir).iter().map(|v| v * v).sum::<f64>() > GEOM_EPS
    {
        return up;
    }
    if view_dir[1].abs() < 0.95 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    }
}

#[cfg(test)]
mod tests;
