// SPDX-License-Identifier: GPL-2.0-only
//! Patch-level evaluation helpers for `SurfacingOperation` variants (#4251, #4252, #4253, #4254).

use super::cv_sculpt::eval_cv_sculpt;
use super::eval_ext::{DeformSurfaceInput, eval_deform_surface};
use super::eval_helpers::{apply_crown_and_mode, resolve_extend_distance};
use super::eval_mesh::eval_mesh_surface;
use super::eval_primitives::body_only_err;
use super::eval_square::{SquarePatchInput, elevate_curve_min_degree, eval_square_with_options};
use super::{MeshFeatureOptions, SquareBoundaryOptions, SurfacingEvalOptions, SurfacingOperation};
use crate::surfacing::advanced_ops::offset_surface;
use crate::surfacing::align_rebuild::{
    align_surface_edge_with_options, fair_surface_with_options, rebuild_surface_with_options,
};
use crate::surfacing::fillets_blends::{
    FilletTrimType, SurfaceFilletSpec, build_flange, build_freeform_blend, build_surface_fillet,
};
use crate::surfacing::primary_surfaces::basis::{
    basis_functions, find_span, greville_abscissae, solve_linear_system,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, rail_surface, revolve_nurbs_surface, skin_surface,
    skin_surface_with_options, square_coons_patch,
};
use crate::surfacing::trim_extend::{ExtendMode, extend_surface_edge, extension_of_edge};
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};
use crate::vec3;

pub(super) fn unexpected_variant_err(
    group: &str,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    Err(PrimarySurfaceError::InvalidInput(format!(
        "surfacing dispatch mismatch: expected {group} variant"
    )))
}

pub(super) fn eval_primary(
    op: &SurfacingOperation,
    opts: &SurfacingEvalOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::Skin {
            sections,
            options: Some(o),
        } => skin_surface_with_options(sections, o),
        SurfacingOperation::Skin {
            sections,
            options: None,
        } => skin_surface(sections),
        SurfacingOperation::Rail { .. } => eval_rail_op(op),
        SurfacingOperation::Square { .. } => eval_square_op(op, opts.boundary_options.as_ref()),
        SurfacingOperation::Revolve { .. } => eval_revolve_op(op),
        _ => unexpected_variant_err("primary"),
    }
}

pub(super) fn eval_dressup(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::SurfaceOffset {
            base_surface,
            base_body: None,
            distance,
        } => offset_surface(base_surface, *distance).map_err(PrimarySurfaceError::InvalidInput),
        SurfacingOperation::FreeformBlend { spec } => {
            build_freeform_blend(spec).map_err(PrimarySurfaceError::InvalidInput)
        }
        SurfacingOperation::Flange { spec } => {
            build_flange(spec).map_err(PrimarySurfaceError::InvalidInput)
        }
        _ => unexpected_variant_err("dressup"),
    }
}

pub(super) fn eval_fillet(
    spec: &SurfaceFilletSpec,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if spec.trim_type == FilletTrimType::Automatic {
        return body_only_err("SurfaceFillet with Automatic trim produces a multi-face B-Rep body");
    }
    build_surface_fillet(spec).map_err(PrimarySurfaceError::InvalidInput)
}

pub(super) fn eval_extend_align(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::ExtendSurface { .. } => eval_extend_op(op),
        SurfacingOperation::AlignSurface { .. } => eval_align_op(op),
        _ => unexpected_variant_err("extend/align"),
    }
}

pub(super) fn eval_rebuild_fair(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::RebuildSurface { .. } => eval_rebuild_op(op),
        SurfacingOperation::FairSurface { .. } => eval_fair_op(op),
        _ => unexpected_variant_err("rebuild/fair"),
    }
}

pub(super) fn eval_deform_mesh_or_sculpt_op(
    op: &SurfacingOperation,
    mesh_options: Option<MeshFeatureOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::DeformSurface { .. } => eval_deform_op(op),
        SurfacingOperation::MeshSurface {
            kind,
            mesh,
            iterations,
            factor,
        } => eval_mesh_surface(*kind, mesh, *iterations, *factor, mesh_options),
        SurfacingOperation::CvSculpt { .. } => eval_cv_sculpt(op),
        _ => unexpected_variant_err("deform/mesh/sculpt"),
    }
}

