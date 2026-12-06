// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation helpers for `Curve3D`, `DeformSurface`, and `MeshSurface` surfacing operations
//! (#4250, #4258, #4259, #4261).

use super::{SurfacingDeformKind, SurfacingMeshKind};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::NurbsCurve3D;
use crate::surfacing::deform::{LatticeFfdBox, SpaceDeformer, apply_space_deformer_to_surface};
use crate::surfacing::mesh::{
    TriangleMesh, decimate_mesh_shortest_edge, fill_planar_boundary_holes_with_max_size,
    fit_nurbs_patch_to_points, mesh_offset, taubin_smooth_mesh,
};
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, PrimarySurfaceError};

/// Validate a 3D NURBS curve and build its 0-face free-wire `BrepBodyModel`.
pub(super) fn eval_curve_3d_body(curve: &NurbsCurve3D) -> Result<BrepBodyModel, String> {
    if !curve.periodic {
        let _ = NurbsCurve3D::from_explicit(
            curve.degree,
            curve.control_points.clone(),
            curve.weights.clone(),
            curve.knots.clone(),
        )?;
    } else if curve.control_points.len() < curve.degree + 1 {
        return Err(format!(
            "periodic NURBS curve of degree {} requires at least {} control points",
            curve.degree,
            curve.degree + 1
        ));
    }
    Ok(curve.to_brep_body_model())
}

/// Evaluate a `DeformSurface` operation into its deformed `NurbsSurfacePatch`,
/// honoring `axis` (0=X, 1=Y, 2=Z), normalized active range `[range_min, range_max]`, and
/// `lattice_counts` for `LatticeFfd`.
pub(super) fn eval_deform_surface(
    kind: SurfacingDeformKind,
    base_surface: &NurbsSurfacePatch,
    magnitude: f64,
    axis: u8,
    range_min: f64,
    range_max: f64,
    lattice_counts: Option<[usize; 3]>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if !magnitude.is_finite() {
        return Err(PrimarySurfaceError::InvalidInput(
            "deformSurface magnitude must be finite".into(),
        ));
    }
    let (lo, hi) = patch_bounds(base_surface)?;
    let axis_idx = (axis as usize).min(2);
    let axis_vec = match axis_idx {
        0 => [1.0, 0.0, 0.0],
        1 => [0.0, 1.0, 0.0],
        _ => [0.0, 0.0, 1.0],
    };
    let bend_dir = match axis_idx {
        0 | 1 => [0.0, 0.0, 1.0],
        _ => [1.0, 0.0, 0.0],
    };
    let r_min = range_min.clamp(0.0, 0.99);
    let r_max = range_max.clamp(r_min + 0.01, 1.0);
    let axis_span = (hi[axis_idx] - lo[axis_idx]).max(1.0);
    let active_span = (axis_span * (r_max - r_min)).max(0.1);
    let mut origin = lo;
    origin[axis_idx] = lo[axis_idx] + axis_span * r_min;

    let deformed = match kind {
        SurfacingDeformKind::LatticeFfd => {
            let [lu, lv, lw] = lattice_counts.unwrap_or([3, 3, 2]);
            let (lu, lv, lw) = (lu.clamp(2, 8), lv.clamp(2, 8), lw.clamp(2, 8));
            let mut lattice = LatticeFfdBox::from_bounds(
                [lo[0] - 0.1, lo[1] - 0.1, lo[2] - 1.0],
                [hi[0] + 0.1, hi[1] + 0.1, hi[2] + 1.0],
                lu,
                lv,
                lw,
            )
            .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            let disp = [
                bend_dir[0] * magnitude,
                bend_dir[1] * magnitude,
                bend_dir[2] * magnitude,
            ];
            let ci = lu / 2;
            let cj = lv / 2;
            for ck in 0..lw {
                lattice
                    .move_lattice_point(ci, cj, ck, disp)
                    .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            }
            lattice
                .deform_surface(base_surface)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?
        }
        SurfacingDeformKind::Bend => {
            let deformer = SpaceDeformer::Bend {
                axis: axis_vec,
                bend_dir,
                origin,
                angle_rad: magnitude.to_radians() / active_span,
            };
            apply_space_deformer_to_surface(base_surface, &deformer)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?
        }
        SurfacingDeformKind::Twist => {
            let deformer = SpaceDeformer::Twist {
                axis: axis_vec,
                origin,
                rate_rad_per_unit: magnitude.to_radians() / active_span,
            };
            apply_space_deformer_to_surface(base_surface, &deformer)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?
        }
        SurfacingDeformKind::Taper => {
            let deformer = SpaceDeformer::Taper {
                axis: axis_vec,
                origin,
                factor_per_unit: magnitude / active_span,
            };
            apply_space_deformer_to_surface(base_surface, &deformer)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?
        }
        SurfacingDeformKind::Stretch => {
            let deformer = SpaceDeformer::Stretch {
                axis: axis_vec,
                origin,
                scale: magnitude,
            };
            apply_space_deformer_to_surface(base_surface, &deformer)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?
        }
    };

    if r_min <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
        && r_max >= 1.0 - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    {
        return Ok(deformed);
    }
    blend_deform_range(
        base_surface,
        &deformed,
        axis_idx,
        lo[axis_idx],
        hi[axis_idx],
        r_min,
        r_max,
    )
}

