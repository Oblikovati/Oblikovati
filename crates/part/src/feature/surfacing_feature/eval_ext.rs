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

struct DeformFrame {
    lo: [f64; 3],
    hi: [f64; 3],
    axis_idx: usize,
    axis_vec: [f64; 3],
    bend_dir: [f64; 3],
    origin: [f64; 3],
    active_span: f64,
    r_min: f64,
    r_max: f64,
}

/// Evaluate a `DeformSurface` operation into its deformed `NurbsSurfacePatch`,
/// honoring `axis` (0=X, 1=Y, 2=Z), optional `axis_origin`, active range, and `lattice_counts`.
#[allow(clippy::too_many_arguments)]
pub(super) fn eval_deform_surface(
    kind: SurfacingDeformKind,
    base_surface: &NurbsSurfacePatch,
    magnitude: f64,
    axis: u8,
    axis_origin: Option<[f64; 3]>,
    range_min: f64,
    range_max: f64,
    lattice_counts: Option<[usize; 3]>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_deform_inputs(magnitude, axis_origin)?;
    let frame = build_deform_frame(base_surface, axis, axis_origin, range_min, range_max)?;
    let deformed = apply_deform_op(
        kind,
        base_surface,
        magnitude,
        axis_origin,
        lattice_counts,
        &frame,
    )?;
    apply_range_mask(base_surface, deformed, &frame)
}

fn validate_deform_inputs(
    magnitude: f64,
    axis_origin: Option<[f64; 3]>,
) -> Result<(), PrimarySurfaceError> {
    if !magnitude.is_finite() {
        return Err(PrimarySurfaceError::InvalidInput(
            "deformSurface magnitude must be finite".into(),
        ));
    }
    if let Some(orig) = axis_origin
        && orig.iter().any(|v| !v.is_finite())
    {
        return Err(PrimarySurfaceError::InvalidInput(
            "deformSurface axis_origin must be finite".into(),
        ));
    }
    Ok(())
}

fn build_deform_frame(
    base_surface: &NurbsSurfacePatch,
    axis: u8,
    axis_origin: Option<[f64; 3]>,
    range_min: f64,
    range_max: f64,
) -> Result<DeformFrame, PrimarySurfaceError> {
    let (lo, hi) = patch_bounds(base_surface)?;
    let axis_idx = (axis as usize).min(2);
    let r_min = range_min.clamp(0.0, 0.99);
    let r_max = range_max.clamp(r_min + 0.01, 1.0);
    let axis_span = (hi[axis_idx] - lo[axis_idx]).max(1.0);
    let origin = axis_origin.unwrap_or_else(|| {
        let mut o = lo;
        o[axis_idx] = lo[axis_idx] + axis_span * r_min;
        o
    });
    Ok(DeformFrame {
        lo,
        hi,
        axis_idx,
        axis_vec: principal_axis_vec(axis_idx),
        bend_dir: default_bend_dir(axis_idx),
        origin,
        active_span: (axis_span * (r_max - r_min)).max(0.1),
        r_min,
        r_max,
    })
}

fn principal_axis_vec(axis_idx: usize) -> [f64; 3] {
    match axis_idx {
        0 => [1.0, 0.0, 0.0],
        1 => [0.0, 1.0, 0.0],
        _ => [0.0, 0.0, 1.0],
    }
}

fn default_bend_dir(axis_idx: usize) -> [f64; 3] {
    match axis_idx {
        0 | 1 => [0.0, 0.0, 1.0],
        _ => [1.0, 0.0, 0.0],
    }
}

fn apply_deform_op(
    kind: SurfacingDeformKind,
    base_surface: &NurbsSurfacePatch,
    magnitude: f64,
    axis_origin: Option<[f64; 3]>,
    lattice_counts: Option<[usize; 3]>,
    frame: &DeformFrame,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if matches!(kind, SurfacingDeformKind::LatticeFfd) {
        return apply_lattice_ffd(base_surface, magnitude, axis_origin, lattice_counts, frame);
    }
    let deformer = build_space_deformer(kind, magnitude, frame);
    apply_space_deformer_to_surface(base_surface, &deformer)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}

fn build_space_deformer(kind: SurfacingDeformKind, mag: f64, f: &DeformFrame) -> SpaceDeformer {
    let (axis, origin) = (f.axis_vec, f.origin);
    match kind {
        SurfacingDeformKind::Bend => SpaceDeformer::Bend {
            axis,
            bend_dir: f.bend_dir,
            origin,
            angle_rad: mag.to_radians() / f.active_span,
        },
        SurfacingDeformKind::Twist => SpaceDeformer::Twist {
            axis,
            origin,
            rate_rad_per_unit: mag.to_radians() / f.active_span,
        },
        SurfacingDeformKind::Taper => SpaceDeformer::Taper {
            axis,
            origin,
            factor_per_unit: mag / f.active_span,
        },
        SurfacingDeformKind::Stretch | SurfacingDeformKind::LatticeFfd => SpaceDeformer::Stretch {
            axis,
            origin,
            scale: mag,
        },
    }
}