fn eval_rail_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Rail {
        profile,
        rail_1,
        rail_2,
        crown,
        parallel,
        ..
    } = op
    else {
        return unexpected_variant_err("rail");
    };
    let mut patch = rail_surface(profile, rail_1, rail_2.as_ref())?;
    if crown.abs() > crate::tolerances::CONFUSION_TOL || *parallel {
        apply_crown_and_mode(&mut patch, *crown, *parallel);
    }
    Ok(patch)
}

fn eval_square_op(
    op: &SurfacingOperation,
    boundary_options: Option<&SquareBoundaryOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let Some(input) = extract_square_input(op) else {
        return unexpected_variant_err("square");
    };
    if let Some(opts) = boundary_options.filter(|o| o.has_eval_constraints()) {
        return eval_square_with_options(&input, opts);
    }
    eval_standalone_square(&input)
}

fn extract_square_input(op: &SurfacingOperation) -> Option<SquarePatchInput<'_>> {
    let SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown,
        boundary_continuity,
    } = op
    else {
        return None;
    };
    Some(square_input((c0, c1, d0, d1), *crown, *boundary_continuity))
}

fn square_input<'a>(
    (c0, c1, d0, d1): (
        &'a NurbsCurve3D,
        &'a NurbsCurve3D,
        &'a NurbsCurve3D,
        &'a NurbsCurve3D,
    ),
    crown: f64,
    boundary_continuity: Option<ContinuityOrder>,
) -> SquarePatchInput<'a> {
    SquarePatchInput {
        c0,
        c1,
        d0,
        d1,
        crown,
        boundary_continuity,
    }
}

fn eval_standalone_square(
    input: &SquarePatchInput<'_>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let order = input
        .boundary_continuity
        .unwrap_or(ContinuityOrder::G0Position);
    let mut patch = match standalone_square_blend(order) {
        None => square_coons_patch(input.c0, input.c1, input.d0, input.d1)?,
        Some((blend, f, iters)) => build_standalone_continuous(input, order, blend, f, iters)?,
    };
    if input.crown.abs() > crate::tolerances::CONFUSION_TOL {
        apply_crown_and_mode(&mut patch, input.crown, false);
    }
    Ok(patch)
}

type BlendParams = (fn(f64) -> f64, f64, usize);

fn standalone_square_blend(order: ContinuityOrder) -> Option<BlendParams> {
    let g1: fn(f64) -> f64 = |t| t * t * (3.0 - 2.0 * t);
    let g2: fn(f64) -> f64 = |t| t * t * t * (10.0 + t * (-15.0 + 6.0 * t));
    match order {
        ContinuityOrder::FreeBoundary | ContinuityOrder::G0Position => None,
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => Some((g1, 0.25, 2)),
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => Some((g2, 0.45, 8)),
        ContinuityOrder::G3CurvatureRate => Some((g2, 0.55, 12)),
    }
}

fn build_standalone_continuous(
    input: &SquarePatchInput<'_>,
    order: ContinuityOrder,
    blend: fn(f64) -> f64,
    fair_factor: f64,
    fair_iters: usize,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let min_deg = order.minimum_cross_degree() as usize;
    let u_deg = input.c0.degree.max(input.c1.degree).max(min_deg);
    let v_deg = input.d0.degree.max(input.d1.degree).max(min_deg);
    let c0 = elevate_curve_min_degree(input.c0, u_deg)?;
    let c1 = elevate_curve_min_degree(input.c1, u_deg)?;
    let d0 = elevate_curve_min_degree(input.d0, v_deg)?;
    let d1 = elevate_curve_min_degree(input.d1, v_deg)?;
    let mut patch = square_coons_patch(&c0, &c1, &d0, &d1)?;
    apply_coons_hermite_interior(&mut patch, blend);
    fair_surface_with_options(&patch, fair_factor, fair_iters, true, true, true, 1.0)
        .map_err(PrimarySurfaceError::InvalidInput)
}