fn blend_deform_range(
    base: &NurbsSurfacePatch,
    deformed: &NurbsSurfacePatch,
    axis_idx: usize,
    lo_a: f64,
    hi_a: f64,
    r_min: f64,
    r_max: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let span = (hi_a - lo_a).max(crate::tolerances::DIRECTION_TOL);
    let mut cv_grid = base.cv_grid.clone();
    for (iu, row) in cv_grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            let t = ((base.cv_grid[iu][iv][axis_idx] - lo_a) / span).clamp(0.0, 1.0);
            let w = if t < r_min || t > r_max { 0.0 } else { 1.0 };
            let d = deformed.cv_grid[iu][iv];
            *pt = [
                pt[0] + w * (d[0] - pt[0]),
                pt[1] + w * (d[1] - pt[1]),
                pt[2] + w * (d[2] - pt[2]),
            ];
        }
    }
    NurbsSurfacePatch::new(
        base.u_degree,
        base.v_degree,
        base.u_knots.clone(),
        base.v_knots.clone(),
        cv_grid,
        base.weights.clone(),
    )
}

/// Evaluate a `MeshSurface` operation via `surfacing::mesh::*` into a `NurbsSurfacePatch`.
pub(super) fn eval_mesh_surface(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    mesh.validate()
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    if !factor.is_finite() {
        return Err(PrimarySurfaceError::InvalidInput(
            "meshSurface factor must be finite".into(),
        ));
    }
    match kind {
        SurfacingMeshKind::NurbsToMesh => fit_mesh_patch(mesh, 2, 2),
        SurfacingMeshKind::MeshSmooth => {
            let iters = (iterations as usize).max(1);
            let lambda = if factor > 0.0 && factor < 1.0 {
                factor
            } else {
                0.5
            };
            let mu = -(lambda + 0.03);
            let smoothed = taubin_smooth_mesh(mesh, lambda, mu, iters, true)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            fit_mesh_patch(&smoothed, 3, 3)
        }
        SurfacingMeshKind::MeshReduce => {
            let target = (iterations as usize).max(4);
            let reduced = decimate_mesh_shortest_edge(mesh, target)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            fit_mesh_patch(&reduced, 2, 2)
        }
        SurfacingMeshKind::MeshHoleFill => {
            let max_edges = if iterations == 0 {
                usize::MAX
            } else {
                iterations as usize
            };
            let filled = fill_planar_boundary_holes_with_max_size(mesh, max_edges)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            let mode = factor.round() as i32;
            let final_mesh = match mode {
                1 => taubin_smooth_mesh(&filled.mesh, 0.35, -0.38, 2, true)
                    .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?,
                2 => taubin_smooth_mesh(&filled.mesh, 0.5, -0.53, 5, true)
                    .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?,
                _ => filled.mesh,
            };
            fit_mesh_patch(&final_mesh, 3, 3)
        }
        SurfacingMeshKind::MeshOffset => {
            let offset = mesh_offset(mesh, factor)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            fit_mesh_patch(&offset, 3, 3)
        }
        SurfacingMeshKind::FitNurbsFromMesh => {
            let u_deg = if iterations == 0 {
                3
            } else {
                (iterations as usize).clamp(1, 3)
            };
            let v_deg = if factor <= 0.0 {
                3
            } else {
                (factor.round() as usize).clamp(1, 3)
            };
            fit_mesh_patch(mesh, u_deg, v_deg)
        }
    }
}

fn patch_bounds(patch: &NurbsSurfacePatch) -> Result<([f64; 3], [f64; 3]), PrimarySurfaceError> {
    let mut iter = patch.cv_grid.iter().flat_map(|row| row.iter());
    let Some(&first) = iter.next() else {
        return Err(PrimarySurfaceError::InvalidInput(
            "deformSurface base_surface has no control points".into(),
        ));
    };
    let mut lo = first;
    let mut hi = first;
    for &p in iter {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    Ok((lo, hi))
}

fn fit_mesh_patch(
    mesh: &TriangleMesh,
    u_deg: usize,
    v_deg: usize,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let u_ctrl = (u_deg + 1).max(3);
    let v_ctrl = (v_deg + 1).max(3);
    fit_nurbs_patch_to_points(&mesh.vertices, u_deg, v_deg, u_ctrl, v_ctrl)
        .map(|r| r.patch)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}
