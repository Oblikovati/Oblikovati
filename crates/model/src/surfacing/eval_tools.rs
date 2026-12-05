// SPDX-License-Identifier: GPL-2.0-only
//! Class-A surfacing evaluation & utility tools: horizon lines, mesh mass properties,
//! min/max curvature extrema, pedestrian protection WAD curves, object-to-plane deviation,
//! visual clip planes, section sorting, and surface geometry inspection (#4255, #4256, #4261).

use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::diagnostics::sample_surface_curvature_grid;
use crate::surfacing::mesh::{TriangleMesh, slice_mesh_with_plane};
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, SkinOptions};
use crate::surfacing::studio::DisplayLayerManager;
use crate::surfacing::trim_extend::CurveOnSurface2D;
use crate::vec3;
use std::collections::HashMap;
use std::ops::Range;

/// Closed/open mesh mass properties report (surface area, volume, centroid).
#[derive(Clone, Debug, PartialEq)]
pub struct MassPropertiesReport {
    pub surface_area_mm2: f64,
    pub volume_mm3: Option<f64>,
    pub volume_label: String,
    pub centroid: [f64; 3],
}

/// Curvature extremum locator marker (`"min"`, `"max"`, or `"constant"`).
#[derive(Clone, Debug, PartialEq)]
pub struct CurvatureExtremumMarker {
    pub label: String,
    pub position: [f64; 3],
    pub kappa: f64,
}

/// Signed distance deviation summary from sampled points to a reference plane.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneDeviationResult {
    pub min_signed: f64,
    pub max_signed: f64,
    pub mean_signed: f64,
    pub max_abs: f64,
}

/// Geometric inspection summary for a NURBS surface patch (Query Edit alternate pick).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceGeoReport {
    pub u_degree: usize,
    pub v_degree: usize,
    pub u_spans: usize,
    pub v_spans: usize,
    pub poles_u: usize,
    pub poles_v: usize,
}

/// Associative construction history record for a Skin surface (Query Edit / Visual Orientation).
#[derive(Clone, Debug, PartialEq)]
pub struct SkinHistoryRecord {
    pub options: SkinOptions,
    pub input_curves: Vec<NurbsCurve3D>,
    pub input_curves_highlighted: bool,
    pub options_open: bool,
}

/// Live visual clip plane state for half-space viewport clipping and section display.
#[derive(Clone, Debug, PartialEq)]
pub struct VisualClipState {
    pub enabled: bool,
    pub plane_origin: [f64; 3],
    pub plane_normal: [f64; 3],
    pub visible_triangles: usize,
    pub section_polylines: Vec<Vec<[f64; 3]>>,
}

impl Default for VisualClipState {
    fn default() -> Self {
        Self {
            enabled: false,
            plane_origin: [0.0, 0.0, 0.0],
            plane_normal: [1.0, 0.0, 0.0],
            visible_triangles: 0,
            section_polylines: Vec::new(),
        }
    }
}

impl VisualClipState {
    /// Enable visual clipping on `mesh` using the configured clip plane, returning section polylines.
    pub fn enable_on_mesh(&mut self, mesh: &TriangleMesh) -> Result<(), String> {
        self.enabled = true;
        self.section_polylines = slice_mesh_with_plane(mesh, self.plane_origin, self.plane_normal)
            .map_err(|e| e.to_string())?;
        self.visible_triangles = mesh
            .triangles
            .iter()
            .filter(|&&[a, b, c]| {
                let centroid = [
                    (mesh.vertices[a][0] + mesh.vertices[b][0] + mesh.vertices[c][0]) / 3.0,
                    (mesh.vertices[a][1] + mesh.vertices[b][1] + mesh.vertices[c][1]) / 3.0,
                    (mesh.vertices[a][2] + mesh.vertices[b][2] + mesh.vertices[c][2]) / 3.0,
                ];
                !self.is_point_clipped(centroid)
            })
            .count();
        Ok(())
    }

    /// Return `true` when clipping is enabled and `pt` lies on the clipped-away negative half-space.
    pub fn is_point_clipped(&self, pt: [f64; 3]) -> bool {
        if !self.enabled {
            return false;
        }
        let d = vec3::sub(pt, self.plane_origin);
        vec3::dot(d, self.plane_normal) < 0.0
    }
}

/// Inspect a `NurbsSurfacePatch` for Query Edit degree, span, and pole counts.
pub fn inspect_surface_geometry(patch: &NurbsSurfacePatch) -> SurfaceGeoReport {
    SurfaceGeoReport {
        u_degree: patch.u_degree,
        v_degree: patch.v_degree,
        u_spans: patch.poles_u().saturating_sub(patch.u_degree),
        v_spans: patch.poles_v().saturating_sub(patch.v_degree),
        poles_u: patch.poles_u(),
        poles_v: patch.poles_v(),
    }
}