fn apply_coons_hermite_interior(patch: &mut NurbsSurfacePatch, blend: fn(f64) -> f64) {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    if nu < 3 || nv < 3 {
        return;
    }
    let xi = greville_abscissae(nu, patch.u_degree, &patch.u_knots);
    let eta = greville_abscissae(nv, patch.v_degree, &patch.v_knots);
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let tol = crate::tolerances::SINGULARITY_TOL;
    let (us, vs) = ((u1 - u0).max(tol), (v1 - v0).max(tol));
    let g = &patch.cv_grid;
    let c = [g[0][0], g[nu - 1][0], g[0][nv - 1], g[nu - 1][nv - 1]];
    for (iu, &u) in xi.iter().enumerate().take(nu - 1).skip(1) {
        let hu = blend(((u - u0) / us).clamp(0.0, 1.0));
        for (iv, &v) in eta.iter().enumerate().take(nv - 1).skip(1) {
            let hv = blend(((v - v0) / vs).clamp(0.0, 1.0));
            patch.cv_grid[iu][iv] = blend_coons_cv(&patch.cv_grid, c, iu, iv, hu, hv);
        }
    }
}

fn blend_coons_cv(
    g: &[Vec<[f64; 3]>],
    [p00, p10, p01, p11]: [[f64; 3]; 4],
    iu: usize,
    iv: usize,
    hu: f64,
    hv: f64,
) -> [f64; 3] {
    let (nu, nv) = (g.len(), g[0].len());
    std::array::from_fn(|k| {
        let rv = (1.0 - hv) * g[iu][0][k] + hv * g[iu][nv - 1][k];
        let ru = (1.0 - hu) * g[0][iv][k] + hu * g[nu - 1][iv][k];
        let bi = (1.0 - hu) * (1.0 - hv) * p00[k]
            + hu * (1.0 - hv) * p10[k]
            + (1.0 - hu) * hv * p01[k]
            + hu * hv * p11[k];
        rv + ru - bi
    })
}

/// Fit interior free CVs of `patch` to `rails` by regularized least squares while keeping `locks` fixed.
pub(super) fn apply_guide_rails(
    patch: &mut NurbsSurfacePatch,
    rails: &[NurbsCurve3D],
    locks: [usize; 4],
) -> Result<(), PrimarySurfaceError> {
    let mut free = Vec::new();
    for iu in locks[0]..patch.poles_u().saturating_sub(locks[1]) {
        for iv in locks[2]..patch.poles_v().saturating_sub(locks[3]) {
            free.push((iu, iv));
        }
    }
    if free.is_empty() {
        return Ok(());
    }
    let (ata, atb) = assemble_guide_eqs(patch, rails, &free);
    for (&(iu, iv), &d) in free.iter().zip(&solve_linear_system::<3>(ata, atb)?) {
        patch.cv_grid[iu][iv] = vec3::add(patch.cv_grid[iu][iv], d);
    }
    Ok(())
}

fn assemble_guide_eqs(
    patch: &NurbsSurfacePatch,
    rails: &[NurbsCurve3D],
    free: &[(usize, usize)],
) -> (Vec<Vec<f64>>, Vec<[f64; 3]>) {
    let k = free.len();
    let (mut ata, mut atb) = (vec![vec![0.0; k]; k], vec![[0.0; 3]; k]);
    for (i, row) in ata.iter_mut().enumerate() {
        row[i] = crate::tolerances::COARSE_SOLVER_TOL;
    }
    for rail in rails {
        accum_rail_samples(patch, &rail.normalized_domain(), free, &mut ata, &mut atb);
    }
    (ata, atb)
}

fn accum_rail_samples(
    patch: &NurbsSurfacePatch,
    rail: &NurbsCurve3D,
    free: &[(usize, usize)],
    ata: &mut [Vec<f64>],
    atb: &mut [[f64; 3]],
) {
    for s in 1..=9 {
        let q = rail.eval((s as f64) / 10.0);
        let ([u, v], pt, _) = patch.closest_point_uv(q);
        let row = eval_free_basis_row(patch, u, v, free);
        accum_normal_row(ata, atb, &row, vec3::sub(q, pt));
    }
}

fn accum_normal_row(ata: &mut [Vec<f64>], atb: &mut [[f64; 3]], row: &[f64], err: [f64; 3]) {
    for (a, &ra) in row.iter().enumerate() {
        atb[a] = vec3::add(atb[a], vec3::scale(err, ra));
        for (b, &rb) in row.iter().enumerate() {
            ata[a][b] += ra * rb;
        }
    }
}

