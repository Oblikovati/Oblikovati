// SPDX-License-Identifier: GPL-2.0-only
//! Bipartite connected-component partition of a sparse row-major matrix's non-zero pattern.
use super::{DenseMatrix, LinearAlgebraError};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct MatrixComponent {
    pub(crate) rows: Vec<usize>,
    pub(crate) columns: Vec<usize>,
}

impl MatrixComponent {
    pub(crate) fn extract_sparse(
        &self,
        rows: &[Vec<(usize, f64)>],
    ) -> Result<DenseMatrix, LinearAlgebraError> {
        let local_index: BTreeMap<usize, usize> = self
            .columns
            .iter()
            .enumerate()
            .map(|(local, &global)| (global, local))
            .collect();
        let sub = self
            .rows
            .iter()
            .map(|&row| extract_sparse_row(&rows[row], &local_index, self.columns.len()))
            .collect();
        DenseMatrix::new(self.columns.len(), sub)
    }
}

fn extract_sparse_row(
    row: &[(usize, f64)],
    local_index: &BTreeMap<usize, usize>,
    width: usize,
) -> Vec<f64> {
    let mut dense = vec![0.0; width];
    for &(col, value) in row {
        if let Some(&local) = local_index.get(&col) {
            dense[local] = value;
        }
    }
    dense
}

pub(crate) fn partition_sparse_components(
    rows: &[Vec<(usize, f64)>],
    columns: usize,
    excluded_columns: &BTreeSet<usize>,
) -> Vec<MatrixComponent> {
    let mut parents: Vec<usize> = (0..columns).collect();
    let mut active = vec![false; columns];
    let anchors = link_rows(rows, excluded_columns, &mut parents, &mut active);
    collect_components(&anchors, &active, &mut parents)
}

pub(crate) fn sparse_matrix_scale(rows: &[Vec<(usize, f64)>]) -> f64 {
    let scale = rows
        .iter()
        .flatten()
        .fold(0.0_f64, |largest, &(_, entry)| largest.max(entry.abs()));
    if scale == 0.0 { 1.0 } else { scale }
}

pub(crate) fn sparse_leading_column_norm(
    rows: &[Vec<(usize, f64)>],
    columns: usize,
    scale: f64,
) -> f64 {
    let mut norms = vec![0.0_f64; columns];
    for &(col, value) in rows.iter().flatten() {
        if value != 0.0 {
            norms[col] = norms[col].hypot(value / scale);
        }
    }
    norms.into_iter().fold(0.0_f64, f64::max)
}

fn link_rows(
    rows: &[Vec<(usize, f64)>],
    excluded_columns: &BTreeSet<usize>,
    parents: &mut [usize],
    active: &mut [bool],
) -> Vec<Option<usize>> {
    rows.iter()
        .map(|row| link_one_row(row, excluded_columns, parents, active))
        .collect()
}

fn link_one_row(
    row: &[(usize, f64)],
    excluded_columns: &BTreeSet<usize>,
    parents: &mut [usize],
    active: &mut [bool],
) -> Option<usize> {
    let mut anchor = None;
    for &(col, value) in row {
        if value == 0.0 || excluded_columns.contains(&col) {
            continue;
        }
        active[col] = true;
        match anchor {
            None => anchor = Some(col),
            Some(first) => union(parents, first, col),
        }
    }
    anchor
}

fn collect_components(
    anchors: &[Option<usize>],
    active: &[bool],
    parents: &mut [usize],
) -> Vec<MatrixComponent> {
    let mut groups = group_active_columns(active, parents);
    attach_anchor_rows(anchors, parents, &mut groups);
    groups.into_values().collect()
}

fn group_active_columns(
    active: &[bool],
    parents: &mut [usize],
) -> BTreeMap<usize, MatrixComponent> {
    let mut groups: BTreeMap<usize, MatrixComponent> = BTreeMap::new();
    for (col, &used) in active.iter().enumerate() {
        if !used {
            continue;
        }
        let root = find(parents, col);
        groups.entry(root).or_default().columns.push(col);
    }
    groups
}

fn attach_anchor_rows(
    anchors: &[Option<usize>],
    parents: &mut [usize],
    groups: &mut BTreeMap<usize, MatrixComponent>,
) {
    for (row, anchor) in anchors.iter().enumerate() {
        let Some(col) = *anchor else {
            continue;
        };
        let root = find(parents, col);
        groups
            .get_mut(&root)
            .expect("active column root")
            .rows
            .push(row);
    }
}

fn find(parents: &mut [usize], mut node: usize) -> usize {
    while parents[node] != node {
        parents[node] = parents[parents[node]];
        node = parents[node];
    }
    node
}

fn union(parents: &mut [usize], first: usize, second: usize) {
    let a = find(parents, first);
    let b = find(parents, second);
    if a != b {
        parents[a.max(b)] = a.min(b);
    }
}
