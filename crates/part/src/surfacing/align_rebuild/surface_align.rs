// SPDX-License-Identifier: GPL-2.0-only
//! Exact CV-row alignment (`align_surface_edge`) of a surface edge at `G0..G3` for Class-A NURBS patches (Milestone M49 P2, #4254).

pub use super::align_direction::AlignDirection;
use super::align_direction::{require_direction, turn};
use super::align_locks::{LockedRows, locked_rows, require_free_rows};
use super::align_options::validate_align_options;
pub use super::align_options::{AlignModifyMode, AlignSurfaceOptions};
use super::curve_edit::{collocation_matrix, greville_abscissae};
use super::surface_align_helpers::{
    DERIV_EPS, boundary_derivative_matrix, continuity_rank, edge_curve_end, edge_layout, end_param,
    estimate_cross_scale, read_boundary_row, write_boundary_row,
};
use super::surface_align_refine::{
    estimate_edge_param_range, extract_boundary_curve, refine_slave_to_match_master_edge,
};
use crate::surfacing::blend_curve::CurveEnd;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::{basis_funs_ders, find_span, solve_linear_system_3d};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::ContinuityOrder;
use crate::vec3;

/// Align `slave` along `slave_edge` to match `master` along `master_edge` at continuity `order`,
/// applying Alias `modify` (`Project` vs `Edge`), `tangent_scale`, and `curvature_scale` options.
pub fn align_surface_edge_with_options(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    order: ContinuityOrder,
    options: AlignSurfaceOptions,
) -> Result<NurbsSurfacePatch, String> {
    validate_align_options(options)?;
    let Some(rank) = continuity_rank(order) else {
        return Ok(slave.clone());
    };
    let (slave, rank) = &options.structure.applied(slave, slave_edge, rank)?;
    require_free_rows(slave, slave_edge, *rank, options)?;
    let fixed = (master, master_edge);
    require_direction(options, order, [fixed, (slave, slave_edge)])?;
    let (w, r) = refined_slave(fixed, (slave, slave_edge), *rank)?;
    aligned_surface(fixed, (w, slave_edge), (*rank, r), options)
}

