// SPDX-License-Identifier: GPL-2.0-only
//! Polyharmonic interior CV displacement fairing for continuity-aligned `Square` patches:
//! harmonic (`G1`) and biharmonic thin-plate (`G2+`) extension of clamped boundary-strip
//! displacements into unclaimed interior poles (#4251).

use crate::surfacing::primary_surfaces::basis::solve_linear_system;
use crate::tolerances::{SQUARED_PARAMETRIC_TOL, STRICT_GEOMETRIC_TOL};
use crate::vec3;

const MAX_DIRECT_INTERIOR_VARS: usize = 256;
const MAX_ITERATIVE_SOLVER_ITERS: usize = 2048;

const HARMONIC_STENCIL: &[(isize, isize, f64)] = &[
    (0, 0, 4.0),
    (-1, 0, -1.0),
    (1, 0, -1.0),
    (0, -1, -1.0),
    (0, 1, -1.0),
];

const BIHARMONIC_STENCIL: &[(isize, isize, f64)] = &[
    (0, 0, 20.0),
    (-1, 0, -8.0),
    (1, 0, -8.0),
    (0, -1, -8.0),
    (0, 1, -8.0),
    (-1, -1, 2.0),
    (-1, 1, 2.0),
    (1, -1, 2.0),
    (1, 1, 2.0),
    (-2, 0, 1.0),
    (2, 0, 1.0),
    (0, -2, 1.0),
    (0, 2, 1.0),
];

struct InteriorIndex {
    vars: Vec<(usize, usize)>,
    var_id: Vec<Vec<Option<usize>>>,
}

struct SparseRow {
    entries: Vec<(usize, f64)>,
    rhs: [f64; 3],
}

struct BiCgState {
    x: Vec<f64>,
    r: Vec<f64>,
    r_hat: Vec<f64>,
    p: Vec<f64>,
    v: Vec<f64>,
    rho: f64,
    alpha: f64,
    omega: f64,
}

impl BiCgState {
    fn new(b: &[f64]) -> Self {
        let n = b.len();
        Self {
            x: vec![0.0; n],
            r: b.to_vec(),
            r_hat: b.to_vec(),
            p: vec![0.0; n],
            v: vec![0.0; n],
            rho: 1.0,
            alpha: 1.0,
            omega: 1.0,
        }
    }
}

/// Smoothly propagate clamped boundary-strip CV displacements into unclaimed interior poles
/// without disturbing any claimed boundary-strip pole (`G0..G3` preserved identically).
pub(super) fn fair_interior_deltas(
    fixed: &[Vec<bool>],
    delta: &mut [Vec<[f64; 3]>],
    max_rank: usize,
) -> Result<(), String> {
    fair_interior_deltas_with_budget(
        fixed,
        delta,
        max_rank,
        MAX_ITERATIVE_SOLVER_ITERS,
        STRICT_GEOMETRIC_TOL,
    )
}

pub(super) fn fair_interior_deltas_with_budget(
    fixed: &[Vec<bool>],
    delta: &mut [Vec<[f64; 3]>],
    max_rank: usize,
    max_iters: usize,
    tol: f64,
) -> Result<(), String> {
    let idx = index_unclaimed_interior(fixed);
    if idx.vars.is_empty() {
        return Ok(());
    }
    let biharmonic = max_rank >= 2;
    if idx.vars.len() <= MAX_DIRECT_INTERIOR_VARS {
        return solve_polyharmonic_direct(&idx, delta, biharmonic);
    }
    solve_polyharmonic_iterative(&idx, delta, biharmonic, max_iters, tol)
}

fn stencil_order_name(biharmonic: bool) -> &'static str {
    if biharmonic { "biharmonic" } else { "harmonic" }
}

fn write_solution(idx: &InteriorIndex, delta: &mut [Vec<[f64; 3]>], sol: &[[f64; 3]]) {
    for (&(iu, iv), &v) in idx.vars.iter().zip(sol) {
        delta[iu][iv] = v;
    }
}

fn index_unclaimed_interior(fixed: &[Vec<bool>]) -> InteriorIndex {
    let nu = fixed.len();
    let nv = fixed.first().map_or(0, Vec::len);
    let mut vars = Vec::new();
    let mut var_id = vec![vec![None; nv]; nu];
    for iu in 1..nu.saturating_sub(1) {
        collect_row_vars(iu, &fixed[iu], &mut vars, &mut var_id[iu]);
    }
    InteriorIndex { vars, var_id }
}

fn collect_row_vars(
    iu: usize,
    fixed_row: &[bool],
    vars: &mut Vec<(usize, usize)>,
    id_row: &mut [Option<usize>],
) {
    for iv in 1..fixed_row.len().saturating_sub(1) {
        if !fixed_row[iv] {
            id_row[iv] = Some(vars.len());
            vars.push((iu, iv));
        }
    }
}

