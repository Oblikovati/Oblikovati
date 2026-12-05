// SPDX-License-Identifier: GPL-2.0-only
//! Unified surface evaluation abstraction for `sketch3d.addSurfaceCurve` (`onFace`,
//! `projectToSurface`, `intersection`, `silhouette`).

use oblikovati_api::Error;
use oblikovati_model::{
    surfacing::primary_surfaces::NurbsSurfacePatch,
    vec3::{cross as cross3, dot as dot3, sub as sub3},
};

/// Resolved surface target sampled uniformly for `sketch3d.addSurfaceCurve`.
pub(super) enum ResolvedSurface {
    Patch {
        body_name: String,
        face_index: usize,
        patch: NurbsSurfacePatch,
    },
    Plane {
        body_name: String,
        face_index: usize,
        origin: [f64; 3],
        x_axis: [f64; 3],
        y_axis: [f64; 3],
        normal: [f64; 3],
    },
    SampledBrep {
        body_name: String,
        face_index: usize,
        u_range: [f64; 2],
        v_range: [f64; 2],
        grid_nu: usize,
        grid_nv: usize,
        points: Vec<[f64; 3]>,
        normals: Vec<[f64; 3]>,
    },
}

pub(super) type PlaneFrame = ([f64; 3], [f64; 3], [f64; 3], [f64; 3]);

impl ResolvedSurface {
    pub(super) fn body_name(&self) -> &str {
        match self {
            Self::Patch { body_name, .. }
            | Self::Plane { body_name, .. }
            | Self::SampledBrep { body_name, .. } => body_name,
        }
    }

    pub(super) fn face_index(&self) -> usize {
        match self {
            Self::Patch { face_index, .. }
            | Self::Plane { face_index, .. }
            | Self::SampledBrep { face_index, .. } => *face_index,
        }
    }

    pub(super) fn representative_frame(&self) -> PlaneFrame {
        match self {
            Self::Plane {
                origin,
                x_axis,
                y_axis,
                normal,
                ..
            } => (*origin, *x_axis, *y_axis, *normal),
            _ => {
                let (o, n) = self.eval_uv(0.5, 0.5);
                let (x, y) = ortho_basis(n);
                (o, x, y, n)
            }
        }
    }

    pub(super) fn eval_uv(&self, u: f64, v: f64) -> ([f64; 3], [f64; 3]) {
        match self {
            Self::Patch { patch, .. } => {
                let pt = patch.eval(u, v);
                let n = patch.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
                (pt, normalize3(n))
            }
            Self::Plane {
                origin,
                x_axis,
                y_axis,
                normal,
                ..
            } => {
                let pt = [
                    origin[0] + u * x_axis[0] + v * y_axis[0],
                    origin[1] + u * x_axis[1] + v * y_axis[1],
                    origin[2] + u * x_axis[2] + v * y_axis[2],
                ];
                (pt, *normal)
            }
            Self::SampledBrep {
                u_range,
                v_range,
                grid_nu,
                grid_nv,
                points,
                normals,
                ..
            } => {
                let su = remap_param(u, *u_range);
                let sv = remap_param(v, *v_range);
                let pt = bilerp_grid(points, *grid_nu, *grid_nv, su, sv);
                let n = normalize3(bilerp_grid(normals, *grid_nu, *grid_nv, su, sv));
                (pt, n)
            }
        }
    }

    pub(super) fn closest_point(&self, target: [f64; 3]) -> ([f64; 3], [f64; 3]) {
        match self {
            Self::Patch { patch, .. } => {
                let ([u, v], pt, _) = patch.closest_point_uv(target);
                let n = normalize3(patch.normal(u, v).unwrap_or([0.0, 0.0, 1.0]));
                (pt, n)
            }
            Self::Plane { origin, normal, .. } => {
                let d = dot3(sub3(target, *origin), *normal);
                let pt = [
                    target[0] - d * normal[0],
                    target[1] - d * normal[1],
                    target[2] - d * normal[2],
                ];
                (pt, *normal)
            }
            Self::SampledBrep {
                grid_nu,
                grid_nv,
                points,
                normals,
                ..
            } => closest_on_grid(points, normals, *grid_nu, *grid_nv, target),
        }
    }