/// The surface to align with the knots that the alignment needs, but with its old shape, and the
/// part of the edge of `master` that is beside it.
pub(super) fn refined_slave(
    (master, m_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (slave, s_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    rank: usize,
) -> Result<(NurbsSurfacePatch, (f64, f64)), String> {
    let range = aligned_master_range(master, m_edge, slave, s_edge)?;
    let work = refine_slave_to_match_master_edge(master, m_edge, slave, s_edge, rank, range)?;
    Ok((work, range))
}

fn aligned_master_range(
    master: &NurbsSurfacePatch,
    m_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    s_edge: SurfaceBoundaryEdge,
) -> Result<(f64, f64), String> {
    let mb = extract_boundary_curve(master, m_edge)?;
    let sb = extract_boundary_curve(slave, s_edge)?;
    Ok(estimate_edge_param_range(&mb, &sb))
}

/// The distance of a CV row from the edge in rows, and its CVs.
type SolvedRow = (usize, Vec<[f64; 3]>);
type AlignGridResult = (Vec<Vec<[f64; 3]>>, Option<Vec<Vec<f64>>>);

fn aligned_surface(
    m: (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (work, s_edge): (NurbsSurfacePatch, SurfaceBoundaryEdge),
    (rank, range): (usize, (f64, f64)),
    opt: AlignSurfaceOptions,
) -> Result<NurbsSurfacePatch, String> {
    let rows = solve_rows(m, (&work, s_edge), (rank, range), opt)?;
    let (_, _, cp, ..) = edge_layout(&work, s_edge);
    let sizes = (rank, cp, opt.modify);
    let (cv, wt) = apply_solved_rows(&work, s_edge, rows, sizes);
    let (u, v) = (work.u_knots, work.v_knots);
    NurbsSurfacePatch::new(work.u_degree, work.v_degree, u, v, cv, wt).map_err(|e| e.to_string())
}

fn solve_rows(
    m: (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (work, s_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (rank, range): (usize, (f64, f64)),
    opt: AlignSurfaceOptions,
) -> Result<Vec<SolvedRow>, String> {
    let (cd, ck, cp, ad, ak, ap) = edge_layout(work, s_edge);
    let d_mat = boundary_derivative_matrix(cd, ck, cp, s_edge, rank)?;
    let lt = estimate_cross_scale(m.0, m.1, work, s_edge, range)? * opt.tangent_scale;
    let params = greville_abscissae(ap, ad, ak);
    let sc = (edge_flow_sign(m.1, s_edge), lt, opt.curvature_scale);
    let locked = locked_rows(work, s_edge, &params, opt)?;
    let places = master_places((ak, ad, ap), &params, range);
    let mut derivatives = target_derivatives(m, &places, sc, rank)?;
    let along = edge_directions(m, &places)?;
    turn(&mut derivatives, opt.direction, away_sign(s_edge), &along)?;
    let targets = rows_from_derivatives(&derivatives, (&d_mat, &locked));
    free_rows(&collocation_matrix(&params, ad, ak), targets, &locked)
}

/// The CVs of each row that the alignment moves. A locked row keeps its CVs without a difference
/// from the solution.
fn free_rows(
    mat: &[Vec<f64>],
    targets: Vec<Vec<[f64; 3]>>,
    locked: &LockedRows,
) -> Result<Vec<SolvedRow>, String> {
    let is_free = |depth: &usize| locked.get(*depth).is_none_or(Option::is_none);
    let targets = targets.into_iter().enumerate();
    let free = targets.filter(|(depth, _)| is_free(depth));
    free.map(|(depth, rhs)| Ok((depth, solve_linear_system_3d(mat.to_vec(), rhs)?)))
        .collect()
}

/// -1 when the parameter of the surface rises to the edge.
fn away_sign(edge: SurfaceBoundaryEdge) -> f64 {
    match edge_curve_end(edge) {
        CurveEnd::Start => 1.0,
        CurveEnd::End => -1.0,
    }
}

fn edge_flow_sign(master_edge: SurfaceBoundaryEdge, slave_edge: SurfaceBoundaryEdge) -> f64 {
    -away_sign(master_edge) * away_sign(slave_edge)
}

/// The places on the edge of the fixed surface, from 0 to 1, that belong to `params`.
fn master_places(
    (ak, ad, ap): (&[f64], usize, usize),
    params: &[f64],
    (sm0, sm1): (f64, f64),
) -> Vec<f64> {
    let (a_min, a_span) = (ak[ad], (ak[ap] - ak[ad]).max(DERIV_EPS));
    let part = |s_val: &f64| ((s_val - a_min) / a_span).clamp(0.0, 1.0);
    let place = |s_val| (sm0 + part(s_val) * (sm1 - sm0)).clamp(0.0, 1.0);
    params.iter().map(place).collect()
}

/// At each place: the position and the derivatives across the edge that the moved surface needs.
fn target_derivatives(
    (master, m_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    places: &[f64],
    scales: (f64, f64, f64),
    rank: usize,
) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let end_m = edge_curve_end(m_edge);
    let at = |place: &f64| {
        let iso = extract_cross_isoparm(master, m_edge, *place)?;
        let across = iso.derivatives(end_param(&iso, end_m), rank);
        Ok(scaled_target_derivs(&across, rank, scales))
    };
    places.iter().map(at).collect()
}

/// The first derivative along the edge of the fixed surface at each place.
fn edge_directions(
    (master, m_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    places: &[f64],
) -> Result<Vec<[f64; 3]>, String> {
    let edge = extract_boundary_curve(master, m_edge)?;
    let (start, end) = edge.domain();
    let at = |place: &f64| edge.derivatives(start + place * (end - start), 1)[1];
    Ok(places.iter().map(at).collect())
}

fn rows_from_derivatives(
    derivatives: &[Vec<[f64; 3]>],
    (d_mat, locked): (&[Vec<f64>], &LockedRows),
) -> Vec<Vec<[f64; 3]>> {
    let mut rows = vec![vec![[0.0; 3]; derivatives.len()]; d_mat.len()];
    for (col, target) in derivatives.iter().enumerate() {
        forward_substitute_depth(target, (d_mat, locked), &mut rows, col);
    }
    rows
}

fn scaled_target_derivs(
    dm: &[[f64; 3]],
    rank: usize,
    (sigma, lt, cs): (f64, f64, f64),
) -> Vec<[f64; 3]> {
    let mut f = vec![[0.0; 3]; rank + 1];
    f[0] = dm[0];
    if rank >= 1 {
        f[1] = vec3::scale(dm[1], sigma * lt);
    }
    if rank >= 2 {
        let d2 = vec3::scale(dm[2], lt * lt * cs);
        let tension = vec3::scale(dm[1], sigma * lt * (cs - 1.0) * 0.5);
        f[2] = vec3::add(d2, tension);
    }
    if rank >= 3 {
        f[3] = vec3::scale(dm[3], sigma * lt * lt * lt * cs);
    }
    f
}

fn forward_substitute_depth(
    f_target: &[[f64; 3]],
    (d_mat, locked): (&[Vec<f64>], &LockedRows),
    target_rows: &mut [Vec<[f64; 3]>],
    col: usize,
) {
    let mut q = vec![[0.0; 3]; f_target.len()];
    for r in 0..f_target.len() {
        let mut rhs = f_target[r];
        for j in 0..r {
            rhs = vec3::sub(rhs, vec3::scale(q[j], d_mat[r][j]));
        }
        let kept = locked.get(r).and_then(Option::as_ref);
        q[r] = kept.map_or_else(|| vec3::scale(rhs, 1.0 / d_mat[r][r]), |row| row[col]);
        target_rows[r][col] = q[r];
    }
}

fn apply_solved_rows(
    work: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    rows: Vec<SolvedRow>,
    (rank, cp, modify): (usize, usize, AlignModifyMode),
) -> AlignGridResult {
    let (mut cv, mut wt) = (work.cv_grid.clone(), work.weights.clone());
    for (depth, row) in rows {
        write_boundary_row(&mut cv, wt.as_mut(), edge, depth, &row);
    }
    let row0 = read_boundary_row(&cv, edge, 0);
    if modify == AlignModifyMode::Project && cp > rank + 1 {
        project_interior_rows(work, &mut cv, edge, &row0, (rank, cp));
    }
    (cv, wt)
}

fn project_interior_rows(
    work: &NurbsSurfacePatch,
    cv: &mut [Vec<[f64; 3]>],
    edge: SurfaceBoundaryEdge,
    solved0: &[[f64; 3]],
    (rank, cp): (usize, usize),
) {
    let orig0 = read_boundary_row(&work.cv_grid, edge, 0);
    let deltas: Vec<_> = solved0
        .iter()
        .zip(&orig0)
        .map(|(&n, &o)| vec3::sub(n, o))
        .collect();
    let rem = (cp - rank) as f64;
    for depth in (rank + 1)..cp {
        let f = 0.5 * (1.0 - (depth - rank) as f64 / rem);
        let shifted = shift_row(&read_boundary_row(cv, edge, depth), &deltas, f);
        write_boundary_row(cv, None, edge, depth, &shifted);
    }
}

fn shift_row(row: &[[f64; 3]], deltas: &[[f64; 3]], factor: f64) -> Vec<[f64; 3]> {
    row.iter()
        .zip(deltas)
        .map(|(&p, &d)| vec3::add(p, vec3::scale(d, factor)))
        .collect()
}

/// Extract the exact cross-boundary isoparm `NurbsCurve3D` at normalized along-edge parameter
/// `s_norm` in `[0.0, 1.0]`.
pub(crate) fn extract_cross_isoparm(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    s_norm: f64,
) -> Result<NurbsCurve3D, String> {
    let s = s_norm.clamp(0.0, 1.0);
    let along_u = matches!(edge, SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax);
    let ((d0, d1), nf, df, kf) = fixed_axis_info(patch, along_u);
    let param = d0 + s * (d1 - d0);
    let span = find_span(nf - 1, df, param, kf);
    let basis = &basis_funs_ders(span, param, df, 0, kf)[0];
    let (cvs, ws) = eval_isoparm_poles(patch, along_u, span - df, basis)?;
    let (deg, knots) = if along_u {
        (patch.u_degree, &patch.u_knots)
    } else {
        (patch.v_degree, &patch.v_knots)
    };
    NurbsCurve3D::from_explicit(deg, cvs, ws, knots.clone())
}

fn fixed_axis_info(patch: &NurbsSurfacePatch, along_u: bool) -> ((f64, f64), usize, usize, &[f64]) {
    if along_u {
        (
            patch.v_domain(),
            patch.poles_v(),
            patch.v_degree,
            &patch.v_knots,
        )
    } else {
        (
            patch.u_domain(),
            patch.poles_u(),
            patch.u_degree,
            &patch.u_knots,
        )
    }
}

type IsoparmPoles = (Vec<[f64; 3]>, Option<Vec<f64>>);

fn eval_isoparm_poles(
    patch: &NurbsSurfacePatch,
    along_u: bool,
    base: usize,
    basis: &[f64],
) -> Result<IsoparmPoles, String> {
    let n = if along_u {
        patch.poles_u()
    } else {
        patch.poles_v()
    };
    let pairs: Vec<_> = (0..n)
        .map(|k| isoparm_pole_at(patch, along_u, k, base, basis))
        .collect::<Result<_, _>>()?;
    let (cvs, ws): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
    Ok((cvs, patch.weights.is_some().then_some(ws)))
}

fn isoparm_pole_at(
    patch: &NurbsSurfacePatch,
    along_u: bool,
    k: usize,
    base: usize,
    basis: &[f64],
) -> Result<([f64; 3], f64), String> {
    let (num, den) = accumulate_isoparm_pole(patch, (along_u, k, base), basis);
    if den.abs() <= DERIV_EPS {
        let axis = if along_u { "U" } else { "V" };
        return Err(format!("degenerate rational weight along {axis} isoparm"));
    }
    Ok(([num[0] / den, num[1] / den, num[2] / den], den))
}

fn accumulate_isoparm_pole(
    patch: &NurbsSurfacePatch,
    (along_u, k, base): (bool, usize, usize),
    basis: &[f64],
) -> ([f64; 3], f64) {
    let (mut num, mut den) = ([0.0; 3], 0.0);
    for (j, &nj) in basis.iter().enumerate() {
        let (iu, iv) = if along_u {
            (k, base + j)
        } else {
            (base + j, k)
        };
        let c = nj * patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
        let p = patch.cv_grid[iu][iv];
        num = [num[0] + c * p[0], num[1] + c * p[1], num[2] + c * p[2]];
        den += c;
    }
    (num, den)
}