fn solve_polyharmonic_direct(
    idx: &InteriorIndex,
    delta: &mut [Vec<[f64; 3]>],
    biharmonic: bool,
) -> Result<(), String> {
    let (a, rhs) = build_polyharmonic_system(idx, delta, biharmonic);
    let sol = solve_linear_system::<3>(a, rhs).map_err(|e| {
        let order = stencil_order_name(biharmonic);
        format!(
            "direct {order} fairing solve failed for {} interior vars: {e}",
            idx.vars.len()
        )
    })?;
    write_solution(idx, delta, &sol);
    Ok(())
}

fn build_polyharmonic_system(
    idx: &InteriorIndex,
    delta: &[Vec<[f64; 3]>],
    biharmonic: bool,
) -> (Vec<Vec<f64>>, Vec<[f64; 3]>) {
    let shape = (idx.var_id.len(), idx.var_id.first().map_or(0, Vec::len));
    let mut a = Vec::with_capacity(idx.vars.len());
    let mut rhs = Vec::with_capacity(idx.vars.len());
    for &(iu, iv) in &idx.vars {
        let stencil = select_stencil((iu, iv), shape, biharmonic);
        let (row, b) = assemble_stencil_row((iu, iv), stencil, &idx.var_id, delta, idx.vars.len());
        a.push(row);
        rhs.push(b);
    }
    (a, rhs)
}

fn select_stencil(
    (iu, iv): (usize, usize),
    (nu, nv): (usize, usize),
    biharmonic: bool,
) -> &'static [(isize, isize, f64)] {
    if biharmonic && iu >= 2 && iu + 2 < nu && iv >= 2 && iv + 2 < nv {
        BIHARMONIC_STENCIL
    } else {
        HARMONIC_STENCIL
    }
}

fn assemble_stencil_row(
    (iu, iv): (usize, usize),
    stencil: &[(isize, isize, f64)],
    var_id: &[Vec<Option<usize>>],
    delta: &[Vec<[f64; 3]>],
    n: usize,
) -> (Vec<f64>, [f64; 3]) {
    let mut row = vec![0.0; n];
    let mut rhs = [0.0; 3];
    for &(du, dv, w) in stencil {
        let (ru, rv) = ((iu as isize + du) as usize, (iv as isize + dv) as usize);
        if let Some(col) = var_id[ru][rv] {
            row[col] += w;
        } else {
            rhs = vec3::sub(rhs, vec3::scale(delta[ru][rv], w));
        }
    }
    (row, rhs)
}

fn solve_polyharmonic_iterative(
    idx: &InteriorIndex,
    delta: &mut [Vec<[f64; 3]>],
    biharmonic: bool,
    max_iters: usize,
    tol: f64,
) -> Result<(), String> {
    let rows = build_sparse_system(idx, delta, biharmonic);
    let order = stencil_order_name(biharmonic);
    let mut sol = vec![[0.0; 3]; rows.len()];
    for axis in 0..3 {
        let b: Vec<f64> = rows.iter().map(|row| row.rhs[axis]).collect();
        let x = solve_bicgstab(&rows, &b, (max_iters, tol), order)?;
        for (dst, val) in sol.iter_mut().zip(x) {
            dst[axis] = val;
        }
    }
    write_solution(idx, delta, &sol);
    Ok(())
}

fn build_sparse_system(
    idx: &InteriorIndex,
    delta: &[Vec<[f64; 3]>],
    biharmonic: bool,
) -> Vec<SparseRow> {
    let shape = (idx.var_id.len(), idx.var_id.first().map_or(0, Vec::len));
    idx.vars
        .iter()
        .map(|&coord| {
            let stencil = select_stencil(coord, shape, biharmonic);
            assemble_sparse_row(coord, stencil, &idx.var_id, delta)
        })
        .collect()
}

fn assemble_sparse_row(
    (iu, iv): (usize, usize),
    stencil: &[(isize, isize, f64)],
    var_id: &[Vec<Option<usize>>],
    delta: &[Vec<[f64; 3]>],
) -> SparseRow {
    let inv_diag = 1.0 / stencil[0].2;
    let mut entries = Vec::with_capacity(stencil.len());
    let mut rhs = [0.0; 3];
    for &(du, dv, w) in stencil {
        let (ru, rv) = ((iu as isize + du) as usize, (iv as isize + dv) as usize);
        if let Some(col) = var_id[ru][rv] {
            entries.push((col, w * inv_diag));
        } else {
            rhs = vec3::sub(rhs, vec3::scale(delta[ru][rv], w * inv_diag));
        }
    }
    SparseRow { entries, rhs }
}

fn solve_bicgstab(
    rows: &[SparseRow],
    b: &[f64],
    (max_iters, tol): (usize, f64),
    order: &str,
) -> Result<Vec<f64>, String> {
    let tol_abs = tol * (1.0 + max_abs(b));
    let mut st = BiCgState::new(b);
    if max_abs(&st.r) <= tol_abs {
        return Ok(st.x);
    }
    for _ in 0..max_iters {
        if bicgstab_step(rows, &mut st, tol_abs, order)? {
            return verify_solution(rows, b, st.x, tol_abs, order);
        }
    }
    Err(unconverged_err(rows, b, &st.x, (max_iters, tol_abs), order))
}