    pub(super) fn project_along(&self, pt: [f64; 3], dir: [f64; 3]) -> Result<[f64; 3], Error> {
        if let Self::Plane { origin, normal, .. } = self {
            let denom = dot3(dir, *normal);
            if denom.abs() <= 1e-12 {
                return Err(Error(
                    "sketch3d.addSurfaceCurve: projection direction is parallel to plane".into(),
                ));
            }
            let t = dot3(sub3(*origin, pt), *normal) / denom;
            return Ok([pt[0] + t * dir[0], pt[1] + t * dir[1], pt[2] + t * dir[2]]);
        }
        let (nu, nv) = (24_usize, 24_usize);
        let mut best_uv = (0.5, 0.5);
        let mut best_d2 = f64::INFINITY;
        for iu in 0..=nu {
            let u = iu as f64 / nu as f64;
            for iv in 0..=nv {
                let v = iv as f64 / nv as f64;
                let d2 = ray_perp_dist2(self.eval_uv(u, v).0, pt, dir);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best_uv = (u, v);
                }
            }
        }
        let (mut u, mut v) = best_uv;
        let mut step = 1.0 / (nu as f64);
        for _ in 0..16 {
            let mut improved = false;
            for du in [-step, 0.0, step] {
                for dv in [-step, 0.0, step] {
                    let cu = (u + du).clamp(0.0, 1.0);
                    let cv = (v + dv).clamp(0.0, 1.0);
                    let d2 = ray_perp_dist2(self.eval_uv(cu, cv).0, pt, dir);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        u = cu;
                        v = cv;
                        improved = true;
                    }
                }
            }
            if !improved {
                step *= 0.5;
            }
        }
        Ok(self.eval_uv(u, v).0)
    }

    pub(super) fn sample_grid(&self, nu: usize, nv: usize) -> Vec<Vec<([f64; 3], [f64; 3])>> {
        let mut rows = Vec::with_capacity(nu + 1);
        for iu in 0..=nu {
            let u = iu as f64 / nu as f64;
            let mut row = Vec::with_capacity(nv + 1);
            for iv in 0..=nv {
                let v = iv as f64 / nv as f64;
                row.push(self.eval_uv(u, v));
            }
            rows.push(row);
        }
        rows
    }

    pub(super) fn signed_distance(&self, pt: [f64; 3]) -> f64 {
        match self {
            Self::Plane { origin, normal, .. } => dot3(sub3(pt, *origin), *normal),
            _ => {
                let (closest, n) = self.closest_point(pt);
                dot3(sub3(pt, closest), n)
            }
        }
    }
}

fn ray_perp_dist2(s: [f64; 3], pt: [f64; 3], dir: [f64; 3]) -> f64 {
    let rel = sub3(s, pt);
    let along = dot3(rel, dir);
    let perp = [
        rel[0] - along * dir[0],
        rel[1] - along * dir[1],
        rel[2] - along * dir[2],
    ];
    dot3(perp, perp)
}

fn remap_param(val: f64, range: [f64; 2]) -> f64 {
    let span = range[1] - range[0];
    if span.abs() <= 1e-12 {
        return 0.5;
    }
    if val >= range[0] - 1e-9 && val <= range[1] + 1e-9 {
        return ((val - range[0]) / span).clamp(0.0, 1.0);
    }
    val.clamp(0.0, 1.0)
}

fn bilerp_grid(grid: &[[f64; 3]], nu: usize, nv: usize, su: f64, sv: f64) -> [f64; 3] {
    if grid.is_empty() {
        return [0.0, 0.0, 0.0];
    }
    let fu = su.clamp(0.0, 1.0) * nu as f64;
    let fv = sv.clamp(0.0, 1.0) * nv as f64;
    let iu0 = (fu.floor() as usize).min(nu.saturating_sub(1));
    let iv0 = (fv.floor() as usize).min(nv.saturating_sub(1));
    let iu1 = (iu0 + 1).min(nu);
    let iv1 = (iv0 + 1).min(nv);
    let tu = (fu - iu0 as f64).clamp(0.0, 1.0);
    let tv = (fv - iv0 as f64).clamp(0.0, 1.0);
    let stride = nv + 1;
    let p00 = grid[iu0 * stride + iv0];
    let p01 = grid[iu0 * stride + iv1];
    let p10 = grid[iu1 * stride + iv0];
    let p11 = grid[iu1 * stride + iv1];
    let mut out = [0.0; 3];
    for k in 0..3 {
        let a = p00[k] * (1.0 - tv) + p01[k] * tv;
        let b = p10[k] * (1.0 - tv) + p11[k] * tv;
        out[k] = a * (1.0 - tu) + b * tu;
    }
    out
}

fn closest_on_grid(
    points: &[[f64; 3]],
    normals: &[[f64; 3]],
    nu: usize,
    nv: usize,
    target: [f64; 3],
) -> ([f64; 3], [f64; 3]) {
    let mut best_idx = 0usize;
    let mut best_d2 = f64::INFINITY;
    for (idx, &p) in points.iter().enumerate() {
        let d = sub3(p, target);
        let d2 = dot3(d, d);
        if d2 < best_d2 {
            best_d2 = d2;
            best_idx = idx;
        }
    }
    let stride = nv + 1;
    let mut su = (best_idx / stride) as f64 / nu.max(1) as f64;
    let mut sv = (best_idx % stride) as f64 / nv.max(1) as f64;
    let mut step = 1.0 / nu.max(1) as f64;
    for _ in 0..14 {
        let mut improved = false;
        for du in [-step, 0.0, step] {
            for dv in [-step, 0.0, step] {
                let cu = (su + du).clamp(0.0, 1.0);
                let cv = (sv + dv).clamp(0.0, 1.0);
                let d = sub3(bilerp_grid(points, nu, nv, cu, cv), target);
                let d2 = dot3(d, d);
                if d2 < best_d2 {
                    best_d2 = d2;
                    su = cu;
                    sv = cv;
                    improved = true;
                }
            }
        }
        if !improved {
            step *= 0.5;
        }
    }
    let p = bilerp_grid(points, nu, nv, su, sv);
    let n = normalize3(bilerp_grid(normals, nu, nv, su, sv));
    (p, n)
}

pub(super) fn ortho_basis(n: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let up = if n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let x = normalize3(cross3(up, n));
    let y = normalize3(cross3(n, x));
    (x, y)
}

pub(super) fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let len = dot3(v, v).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}