fn apply_lattice_ffd(
    base_surface: &NurbsSurfacePatch,
    magnitude: f64,
    axis_origin: Option<[f64; 3]>,
    lattice_counts: Option<[usize; 3]>,
    frame: &DeformFrame,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let [lu, lv, lw] = lattice_counts.unwrap_or([3, 3, 2]);
    let (lu, lv, lw) = (lu.clamp(2, 8), lv.clamp(2, 8), lw.clamp(2, 8));
    let (min_b, max_b) = lattice_bounds(frame.lo, frame.hi, axis_origin);
    let mut lattice = LatticeFfdBox::from_bounds(min_b, max_b, lu, lv, lw)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    let disp = [
        frame.bend_dir[0] * magnitude,
        frame.bend_dir[1] * magnitude,
        frame.bend_dir[2] * magnitude,
    ];
    for ck in 0..lw {
        lattice
            .move_lattice_point(lu / 2, lv / 2, ck, disp)
            .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    }
    lattice
        .deform_surface(base_surface)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}

fn lattice_bounds(
    lo: [f64; 3],
    hi: [f64; 3],
    axis_origin: Option<[f64; 3]>,
) -> ([f64; 3], [f64; 3]) {
    let pad = [0.1, 0.1, 1.0];
    let Some(center) = axis_origin else {
        return (
            [lo[0] - pad[0], lo[1] - pad[1], lo[2] - pad[2]],
            [hi[0] + pad[0], hi[1] + pad[1], hi[2] + pad[2]],
        );
    };
    let half = [
        0.5 * (hi[0] - lo[0]) + pad[0],
        0.5 * (hi[1] - lo[1]) + pad[1],
        0.5 * (hi[2] - lo[2]) + pad[2],
    ];
    (
        [
            center[0] - half[0],
            center[1] - half[1],
            center[2] - half[2],
        ],
        [
            center[0] + half[0],
            center[1] + half[1],
            center[2] + half[2],
        ],
    )
}

fn apply_range_mask(
    base_surface: &NurbsSurfacePatch,
    deformed: NurbsSurfacePatch,
    frame: &DeformFrame,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let eps = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    if frame.r_min <= eps && frame.r_max >= 1.0 - eps {
        return Ok(deformed);
    }
    blend_deform_range(base_surface, &deformed, frame)
}

fn blend_deform_range(
    base: &NurbsSurfacePatch,
    deformed: &NurbsSurfacePatch,
    f: &DeformFrame,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let mut cv_grid = base.cv_grid.clone();
    mask_cv_grid(&mut cv_grid, &base.cv_grid, &deformed.cv_grid, f);
    NurbsSurfacePatch::new(
        base.u_degree,
        base.v_degree,
        base.u_knots.clone(),
        base.v_knots.clone(),
        cv_grid,
        base.weights.clone(),
    )
}

fn mask_cv_grid(
    out: &mut [Vec<[f64; 3]>],
    base: &[Vec<[f64; 3]>],
    def: &[Vec<[f64; 3]>],
    f: &DeformFrame,
) {
    let lo_a = f.lo[f.axis_idx];
    let span = (f.hi[f.axis_idx] - lo_a).max(crate::tolerances::DIRECTION_TOL);
    for (iu, row) in out.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            let t = ((base[iu][iv][f.axis_idx] - lo_a) / span).clamp(0.0, 1.0);
            if (f.r_min..=f.r_max).contains(&t) {
                *pt = def[iu][iv];
            }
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
        SurfacingMeshKind::NurbsToMesh => fit_mesh_patch(mesh, 2, 2),
        SurfacingMeshKind::MeshSmooth => eval_mesh_smooth(mesh, iterations, factor),
        SurfacingMeshKind::MeshReduce => eval_mesh_reduce(mesh, iterations),
        SurfacingMeshKind::MeshHoleFill => eval_mesh_hole_fill(mesh, iterations, factor),
        SurfacingMeshKind::MeshOffset => eval_mesh_offset(mesh, factor),
        SurfacingMeshKind::FitNurbsFromMesh => eval_mesh_fit_nurbs(mesh, iterations, factor),
    }
}

fn eval_mesh_smooth(
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let iters = (iterations as usize).max(1);
    let lambda = if factor > 0.0 && factor < 1.0 {
        factor
    } else {
        0.5
    };
    let smoothed = taubin_smooth_mesh(mesh, lambda, -(lambda + 0.03), iters, true)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    fit_mesh_patch(&smoothed, 3, 3)
}

fn eval_mesh_reduce(
    mesh: &TriangleMesh,
    iterations: u32,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let target = (iterations as usize).max(4);
    let reduced = decimate_mesh_shortest_edge(mesh, target)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    fit_mesh_patch(&reduced, 2, 2)
}

fn eval_mesh_hole_fill(
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let max_edges = if iterations == 0 {
        usize::MAX
    } else {
        iterations as usize
    };
    let filled = fill_planar_boundary_holes_with_max_size(mesh, max_edges)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    let final_mesh = match factor.round() as i32 {
        1 => taubin_smooth_mesh(&filled.mesh, 0.35, -0.38, 2, true),
        2 => taubin_smooth_mesh(&filled.mesh, 0.5, -0.53, 5, true),
        _ => Ok(filled.mesh),
    }
    .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    fit_mesh_patch(&final_mesh, 3, 3)
}

fn eval_mesh_offset(
    mesh: &TriangleMesh,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let offset =
        mesh_offset(mesh, factor).map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    fit_mesh_patch(&offset, 3, 3)
}

fn eval_mesh_fit_nurbs(
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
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

fn patch_bounds(patch: &NurbsSurfacePatch) -> Result<([f64; 3], [f64; 3]), PrimarySurfaceError> {
    let mut iter = patch.cv_grid.iter().flat_map(|row| row.iter());
    let Some(&first) = iter.next() else {
        return Err(PrimarySurfaceError::InvalidInput(
            "deformSurface base_surface has no control points".into(),
        ));
    };
    let (mut lo, mut hi) = (first, first);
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
