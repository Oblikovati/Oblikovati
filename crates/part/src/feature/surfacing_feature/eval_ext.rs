// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation helpers for `Curve3D` and `DeformSurface` surfacing operations (#4250, #4259, #4261).

use super::SurfacingDeformKind;
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::NurbsCurve3D;
use crate::surfacing::deform::{LatticeFfdBox, SpaceDeformer, apply_space_deformer_to_surface};
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, PrimarySurfaceError};

/// Bundled inputs for evaluating a `DeformSurface` operation (#4259).
pub(super) struct DeformSurfaceInput<'a> {
    pub kind: SurfacingDeformKind,
    pub base_surface: &'a NurbsSurfacePatch,
    pub magnitude: f64,
    pub axis: u8,
    pub axis_origin: Option<[f64; 3]>,
    pub range_min: f64,
    pub range_max: f64,
    pub lattice_counts: Option<[usize; 3]>,
}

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

/// One body with a wire for each curve.
pub(super) fn eval_curves_body<'a>(
    curves: impl IntoIterator<Item = &'a NurbsCurve3D>,
) -> Result<BrepBodyModel, String> {
    let mut wires = curves.into_iter().map(eval_curve_3d_body);
    let first = wires.next();
    let mut body = first.ok_or("curves of a body: expected one curve or more, got none")??;
    for wire in wires {
        append_wire(&mut body, wire?);
    }
    Ok(body)
}

