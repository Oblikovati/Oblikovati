// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation helpers for `Curve3D`, `DeformSurface`, and `MeshSurface` surfacing operations
//! (#4250, #4258, #4259, #4261).

use super::{SurfacingDeformKind, SurfacingMeshKind};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::NurbsCurve3D;
use crate::surfacing::deform::{LatticeFfdBox, SpaceDeformer, apply_space_deformer_to_surface};
use crate::surfacing::mesh::{
    TriangleMesh, decimate_mesh_shortest_edge, fill_planar_boundary_holes,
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

/// Evaluate a `DeformSurface` operation into its deformed `NurbsSurfacePatch`.
pub(super) fn eval_deform_surface(
    kind: SurfacingDeformKind,
    base_surface: &NurbsSurfacePatch,
    magnitude: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if !magnitude.is_finite() {
        return Err(PrimarySurfaceError::InvalidInput(
            "deformSurface magnitude must be finite".into(),
        ));
    }
    let (lo, hi) = patch_bounds(base_surface)?;
    let width = (hi[0] - lo[0]).max(1.0);
    let origin = lo;

    match kind {
        SurfacingDeformKind::LatticeFfd => {
            let mut lattice = LatticeFfdBox::from_bounds(
                [lo[0] - 0.1, lo[1] - 0.1, lo[2] - 1.0],
                [hi[0] + 0.1, hi[1] + 0.1, hi[2] + 1.0],
                3,
                3,
                2,
            )
            .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            lattice
                .move_lattice_point(1, 1, 0, [0.0, 0.0, magnitude])
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            lattice
                .move_lattice_point(1, 1, 1, [0.0, 0.0, magnitude])
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            lattice
                .deform_surface(base_surface)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
        }
        SurfacingDeformKind::Bend => {
            let deformer = SpaceDeformer::Bend {
                axis: [1.0, 0.0, 0.0],
                bend_dir: [0.0, 0.0, 1.0],
                origin,
                angle_rad: magnitude.to_radians() / width,
            };
            apply_space_deformer_to_surface(base_surface, &deformer)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
        }
        SurfacingDeformKind::Twist => {
            let deformer = SpaceDeformer::Twist {
                axis: [1.0, 0.0, 0.0],
                origin,
                rate_rad_per_unit: magnitude.to_radians() / width,
            };
            apply_space_deformer_to_surface(base_surface, &deformer)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
        }
        SurfacingDeformKind::Taper => {
            let deformer = SpaceDeformer::Taper {
                axis: [1.0, 0.0, 0.0],
                origin,
                factor_per_unit: magnitude / width,
            };
            apply_space_deformer_to_surface(base_surface, &deformer)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
        }
        SurfacingDeformKind::Stretch => {
            let deformer = SpaceDeformer::Stretch {
                axis: [1.0, 0.0, 0.0],
                origin,
                scale: magnitude,
            };
            apply_space_deformer_to_surface(base_surface, &deformer)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
        }
    }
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
            let filled = fill_planar_boundary_holes(mesh)
                .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
            fit_mesh_patch(&filled.mesh, 3, 3)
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