/// Compute signed volume of a slice of triangles in `mesh`.
pub fn signed_mesh_volume(mesh: &TriangleMesh, range: Range<usize>) -> f64 {
    let mut vol6 = 0.0_f64;
    for &[ia, ib, ic] in &mesh.triangles[range] {
        let a = mesh.vertices[ia];
        let b = mesh.vertices[ib];
        let c = mesh.vertices[ic];
        vol6 += vec3::dot(a, vec3::cross(b, c));
    }
    vol6 / 6.0
}

/// Return `true` when every undirected edge in `mesh` is shared by exactly two triangles.
pub fn is_mesh_closed(mesh: &TriangleMesh) -> bool {
    let mut edge_counts: HashMap<(usize, usize), usize> = HashMap::new();
    for &[a, b, c] in &mesh.triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let key = if u < v { (u, v) } else { (v, u) };
            *edge_counts.entry(key).or_insert(0) += 1;
        }
    }
    !edge_counts.is_empty() && edge_counts.values().all(|&count| count == 2)
}

/// Compute surface area, closed-shell volume (or `"open"`), and volume centroid for `mesh`.
pub fn compute_mesh_mass_properties(mesh: &TriangleMesh) -> MassPropertiesReport {
    let area = mesh.surface_area();
    if !is_mesh_closed(mesh) {
        return MassPropertiesReport {
            surface_area_mm2: area,
            volume_mm3: None,
            volume_label: "open".to_string(),
            centroid: [0.0; 3],
        };
    }
    let mut vol6 = 0.0_f64;
    let mut cx = 0.0_f64;
    let mut cy = 0.0_f64;
    let mut cz = 0.0_f64;
    for &[ia, ib, ic] in &mesh.triangles {
        let a = mesh.vertices[ia];
        let b = mesh.vertices[ib];
        let c = mesh.vertices[ic];
        let v6 = vec3::dot(a, vec3::cross(b, c));
        vol6 += v6;
        cx += v6 * (a[0] + b[0] + c[0]);
        cy += v6 * (a[1] + b[1] + c[1]);
        cz += v6 * (a[2] + b[2] + c[2]);
    }
    let volume = (vol6 / 6.0).abs();
    let centroid = if vol6.abs() > 1e-12 {
        [cx / (4.0 * vol6), cy / (4.0 * vol6), cz / (4.0 * vol6)]
    } else {
        [0.0; 3]
    };
    MassPropertiesReport {
        surface_area_mm2: area,
        volume_mm3: Some(volume),
        volume_label: format!("{volume:.2}"),
        centroid,
    }
}

