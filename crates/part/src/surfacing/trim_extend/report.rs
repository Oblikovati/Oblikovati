// SPDX-License-Identifier: GPL-2.0-only
//! Trimmed surface area and loop summary report (`TrimReport`, Gap 25, #4253).

use super::cos::hypot2;
use super::uv_poly::{DEDUP_TOL, point_in_polygon};
use crate::feature::non_parametric_base::{BrepBodyModel, BrepLoopModel};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};

const QUADRATURE_STEPS: usize = 32;

/// Lightweight summary of a trimmed surface body's UV loop counts and surface area.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrimReport {
    /// Number of outer trim loops across all faces in the trimmed body.
    pub outer_loop_count: usize,
    /// Number of interior hole trim loops across all faces in the trimmed body.
    pub hole_loop_count: usize,
    /// Estimated kept surface area in mm² (surface Jacobian integral over trimmed domain).
    pub trimmed_area_mm2: f64,
    /// Estimated untrimmed base surface area in mm² (surface Jacobian integral over full domain).
    pub untrimmed_area_mm2: f64,
    /// Ratio `trimmed_area_mm2 / untrimmed_area_mm2` clamped to `[0.0, 1.0]`.
    pub kept_fraction: f64,
}

/// Compute a [`TrimReport`] for a trimmed ADR-0044 `BrepBodyModel` by integrating the surface
/// Jacobian `||S_u x S_v||` over the UV domain and classifying quadrature cells against the
/// face outer/hole UV loops.
pub fn compute_trim_report(body: &BrepBodyModel) -> TrimReport {
    let mut outer_loop_count = 0usize;
    let mut hole_loop_count = 0usize;
    let mut trimmed_area_mm2 = 0.0_f64;
    let mut untrimmed_area_mm2 = 0.0_f64;
    let first_bspline = body
        .faces
        .first()
        .and_then(|f| f.surface.bspline.as_ref());
    let shared_base_surface = body.faces.len() > 1
        && first_bspline.is_some()
        && body
            .faces
            .iter()
            .all(|f| f.surface.bspline.as_ref() == first_bspline);

    for (idx, face) in body.faces.iter().enumerate() {
        if face.loops.is_empty() {
            outer_loop_count += 1;
        } else {
            outer_loop_count += 1;
            hole_loop_count += face.loops.len().saturating_sub(1);
        }

        let Some(bs) = face.surface.bspline.as_ref() else {
            continue;
        };
        let Ok(patch) = NurbsSurfacePatch::from_bspline_surface_model(bs) else {
            continue;
        };

        let outer = face.loops.first().and_then(extract_loop_uv_polygon);
        let holes: Vec<Vec<[f64; 2]>> = face
            .loops
            .iter()
            .skip(1)
            .filter_map(extract_loop_uv_polygon)
            .collect();

        let (face_untrimmed, face_trimmed) =
            integrate_face_area(&patch, outer.as_deref(), &holes);
        trimmed_area_mm2 += face_trimmed;
        if !shared_base_surface || idx == 0 {
            untrimmed_area_mm2 += face_untrimmed;
        }
    }

    let kept_fraction = if untrimmed_area_mm2 > crate::tolerances::SINGULARITY_TOL {
        (trimmed_area_mm2 / untrimmed_area_mm2).clamp(0.0, 1.0)
    } else {
        0.0
    };

    TrimReport {
        outer_loop_count,
        hole_loop_count,
        trimmed_area_mm2,
        untrimmed_area_mm2,
        kept_fraction,
    }
}

fn integrate_face_area(
    patch: &NurbsSurfacePatch,
    outer: Option<&[[f64; 2]]>,
    holes: &[Vec<[f64; 2]>],
) -> (f64, f64) {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let du = (u1 - u0) / QUADRATURE_STEPS as f64;
    let dv = (v1 - v0) / QUADRATURE_STEPS as f64;
    let cell_uv = (du * dv).abs();
    if cell_uv <= crate::tolerances::SQUARED_LENGTH_TOL {
        return (0.0, 0.0);
    }

    let mut untrimmed = 0.0_f64;
    let mut trimmed = 0.0_f64;
    for iu in 0..QUADRATURE_STEPS {
        let u = u0 + (iu as f64 + 0.5) * du;
        for iv in 0..QUADRATURE_STEPS {
            let v = v0 + (iv as f64 + 0.5) * dv;
            let (_, su, sv) = patch.eval_with_partials(u, v);
            let da = vec3::norm(vec3::cross(su, sv)) * cell_uv;
            untrimmed += da;
            let kept = match outer {
                None => true,
                Some(outer_poly) => {
                    point_in_polygon([u, v], outer_poly)
                        && holes.iter().all(|h| !point_in_polygon([u, v], h))
                }
            };
            if kept {
                trimmed += da;
            }
        }
    }
    (untrimmed, trimmed)
}

fn extract_loop_uv_polygon(lp: &BrepLoopModel) -> Option<Vec<[f64; 2]>> {
    let mut pts = Vec::with_capacity(lp.uses.len());
    for u in &lp.uses {
        let pcurve = u.pcurve.as_ref()?;
        let p0 = if u.opposed {
            pcurve.poles.last()?
        } else {
            pcurve.poles.first()?
        };
        let pt = [p0.x, p0.y];
        if pts.last().is_none_or(|prev| hypot2(pt, *prev) > DEDUP_TOL) {
            pts.push(pt);
        }
    }
    if pts.len() >= 2 && hypot2(pts[0], *pts.last().expect("non-empty")) <= DEDUP_TOL {
        pts.pop();
    }
    (pts.len() >= 3).then_some(pts)
}
