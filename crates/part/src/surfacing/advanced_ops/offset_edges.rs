// SPDX-License-Identifier: GPL-2.0-only
//! The edges of an offset surface with a given structure, as near to the exact offset as that
//! structure permits (#4405).

use super::offset_fit::PointAt;
use crate::{
    surfacing::primary_surfaces::{
        NurbsSurfacePatch,
        basis::{basis_functions, compress_knots, find_span, solve_linear_system},
    },
    vec3,
};

/// Measured places in each span, for each pole that a span adds.
const PLACES_PER_SPAN: usize = 16;

/// Replace the poles of the four edges by the ones with the smallest sum of squared distances from
/// the exact edges. The corners and the interior poles stay.
///
/// Example: `let offset = with_accurate_edges(offset, &|u, v| rule.point(u, v))?;`
pub(super) fn with_accurate_edges(
    mut surface: NurbsSurfacePatch,
    point_at: &PointAt<'_>,
) -> Result<NurbsSurfacePatch, String> {
    let (start, end) = surface.u_domain();
    for (row, u) in [(0, start), (surface.poles_u() - 1, end)] {
        let weights = surface.weights.as_ref().map(|rows| rows[row].clone());
        let edge = EdgeCurve::new(surface.v_degree, &surface.v_knots, weights);
        surface.cv_grid[row] = edge.fitted(surface.cv_grid[row].clone(), &|v| point_at(u, v))?;
    }
    fit_columns(&mut surface, point_at)?;
    Ok(surface)
}

/// The edges at the two ends of V.
fn fit_columns(surface: &mut NurbsSurfacePatch, point_at: &PointAt<'_>) -> Result<(), String> {
    let (start, end) = surface.v_domain();
    for (column, v) in [(0, start), (surface.poles_v() - 1, end)] {
        let poles = surface.cv_grid.iter().map(|row| row[column]).collect();
        let weights = surface.weights.as_ref();
        let weights = weights.map(|rows| rows.iter().map(|row| row[column]).collect());
        let edge = EdgeCurve::new(surface.u_degree, &surface.u_knots, weights);
        let fitted = edge.fitted(poles, &|u| point_at(u, v))?;
        for (row, pole) in surface.cv_grid.iter_mut().zip(fitted) {
            row[column] = pole;
        }
    }
    Ok(())
}

/// The places of an edge and the share of each pole in them.
struct EdgeCurve {
    places: Vec<f64>,
    shares: Vec<Vec<f64>>,
}

impl EdgeCurve {
    fn new(degree: usize, knots: &[f64], weights: Option<Vec<f64>>) -> Self {
        let places = places_in_spans(knots);
        let share = |place: &f64| pole_shares(*place, degree, knots);
        let mut shares: Vec<Vec<f64>> = places.iter().map(share).collect();
        for row in shares.iter_mut().filter(|_| weights.is_some()) {
            let weighted = row.iter().zip(weights.iter().flatten());
            let weighted: Vec<f64> = weighted.map(|(share, weight)| share * weight).collect();
            let total: f64 = weighted.iter().sum();
            *row = weighted.iter().map(|share| share / total).collect();
        }
        Self { places, shares }
    }

    /// The poles of the edge. Its two ends are exact already, and they stay.
    fn fitted(
        &self,
        mut poles: Vec<[f64; 3]>,
        point_at: &dyn Fn(f64) -> Result<[f64; 3], String>,
    ) -> Result<Vec<[f64; 3]>, String> {
        let last = poles.len() - 1;
        if last < 2 {
            return Ok(poles);
        }
        let rest = |(place, shares): (&f64, &Vec<f64>)| {
            let [start, end] = [0, last].map(|i| vec3::scale(poles[i], shares[i]));
            Ok(vec3::sub(point_at(*place)?, vec3::add(start, end)))
        };
        let rests: Result<Vec<_>, String> =
            self.places.iter().zip(&self.shares).map(rest).collect();
        let solved = self.least_squares(last, &rests?)?;
        poles[1..last].copy_from_slice(&solved);
        Ok(poles)
    }

    fn least_squares(&self, last: usize, rests: &[[f64; 3]]) -> Result<Vec<[f64; 3]>, String> {
        let product = |i: usize, j: usize| self.shares.iter().map(|row| row[i] * row[j]).sum();
        let row = |i: usize| (1..last).map(|j| product(i, j)).collect();
        let matrix: Vec<Vec<f64>> = (1..last).map(row).collect();
        let side = |i: usize| {
            let terms = self.shares.iter().zip(rests);
            let terms = terms.map(|(shares, rest)| vec3::scale(*rest, shares[i]));
            terms.fold([0.0; 3], vec3::add)
        };
        let sides = (1..last).map(side).collect();
        solve_linear_system(matrix, sides).map_err(|cause| cause.to_string())
    }
}

/// The share of each pole in the place of the curve at `t`.
fn pole_shares(t: f64, degree: usize, knots: &[f64]) -> Vec<f64> {
    let count = knots.len() - degree - 1;
    let span = find_span(count, degree, t, knots);
    let mut shares = vec![0.0; count];
    shares[span - degree..=span].copy_from_slice(&basis_functions(span, t, degree, knots));
    shares
}

fn places_in_spans(knots: &[f64]) -> Vec<f64> {
    let (breaks, _) = compress_knots(knots);
    let inside = |ends: &[f64]| {
        let [start, end] = [ends[0], ends[1]];
        let part = move |i: usize| (i as f64 + 0.5) / PLACES_PER_SPAN as f64;
        (0..PLACES_PER_SPAN).map(move |i| start + (end - start) * part(i))
    };
    breaks.windows(2).flat_map(inside).collect()
}

#[cfg(test)]
#[path = "offset_edges_tests.rs"]
mod tests;