/// Extract zero-crossing silhouette (`N · view_dir = 0`) curve-on-surface polylines.
pub fn extract_horizon_cos(
    patch: &NurbsSurfacePatch,
    view_dir: [f64; 3],
) -> Vec<CurveOnSurface2D> {
    let v = vec3::normalize(view_dir, 1e-12).unwrap_or([0.0, 0.0, 1.0]);
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let nu = 24usize;
    let nv = 24usize;
    let mut uv_pts = Vec::new();
    for iu in 0..=nu {
        let u = u0 + (iu as f64 / nu as f64) * (u1 - u0);
        for iv in 0..nv {
            let va = v0 + (iv as f64 / nv as f64) * (v1 - v0);
            let vb = v0 + ((iv + 1) as f64 / nv as f64) * (v1 - v0);
            let (Some(na), Some(nb)) = (patch.normal(u, va), patch.normal(u, vb)) else {
                continue;
            };
            let fa = vec3::dot(na, v);
            let fb = vec3::dot(nb, v);
            if (fa <= 0.0 && fb >= 0.0) || (fa >= 0.0 && fb <= 0.0) {
                let denom = fb - fa;
                let t = if denom.abs() > 1e-12 {
                    (-fa / denom).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                uv_pts.push([u, va + t * (vb - va)]);
            }
        }
    }
    if uv_pts.len() < 2 {
        return Vec::new();
    }
    let n = uv_pts.len();
    let mut knots = vec![0.0, 0.0];
    for i in 1..(n - 1) {
        knots.push(i as f64 / (n - 1) as f64);
    }
    knots.push(1.0);
    knots.push(1.0);
    vec![CurveOnSurface2D {
        degree: 1,
        control_points: uv_pts,
        knots,
        max_3d_residual: 0.0,
    }]
}

/// Evaluate min/max mean-curvature extrema on an interior `nu × nv` grid of `patch`.
pub fn evaluate_min_max_curvature(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
) -> Vec<CurvatureExtremumMarker> {
    let grid = sample_surface_curvature_grid(patch, nu, nv);
    let mut min_k = f64::INFINITY;
    let mut max_k = f64::NEG_INFINITY;
    let mut min_pt = [0.0; 3];
    let mut max_pt = [0.0; 3];
    for row in grid.iter().skip(1).take(nu.saturating_sub(2)) {
        for cell in row.iter().skip(1).take(nv.saturating_sub(2)).flatten() {
            let k = cell.mean.abs();
            if k < min_k {
                min_k = k;
                min_pt = cell.point;
            }
            if k > max_k {
                max_k = k;
                max_pt = cell.point;
            }
        }
    }
    if (max_k - min_k).abs() < 1e-3 {
        vec![CurvatureExtremumMarker {
            label: "constant".to_string(),
            position: max_pt,
            kappa: max_k,
        }]
    } else {
        vec![
            CurvatureExtremumMarker {
                label: "min".to_string(),
                position: min_pt,
                kappa: min_k,
            },
            CurvatureExtremumMarker {
                label: "max".to_string(),
                position: max_pt,
                kappa: max_k,
            },
        ]
    }
}

/// Evaluate a pedestrian-protection Wrap-Around Distance (WAD) impact curve on a hood patch.
pub fn evaluate_wad_impact_curve(
    patch: &NurbsSurfacePatch,
    ground_z: f64,
    target_wad: f64,
) -> Vec<[f64; 3]> {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let mut curve = Vec::new();
    for iv in 0..=10 {
        let v = v0 + (iv as f64 / 10.0) * (v1 - v0);
        let p_front = patch.eval(u0, v);
        let mut wad = (p_front[2] - ground_z).max(0.0);
        let mut prev = p_front;
        let mut hit = p_front;
        for iu in 1..=50 {
            let u = u0 + (iu as f64 / 50.0) * (u1 - u0);
            let p = patch.eval(u, v);
            let step = vec3::dist(prev, p);
            if wad + step >= target_wad {
                let frac = ((target_wad - wad) / step.max(1e-9)).clamp(0.0, 1.0);
                hit = vec3::lerp(prev, p, frac);
                break;
            }
            wad += step;
            prev = p;
            hit = p;
        }
        curve.push(hit);
    }
    curve
}

/// Evaluate signed-distance deviation of `pts` against the plane `(origin, normal)`.
pub fn evaluate_points_to_plane(
    pts: &[[f64; 3]],
    origin: [f64; 3],
    normal: [f64; 3],
) -> PlaneDeviationResult {
    let unit_n = vec3::normalize(normal, 1e-12).unwrap_or([0.0, 0.0, 1.0]);
    let mut min_s = f64::INFINITY;
    let mut max_s = f64::NEG_INFINITY;
    let mut sum_s = 0.0_f64;
    for &p in pts {
        let d = vec3::dot(vec3::sub(p, origin), unit_n);
        min_s = min_s.min(d);
        max_s = max_s.max(d);
        sum_s += d;
    }
    PlaneDeviationResult {
        min_signed: min_s,
        max_signed: max_s,
        mean_signed: sum_s / pts.len().max(1) as f64,
        max_abs: min_s.abs().max(max_s.abs()),
    }
}

/// Classify a planar section curve into `"sections_X"`, `"sections_Y"`, or `"sections_Z"`.
pub fn classify_section_axis(curve: &NurbsCurve3D) -> &'static str {
    let (t0, t1) = curve.domain();
    let pts: Vec<[f64; 3]> = (0..=8)
        .map(|i| curve.eval(t0 + (i as f64 / 8.0) * (t1 - t0)))
        .collect();
    let span = |axis: usize| {
        let min = pts.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
        let max = pts
            .iter()
            .map(|p| p[axis])
            .fold(f64::NEG_INFINITY, f64::max);
        max - min
    };
    let (sx, sy, sz) = (span(0), span(1), span(2));
    if sx <= sy && sx <= sz {
        "sections_X"
    } else if sy <= sx && sy <= sz {
        "sections_Y"
    } else {
        "sections_Z"
    }
}

/// Sort named section curves into axis-grouped display layers (`sections_X`/`Y`/`Z`).
pub fn sort_sections_to_layers(
    layers: &mut DisplayLayerManager,
    sections: &[(String, NurbsCurve3D)],
) -> Result<(), String> {
    for (id, curve) in sections {
        let layer_name = classify_section_axis(curve);
        let layer_id = if let Some(existing) = layers.layer_by_name(layer_name) {
            existing.id
        } else {
            layers
                .create_layer(layer_name, [0.3, 0.6, 0.9, 1.0])
                .map_err(|e| e.to_string())?
        };
        layers
            .assign_object(id.clone(), layer_id)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfacing::primary_surfaces::primitive_sphere;

    #[test]
    fn sphere_curvature_is_constant_and_horizon_exists() {
        let sphere = primitive_sphere([0.0; 3], 10.0).unwrap();
        let markers = evaluate_min_max_curvature(&sphere, 15, 15);
        assert_eq!(markers.len(), 1);
        assert_eq!(markers[0].label, "constant");
        let horizon = extract_horizon_cos(&sphere, [0.0, 0.0, 1.0]);
        assert_eq!(horizon.len(), 1);
    }

    #[test]
    fn plane_deviation_detects_signed_crossing() {
        let dev = evaluate_points_to_plane(
            &[[0.0, 0.0, -5.0], [0.0, 0.0, 5.0]],
            [0.0; 3],
            [0.0, 0.0, 1.0],
        );
        assert!(dev.min_signed < 0.0 && dev.max_signed > 0.0);
        assert!((dev.max_abs - 5.0).abs() < 1e-9);
    }
}