fn eval_free_basis_row(
    patch: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    free: &[(usize, usize)],
) -> Vec<f64> {
    let us = find_span(patch.poles_u(), patch.u_degree, u, &patch.u_knots);
    let vs = find_span(patch.poles_v(), patch.v_degree, v, &patch.v_knots);
    let bu = basis_functions(us, u, patch.u_degree, &patch.u_knots);
    let bv = basis_functions(vs, v, patch.v_degree, &patch.v_knots);
    free.iter()
        .map(|&(iu, iv)| {
            basis_at(iu, us, patch.u_degree, &bu) * basis_at(iv, vs, patch.v_degree, &bv)
        })
        .collect()
}

fn basis_at(i: usize, span: usize, deg: usize, bs: &[f64]) -> f64 {
    if i + deg >= span && i <= span {
        bs[i + deg - span]
    } else {
        0.0
    }
}

fn eval_revolve_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Revolve {
        profile,
        axis_origin,
        axis_dir,
        angle_rad,
    } = op
    else {
        return unexpected_variant_err("revolve");
    };
    revolve_nurbs_surface(profile, *axis_origin, *axis_dir, *angle_rad)
}

fn eval_extend_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::ExtendSurface {
        base_surface,
        edge,
        distance,
        percent,
        mode,
        merge,
    } = op
    else {
        return unexpected_variant_err("extend");
    };
    let dist = resolve_extend_distance(base_surface, *edge, *distance, *percent)
        .map_err(PrimarySurfaceError::InvalidInput)?;
    let made = match *merge || *mode == ExtendMode::Merge {
        true => extend_surface_edge(base_surface, *edge, dist, mode.merged()),
        false => extension_of_edge(base_surface, *edge, dist, *mode),
    };
    made.map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}

fn eval_align_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::AlignSurface {
        master_surface: m,
        master_edge: me,
        slave_surface: s,
        slave_edge: se,
        continuity: c,
        gap,
        options: opts,
    } = op
    else {
        return unexpected_variant_err("align");
    };
    validate_align_gap(*gap)?;
    align_surface_edge_with_options(m, *me, s, *se, *c, opts.unwrap_or_default())
        .map_err(PrimarySurfaceError::InvalidInput)
}

fn validate_align_gap(gap: Option<f64>) -> Result<(), PrimarySurfaceError> {
    if let Some(g) = gap
        && (!g.is_finite() || !(0.0..=100.0).contains(&g))
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "alignSurface: gap ({g}) out of 0..=100"
        )));
    }
    Ok(())
}

fn eval_rebuild_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::RebuildSurface {
        base_surface: b,
        u_degree: ud,
        v_degree: vd,
        u_spans: us,
        v_spans: vs,
        non_rational: nr,
        max_deviation: md,
    } = op
    else {
        return unexpected_variant_err("rebuild");
    };
    rebuild_surface_with_options(b, *ud, *vd, *us, *vs, *nr, *md)
        .map(|res| res.patch)
        .map_err(PrimarySurfaceError::InvalidInput)
}

fn eval_fair_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::FairSurface {
        base_surface: b,
        smoothing_factor: f,
        iterations: it,
        lock_boundary: lb,
        smooth_u: su,
        smooth_v: sv,
        edge_influence: ei,
    } = op
    else {
        return unexpected_variant_err("fair");
    };
    fair_surface_with_options(b, *f, *it, *lb, *su, *sv, *ei)
        .map_err(PrimarySurfaceError::InvalidInput)
}

fn eval_deform_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let &SurfacingOperation::DeformSurface {
        kind,
        ref base_surface,
        magnitude: m,
        axis: a,
        axis_origin: o,
        range_min: r0,
        range_max: r1,
        lattice_counts: lc,
    } = op
    else {
        return unexpected_variant_err("deform");
    };
    let inp = deform_input(kind, base_surface, (m, a, o), (r0, r1, lc));
    eval_deform_surface(&inp)
}

fn deform_input(
    kind: super::SurfacingDeformKind,
    base_surface: &NurbsSurfacePatch,
    (magnitude, axis, axis_origin): (f64, u8, Option<[f64; 3]>),
    (range_min, range_max, lattice_counts): (f64, f64, Option<[usize; 3]>),
) -> DeformSurfaceInput<'_> {
    DeformSurfaceInput {
        kind,
        base_surface,
        magnitude,
        axis,
        axis_origin,
        range_min,
        range_max,
        lattice_counts,
    }
}
