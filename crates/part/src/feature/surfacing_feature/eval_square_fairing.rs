// SPDX-License-Identifier: GPL-2.0-only
//! Polyharmonic interior CV displacement fairing for continuity-aligned `Square` patches:
//! harmonic (`G1`) and biharmonic thin-plate (`G2+`) extension of clamped boundary-strip
//! displacements into unclaimed interior poles (#4251).

use crate::surfacing::primary_surfaces::basis::solve_linear_system;
use crate::vec3;

const MAX_DIRECT_INTERIOR_VARS: usize = 256;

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

/// Smoothly propagate clamped boundary-strip CV displacements into unclaimed interior poles
/// without disturbing any claimed boundary-strip pole (`G0..G3` preserved identically).
pub(super) fn fair_interior_deltas(
    fixed: &[Vec<bool>],
    delta: &mut [Vec<[f64; 3]>],
    max_rank: usize,
) {
    let idx = index_unclaimed_interior(fixed);
    if idx.vars.is_empty() {
        return;
    }
    if idx.vars.len() <= MAX_DIRECT_INTERIOR_VARS
        && solve_polyharmonic_direct(&idx, delta, max_rank >= 2)
    {
        return;
    }
    relax_harmonic_fallback(fixed, delta);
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
) -> bool {
    let (a, rhs) = build_polyharmonic_system(idx, delta, biharmonic);
    let Ok(sol) = solve_linear_system::<3>(a, rhs) else {
        return false;
    };
    for (&(iu, iv), v) in idx.vars.iter().zip(sol) {
        delta[iu][iv] = v;
    }
    true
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

fn relax_harmonic_fallback(fixed: &[Vec<bool>], delta: &mut [Vec<[f64; 3]>]) {
    for _ in 0..128 {
        for iu in 1..fixed.len().saturating_sub(1) {
            relax_harmonic_row(iu, fixed, delta);
        }
    }
}

fn relax_harmonic_row(iu: usize, fixed: &[Vec<bool>], delta: &mut [Vec<[f64; 3]>]) {
    for iv in 1..fixed[iu].len().saturating_sub(1) {
        if fixed[iu][iv] {
            continue;
        }
        let sum = vec3::add(
            vec3::add(delta[iu - 1][iv], delta[iu + 1][iv]),
            vec3::add(delta[iu][iv - 1], delta[iu][iv + 1]),
        );
        delta[iu][iv] = vec3::scale(sum, 0.25);
    }
}

#[cfg(test)]
#[path = "eval_square_fairing_tests.rs"]
mod tests;
