// SPDX-License-Identifier: GPL-2.0-only
//! How far the change of an alignment goes: more CV rows behind the edge, and a part of the edge
//! only (#4405).
use super::{
    align_both::AlignSide,
    align_locks::require_unit_weights,
    align_options::{AlignModifyMode, AlignSurfaceOptions},
    curve_math::sample_curve_params_at_arc_fractions,
    surface_align::{SolvedRow, shift_row},
    surface_align_helpers::{edge_layout, read_boundary_row},
    surface_align_refine::{extract_boundary_curve, insert_surface_knot},
};
use crate::{
    surfacing::{
        curves::NurbsCurve3D, primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge,
    },
    tolerances::COARSE_SOLVER_TOL,
    vec3,
};
use serde::{Deserialize, Serialize};

/// The largest number of extra rows that a user can set.
const MOST_ROWS: usize = 10;

/// How far the change of an alignment goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlignSpread {
    /// The number of CV rows behind the ones that the continuity needs, which follow them less and
    /// less.
    #[serde(default)]
    pub extra_rows: usize,
    /// The start and the end of the aligned part as fractions of the length of the edge. `None` is
    /// the complete edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<[f64; 2]>,
}

impl AlignSpread {
    /// True when only the rows that the continuity needs change, along the complete edge.
    ///
    /// # Example
    /// `assert!(AlignSpread::default().is_default());`
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn fractions(&self) -> [f64; 2] {
        self.range.unwrap_or([0.0, 1.0])
    }
}

/// The aligned part of the edge of `moved`, as fractions of its parameter domain.
///
/// # Example
/// `let [start, end] = aligned_part((&moved, SurfaceBoundaryEdge::UMin), options.spread)?;`
pub fn aligned_part((moved, edge): AlignSide<'_>, spread: AlignSpread) -> Result<[f64; 2], String> {
    let Some(range) = spread.range else {
        return Ok([0.0, 1.0]);
    };
    let curve = extract_boundary_curve(moved, edge)?;
    let (first, last) = curve.domain();
    let ends = sample_curve_params_at_arc_fractions(&curve, &range);
    Ok([ends[0], ends[1]].map(|at| (at - first) / (last - first)))
}

/// Refuse a spread that the surface cannot have, or that a different option contradicts.
pub(super) fn require_spread(
    work: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    (rank, options): (usize, AlignSurfaceOptions),
) -> Result<(), String> {
    let extra_rows = options.spread.extra_rows;
    if options.spread.is_default() {
        return Ok(());
    }
    require_agreement(options)?;
    require_rows(work, edge, (rank, extra_rows))?;
    // The shape changes only with the CVs when their weights stay.
    (0..=rank + extra_rows).try_for_each(|depth| require_unit_weights(work, edge, depth))
}

fn require_agreement(options: AlignSurfaceOptions) -> Result<(), String> {
    let AlignSpread { extra_rows, range } = options.spread;
    // The second surface has different fractions along its edge, and it would move everywhere.
    if range.is_some() && options.for_fixed_surface().is_some() {
        return Err("aligned part of the edge: expected one surface that changes".into());
    }
    // This mode moves all the rows behind the edge already.
    if extra_rows > 0 && options.modify == AlignModifyMode::Project {
        return Err(format!(
            "{extra_rows} blending rows: expected the mode edge"
        ));
    }
    Ok(())
}

fn require_rows(
    work: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    (rank, extra): (usize, usize),
) -> Result<(), String> {
    let (_, _, count, ..) = edge_layout(work, edge);
    if extra > MOST_ROWS {
        return Err(format!("{extra} blending rows: expected 0 to {MOST_ROWS}"));
    }
    if rank + 1 + extra > count {
        return Err(format!(
            "insufficient free CV rows: {} for the continuity and {extra} for the blending, the \
             surface has {count}",
            rank + 1
        ));
    }
    Ok(())
}

/// The change of the row at the place `part` between a full change (0) and no change (1).
fn fade(part: f64) -> f64 {
    1.0 - part * part * (3.0 - 2.0 * part)
}