fn append_wire(body: &mut BrepBodyModel, wire: BrepBodyModel) {
    let (vertices, edges) = (body.vertices.len() as i32, body.edges.len() as i32);
    body.vertices.extend(wire.vertices);
    body.edges.extend(wire.edges.into_iter().map(|mut edge| {
        edge.start_vertex += vertices;
        edge.end_vertex += vertices;
        edge
    }));
    let added = wire.lumps.into_iter().flat_map(|lump| lump.wires);
    body.lumps[0].wires.extend(added.map(|mut one| {
        one.edges.iter_mut().for_each(|edge| *edge += edges);
        one
    }));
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
pub(super) fn eval_deform_surface(
    input: &DeformSurfaceInput<'_>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_deform_inputs(input)?;
    let frame = build_deform_frame(input)?;
    let deformed = apply_deform_op(input, &frame)?;
    apply_range_mask(input.base_surface, deformed, &frame)
}

fn validate_deform_inputs(input: &DeformSurfaceInput<'_>) -> Result<(), PrimarySurfaceError> {
    if !input.magnitude.is_finite() {
        return Err(PrimarySurfaceError::InvalidInput(
            "deformSurface magnitude must be finite".into(),
        ));
    }
    if let Some(orig) = input.axis_origin
        && orig.iter().any(|v| !v.is_finite())
    {
        return Err(PrimarySurfaceError::InvalidInput(
            "deformSurface axis_origin must be finite".into(),
        ));
    }
    Ok(())
}

fn build_deform_frame(input: &DeformSurfaceInput<'_>) -> Result<DeformFrame, PrimarySurfaceError> {
    let (lo, hi) = patch_bounds(input.base_surface)?;
    let axis_idx = (input.axis as usize).min(2);
    let r_min = input.range_min.clamp(0.0, 0.99);
    let r_max = input.range_max.clamp(r_min + 0.01, 1.0);
    let axis_span = (hi[axis_idx] - lo[axis_idx]).max(1.0);
    let origin = resolve_deform_origin(input.axis_origin, lo, axis_idx, axis_span * r_min);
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

fn resolve_deform_origin(
    axis_origin: Option<[f64; 3]>,
    lo: [f64; 3],
    axis_idx: usize,
    offset: f64,
) -> [f64; 3] {
    axis_origin.unwrap_or_else(|| {
        let mut o = lo;
        o[axis_idx] = lo[axis_idx] + offset;
        o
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
    input: &DeformSurfaceInput<'_>,
    frame: &DeformFrame,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if matches!(input.kind, SurfacingDeformKind::LatticeFfd) {
        return apply_lattice_ffd(input, frame);
    }
    let deformer = build_space_deformer(input.kind, input.magnitude, frame);
    apply_space_deformer_to_surface(input.base_surface, &deformer)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}

fn build_space_deformer(kind: SurfacingDeformKind, mag: f64, f: &DeformFrame) -> SpaceDeformer {
    match kind {
        SurfacingDeformKind::Bend | SurfacingDeformKind::Twist => {
            build_rotational_deformer(kind, mag, f)
        }
        SurfacingDeformKind::Taper => SpaceDeformer::Taper {
            axis: f.axis_vec,
            origin: f.origin,
            factor_per_unit: mag / f.active_span,
        },
        SurfacingDeformKind::Stretch | SurfacingDeformKind::LatticeFfd => SpaceDeformer::Stretch {
            axis: f.axis_vec,
            origin: f.origin,
            scale: mag,
        },
    }
}

fn build_rotational_deformer(
    kind: SurfacingDeformKind,
    mag: f64,
    f: &DeformFrame,
) -> SpaceDeformer {
    let rate = mag.to_radians() / f.active_span;
    if matches!(kind, SurfacingDeformKind::Bend) {
        return SpaceDeformer::Bend {
            axis: f.axis_vec,
            bend_dir: f.bend_dir,
            origin: f.origin,
            angle_rad: rate,
        };
    }
    SpaceDeformer::Twist {
        axis: f.axis_vec,
        origin: f.origin,
        rate_rad_per_unit: rate,
    }
}

fn apply_lattice_ffd(
    input: &DeformSurfaceInput<'_>,
    frame: &DeformFrame,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let [lu, lv, lw] = input.lattice_counts.unwrap_or([3, 3, 2]);
    let (lu, lv, lw) = (lu.clamp(2, 8), lv.clamp(2, 8), lw.clamp(2, 8));
    let (min_b, max_b) = lattice_bounds(frame.lo, frame.hi, input.axis_origin);
    let mut lattice = LatticeFfdBox::from_bounds(min_b, max_b, lu, lv, lw)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    shift_lattice_center_column(&mut lattice, [lu, lv, lw], frame.bend_dir, input.magnitude)?;
    lattice
        .deform_surface(input.base_surface)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}

fn shift_lattice_center_column(
    lattice: &mut LatticeFfdBox,
    counts: [usize; 3],
    bend_dir: [f64; 3],
    magnitude: f64,
) -> Result<(), PrimarySurfaceError> {
    let disp = [
        bend_dir[0] * magnitude,
        bend_dir[1] * magnitude,
        bend_dir[2] * magnitude,
    ];
    for ck in 0..counts[2] {
        lattice
            .move_lattice_point(counts[0] / 2, counts[1] / 2, ck, disp)
            .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    }
    Ok(())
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
    centered_lattice_bounds(lo, hi, center, pad)
}

fn centered_lattice_bounds(
    lo: [f64; 3],
    hi: [f64; 3],
    c: [f64; 3],
    pad: [f64; 3],
) -> ([f64; 3], [f64; 3]) {
    let h = [
        0.5 * (hi[0] - lo[0]) + pad[0],
        0.5 * (hi[1] - lo[1]) + pad[1],
        0.5 * (hi[2] - lo[2]) + pad[2],
    ];
    (
        [c[0] - h[0], c[1] - h[1], c[2] - h[2]],
        [c[0] + h[0], c[1] + h[1], c[2] + h[2]],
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
    let span = (f.hi[f.axis_idx] - lo_a).max(crate::tolerances::CONFUSION_TOL);
    for (iu, row) in out.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            let t = ((base[iu][iv][f.axis_idx] - lo_a) / span).clamp(0.0, 1.0);
            if (f.r_min..=f.r_max).contains(&t) {
                *pt = def[iu][iv];
            }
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
    let (mut lo, mut hi) = (first, first);
    for &p in iter {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    Ok((lo, hi))
}