fn unconverged_err(
    rows: &[SparseRow],
    b: &[f64],
    x: &[f64],
    (iters, tol): (usize, f64),
    order: &str,
) -> String {
    let (n, res) = (rows.len(), true_residual(rows, b, x));
    format!(
        "{order} iterative fairing failed to converge for {n} vars in {iters} iters: residual {res:.3e} > tol {tol:.3e}"
    )
}

fn bicgstab_step(
    rows: &[SparseRow],
    st: &mut BiCgState,
    tol_abs: f64,
    order: &str,
) -> Result<bool, String> {
    let rho_new = checked_nonzero(dot(&st.r_hat, &st.r), "rho", order, rows.len())?;
    let beta = (rho_new / st.rho) * (st.alpha / st.omega);
    update_search_dir(&mut st.p, &st.r, &st.v, beta, st.omega);
    sparse_matvec(rows, &st.p, &mut st.v);
    let denom = checked_nonzero(dot(&st.r_hat, &st.v), "denom", order, rows.len())?;
    st.alpha = rho_new / denom;
    let s = axpy_vec(&st.r, -st.alpha, &st.v);
    if max_abs(&s) <= tol_abs {
        axpy_in_place(&mut st.x, st.alpha, &st.p);
        return Ok(true);
    }
    bicgstab_finish_step(rows, st, &s, rho_new, tol_abs, order)
}

fn bicgstab_finish_step(
    rows: &[SparseRow],
    st: &mut BiCgState,
    s: &[f64],
    rho_new: f64,
    tol_abs: f64,
    order: &str,
) -> Result<bool, String> {
    let mut t = vec![0.0; rows.len()];
    sparse_matvec(rows, s, &mut t);
    let tt = checked_nonzero(dot(&t, &t), "t.t", order, rows.len())?;
    let omega = checked_nonzero(dot(&t, s) / tt, "omega", order, rows.len())?;
    axpy_in_place(&mut st.x, st.alpha, &st.p);
    axpy_in_place(&mut st.x, omega, s);
    st.r = axpy_vec(s, -omega, &t);
    st.rho = rho_new;
    st.omega = omega;
    Ok(max_abs(&st.r) <= tol_abs)
}

fn verify_solution(
    rows: &[SparseRow],
    b: &[f64],
    x: Vec<f64>,
    tol_abs: f64,
    order: &str,
) -> Result<Vec<f64>, String> {
    let res = true_residual(rows, b, &x);
    if !res.is_finite() || res > tol_abs || x.iter().any(|v| !v.is_finite()) {
        return Err(format!(
            "{order} iterative fairing residual check failed for {} vars: residual {res:.3e} > tol {tol_abs:.3e}",
            rows.len()
        ));
    }
    Ok(x)
}

fn checked_nonzero(val: f64, label: &str, order: &str, n: usize) -> Result<f64, String> {
    if !val.is_finite() || val.abs() <= SQUARED_PARAMETRIC_TOL {
        return Err(format!(
            "{order} iterative fairing breakdown ({label}={val:.3e}) for {n} vars; expected finite value > {SQUARED_PARAMETRIC_TOL:.3e}"
        ));
    }
    Ok(val)
}

fn true_residual(rows: &[SparseRow], b: &[f64], x: &[f64]) -> f64 {
    let mut ax = vec![0.0; rows.len()];
    sparse_matvec(rows, x, &mut ax);
    b.iter()
        .zip(&ax)
        .map(|(&bi, &axi)| (bi - axi).abs())
        .fold(0.0_f64, f64::max)
}

fn sparse_matvec(rows: &[SparseRow], x: &[f64], out: &mut [f64]) {
    for (dst, row) in out.iter_mut().zip(rows) {
        *dst = row.entries.iter().map(|&(c, w)| w * x[c]).sum();
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(&x, &y)| x * y).sum()
}

fn max_abs(v: &[f64]) -> f64 {
    v.iter().map(|x| x.abs()).fold(0.0_f64, f64::max)
}

fn axpy_vec(a: &[f64], scale: f64, b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(&x, &y)| x + scale * y).collect()
}

fn axpy_in_place(dst: &mut [f64], scale: f64, src: &[f64]) {
    for (d, &s) in dst.iter_mut().zip(src) {
        *d += scale * s;
    }
}

fn update_search_dir(p: &mut [f64], r: &[f64], v: &[f64], beta: f64, omega: f64) {
    for ((pi, &ri), &vi) in p.iter_mut().zip(r).zip(v) {
        *pi = ri + beta * (*pi - omega * vi);
    }
}

#[cfg(test)]
#[path = "eval_square_fairing_tests.rs"]
mod tests;