/// Add the `extra` rows behind the solved ones. Each one follows the last solved row less.
pub(super) fn blend_rows(
    work: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    solved: &mut Vec<SolvedRow>,
    (rank, extra): (usize, usize),
) {
    // A locked row does not change, thus nothing follows it.
    let Some((_, last)) = solved.iter().find(|(depth, _)| *depth == rank) else {
        return;
    };
    let start = read_boundary_row(&work.cv_grid, edge, rank);
    let change = last.iter().zip(&start);
    let change: Vec<_> = change.map(|(to, from)| vec3::sub(*to, *from)).collect();
    let follow = |k: usize| {
        let share = fade(k as f64 / (extra + 1) as f64);
        let row = read_boundary_row(&work.cv_grid, edge, rank + k);
        (rank + k, shift_row(&row, &change, share))
    };
    solved.extend((1..=extra).map(follow).collect::<Vec<_>>());
}

/// The part of the edge that the alignment changes, as parameters of the moved surface.
#[derive(Clone, Copy, Debug)]
pub(super) struct AlignedPart {
    start: f64,
    end: f64,
}

/// Prepare the surface for an alignment of the part from `start` to `end` of the length of its edge.
/// The new knots keep the shape. They let the CVs change the part and one distance between two CVs
/// at each side of it, and nothing else.
pub(super) fn with_part_knots(
    work: NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    fractions: [f64; 2],
) -> Result<(NurbsSurfacePatch, AlignedPart), String> {
    check_part(fractions)?;
    let curve = extract_boundary_curve(&work, edge)?;
    let ends = sample_curve_params_at_arc_fractions(&curve, &fractions);
    let part = AlignedPart {
        start: ends[0],
        end: ends[1],
    };
    let is_u = matches!(edge, SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax);
    let work = part
        .new_knots(&curve)
        .into_iter()
        .try_fold(work, |work, knot| insert_surface_knot(&work, is_u, knot, 1))?;
    Ok((work, part))
}

fn check_part([start, end]: [f64; 2]) -> Result<(), String> {
    match 0.0 <= start && start < end && end <= 1.0 {
        true => Ok(()),
        false => Err(format!(
            "aligned part {start} to {end}: expected 0 <= start < end <= 1"
        )),
    }
}

impl AlignedPart {
    /// The start and the end as parameters.
    pub(super) const fn ends(&self) -> [f64; 2] {
        [self.start, self.end]
    }

    /// The knots at the ends of the part, and those beside it for the way back to the old shape.
    fn new_knots(&self, edge: &NurbsCurve3D) -> Vec<f64> {
        let (first, last) = edge.domain();
        let step = (last - first) / (edge.control_points.len() - 1) as f64 / edge.degree as f64;
        let steps = (0..=edge.degree).map(|index| index as f64 * step);
        let knots = steps.flat_map(|by| [self.start - by, self.end + by]);
        // The knots of the edge include its two ends.
        let margin = COARSE_SOLVER_TOL * (last - first);
        let is_new = |knot: &f64| edge.knots.iter().all(|old| (old - knot).abs() > margin);
        let inside = knots.filter(|knot| (first..last).contains(knot));
        inside.filter(is_new).collect()
    }

    /// The scale at each of `params`: `ends` at the ends of the part, and linear between them.
    pub(super) fn scales(&self, ends: [f64; 2], params: &[f64]) -> Vec<f64> {
        let part = |at: &f64| (at - self.start) / (self.end - self.start);
        let scale = |at| ends[0] + part(at) * (ends[1] - ends[0]);
        params.iter().map(scale).collect()
    }

    /// Keep the old CV in each column that has no effect in the part.
    pub(super) fn limit(
        &self,
        work: &NurbsSurfacePatch,
        edge: SurfaceBoundaryEdge,
        solved: &mut [SolvedRow],
    ) {
        let (_, _, _, degree, knots, columns) = edge_layout(work, edge);
        let is_outside =
            |column: usize| knots[column + degree + 1] <= self.start || knots[column] >= self.end;
        for (depth, row) in solved {
            let old = read_boundary_row(&work.cv_grid, edge, *depth);
            for column in (0..columns).filter(|column| is_outside(*column)) {
                row[column] = old[column];
            }
        }
    }
}

#[cfg(test)]
#[path = "align_spread_tests.rs"]
mod tests;
