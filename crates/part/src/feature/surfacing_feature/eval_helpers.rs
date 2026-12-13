// SPDX-License-Identifier: GPL-2.0-only
//! Helper geometry utilities for `SurfacingOperation` evaluation.

use std::collections::BTreeMap;

use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::fillets_blends::SurfaceEdgeSide;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::subd::{SubdCage, canonical_edge, subd_to_nurbs_patches};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::vec3;

use super::SubdEdgeCrease;

/// Map a surfacing [`SurfaceBoundaryEdge`] to the corresponding [`SurfaceEdgeSide`].
pub(crate) fn to_edge_side(edge: SurfaceBoundaryEdge) -> SurfaceEdgeSide {
    match edge {
        SurfaceBoundaryEdge::UMin => SurfaceEdgeSide::UMin,
        SurfaceBoundaryEdge::UMax => SurfaceEdgeSide::UMax,
        SurfaceBoundaryEdge::VMin => SurfaceEdgeSide::VMin,
        SurfaceBoundaryEdge::VMax => SurfaceEdgeSide::VMax,
    }
}

pub(super) fn resolve_extend_distance(
    base: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    distance: Option<f64>,
    percent: Option<f64>,
) -> Result<f64, String> {
    match (distance, percent) {
        (Some(d), None) => Ok(d),
        (None, Some(pct)) => resolve_extend_percent(base, edge, pct),
        (Some(_), Some(_)) => {
            Err("extendSurface: specify either distance or percent, not both".into())
        }
        (None, None) => Err("extendSurface: missing distance or percent".into()),
    }
}

fn resolve_extend_percent(
    base: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    pct: f64,
) -> Result<f64, String> {
    if !pct.is_finite() || pct <= 0.0 {
        return Err(format!(
            "extendSurface percent ({pct}) must be finite and > 0"
        ));
    }
    let span = average_surface_span_length(base, edge);
    if !span.is_finite() || span <= crate::tolerances::DIRECTION_TOL {
        return Err("extendSurface percent: base surface has degenerate span length".into());
    }
    Ok(span * (pct / 100.0))
}

fn average_surface_span_length(patch: &NurbsSurfacePatch, edge: SurfaceBoundaryEdge) -> f64 {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let samples = 5usize;
    let total: f64 = (0..samples)
        .map(|i| {
            let s = i as f64 / (samples - 1) as f64;
            match edge {
                SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax => {
                    let v = v0 + s * (v1 - v0);
                    vec3::dist(patch.eval(u0, v), patch.eval(u1, v))
                }
                SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax => {
                    let u = u0 + s * (u1 - u0);
                    vec3::dist(patch.eval(u, v0), patch.eval(u, v1))
                }
            }
        })
        .sum();
    total / samples as f64
}

pub(super) fn build_subd_body_model(
    vertices: &[[f64; 3]],
    faces: &[Vec<usize>],
    subdiv_levels: usize,
    edge_creases: &[SubdEdgeCrease],
    vertex_creases: &BTreeMap<usize, f64>,
) -> Result<BrepBodyModel, String> {
    let mut cage = SubdCage::new(vertices.to_vec(), faces.to_vec()).map_err(|e| e.to_string())?;
    for crease in edge_creases {
        cage.edge_creases
            .insert(canonical_edge(crease.v0, crease.v1), crease.sharpness);
    }
    cage.vertex_creases = vertex_creases.clone();
    cage.validate().map_err(|e| e.to_string())?;
    let conv = subd_to_nurbs_patches(&cage, subdiv_levels).map_err(|e| e.to_string())?;
    Ok(conv.brep_body)
}

pub(super) fn apply_crown_and_mode(patch: &mut NurbsSurfacePatch, crown: f64, parallel: bool) {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    if nu < 2 || nv < 2 {
        return;
    }
    let normal = patch.normal(0.5, 0.5).unwrap_or([0.0, 0.0, 1.0]);
    for iu in 0..nu {
        let su = (std::f64::consts::PI * (iu as f64 / (nu - 1) as f64)).sin();
        for iv in 0..nv {
            let sv = (std::f64::consts::PI * (iv as f64 / (nv - 1) as f64)).sin();
            adjust_crown_cv(patch, iu, iv, normal, crown * su * sv, parallel);
        }
    }
}

fn adjust_crown_cv(
    patch: &mut NurbsSurfacePatch,
    iu: usize,
    iv: usize,
    normal: [f64; 3],
    offset: f64,
    parallel: bool,
) {
    let nu = patch.poles_u();
    if offset.abs() > crate::tolerances::DIRECTION_TOL {
        patch.cv_grid[iu][iv] = vec3::add(patch.cv_grid[iu][iv], vec3::scale(normal, offset));
    }
    if parallel && iu > 0 && iu + 1 < nu {
        let linear = vec3::lerp(
            patch.cv_grid[0][iv],
            patch.cv_grid[nu - 1][iv],
            iu as f64 / (nu - 1) as f64,
        );
        patch.cv_grid[iu][iv] = vec3::lerp(patch.cv_grid[iu][iv], linear, 0.5);
    }
}
