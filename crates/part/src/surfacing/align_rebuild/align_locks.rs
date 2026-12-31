// SPDX-License-Identifier: GPL-2.0-only
//! CV rows of the moved surface that an alignment must not change (#4405).
use super::{
    curve_edit::collocation_matrix,
    surface_align::AlignSurfaceOptions,
    surface_align_helpers::{edge_layout, read_boundary_row, read_weight_row},
};
use crate::{
    surfacing::{primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge},
    vec3,
};

/// For each row from the edge: the points of a locked row at the places of the alignment.
pub(super) type LockedRows = [Option<Vec<[f64; 3]>>; 2];

impl AlignSurfaceOptions {
    const fn locks(&self) -> [bool; 2] {
        [self.lock_position, self.lock_tangent]
    }
}

/// Refuse the locks when the surface has too few rows across the edge. The alignment could add
/// rows, but then a locked row would not be a row of the surface of the user.
pub(super) fn require_free_rows(
    moved: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    rank: usize,
    options: AlignSurfaceOptions,
) -> Result<(), String> {
    let locked = options.locks().into_iter().filter(|it| *it).count();
    let (_, _, rows, ..) = edge_layout(moved, edge);
    let needed = locked + rank + 1;
    if locked > 0 && needed > rows {
        return Err(format!(
            "insufficient free CV rows: {locked} locked and {} for the continuity, the surface has \
             {rows}",
            rank + 1
        ));
    }
    Ok(())
}

/// Read the locked rows of `work` at `params`, the places along the edge.
pub(super) fn locked_rows(
    work: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    params: &[f64],
    options: AlignSurfaceOptions,
) -> Result<LockedRows, String> {
    let mut rows = [None, None];
    for (depth, is_locked) in options.locks().into_iter().enumerate() {
        if is_locked {
            require_unit_weights(work, edge, depth)?;
            rows[depth] = Some(row_points(work, edge, depth, params));
        }
    }
    Ok(rows)
}

/// The equations of an alignment are for CVs with the weight 1. Another weight in a row that the
/// alignment reads would change the tangent.
pub(super) fn require_unit_weights(
    work: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    depth: usize,
) -> Result<(), String> {
    let weights = work.weights.as_ref();
    let weights = weights.map_or_else(Vec::new, |grid| read_weight_row(grid, edge, depth));
    match weights.iter().find(|weight| **weight != 1.0) {
        Some(weight) => Err(format!(
            "CV row {depth} has the weight {weight}: expected 1 in each CV"
        )),
        None => Ok(()),
    }
}

fn row_points(
    work: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    depth: usize,
    params: &[f64],
) -> Vec<[f64; 3]> {
    let (.., degree, knots, _) = edge_layout(work, edge);
    let poles = read_boundary_row(&work.cv_grid, edge, depth);
    let basis = collocation_matrix(params, degree, knots);
    let point = |row: &Vec<f64>| {
        let parts = row.iter().zip(&poles);
        parts.fold([0.0; 3], |sum, (part, pole)| {
            vec3::add(sum, vec3::scale(*pole, *part))
        })
    };
    basis.iter().map(point).collect()
}

#[cfg(test)]
#[path = "align_locks_tests.rs"]
mod tests;
