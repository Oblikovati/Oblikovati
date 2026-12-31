// SPDX-License-Identifier: GPL-2.0-only
//! The degree and the knots of one direction of a surface that goes through given places. Each fit
//! of a surface measures its error and divides the spans that are too far (#4405).

use super::primary_surfaces::{
    PrimarySurfaceError,
    basis::{collocation_matrix, compress_knots, greville_abscissae, solve_linear_system},
};

/// Largest distance of a new surface from its rule.
pub(super) const SURFACE_FIT_TOL_CM: f64 = 1.0e-3; // tol:surface-fit — 0.01 mm between the fit and the rule
/// A curve with a lower degree needs many more spans for the same accuracy.
const FIT_DEGREE: usize = 3;
/// A surface that needs more spans has an edge inside, and its result is not one surface.
const MAX_SPANS: usize = 128;
/// Places in each span where the fit is measured. It is exact at other places.
const PROBES: [f64; 3] = [0.25, 0.5, 0.75];

#[derive(Clone, Debug, PartialEq)]
pub(super) struct FitAxis {
    pub(super) degree: usize,
    pub(super) knots: Vec<f64>,
}

impl FitAxis {
    pub(super) fn new(degree: usize, knots: &[f64]) -> Self {
        let knots = knots.to_vec();
        Self { degree, knots }
    }

    /// The places where the fit is exact, one for each pole.
    pub(super) fn places(&self) -> Vec<f64> {
        greville_abscissae(self.knots.len() - self.degree - 1, self.degree, &self.knots)
    }

    /// The poles of the curve through each row of places.
    pub(super) fn solve_rows<const D: usize>(
        &self,
        rows: Vec<Vec<[f64; D]>>,
    ) -> Result<Vec<Vec<[f64; D]>>, String> {
        let matrix = collocation_matrix(&self.places(), self.degree, &self.knots);
        let text = |cause: PrimarySurfaceError| cause.to_string();
        let solve = |row| solve_linear_system(matrix.clone(), row).map_err(text);
        rows.into_iter().map(solve).collect()
    }

    /// Which spans have a probe where `is_far` is true.
    pub(super) fn far_spans(
        &self,
        is_far: &dyn Fn(f64) -> Result<bool, String>,
    ) -> Result<Vec<bool>, String> {
        let (unique, _) = compress_knots(&self.knots);
        let mut far = vec![false; unique.len() - 1];
        for (span, ends) in unique.windows(2).enumerate() {
            for share in PROBES {
                far[span] |= is_far(ends[0] + (ends[1] - ends[0]) * share)?;
            }
        }
        Ok(far)
    }

    /// Raise the degree, and divide the spans that are `far` from the rule. An inner knot keeps
    /// its continuity.
    pub(super) fn refined(&self, far: &[bool]) -> Result<Self, String> {
        check_span_count(far.len())?;
        let raise = FIT_DEGREE.saturating_sub(self.degree);
        let (unique, counts) = compress_knots(&self.knots);
        let mut knots = Vec::new();
        for (index, (knot, count)) in unique.iter().zip(counts).enumerate() {
            knots.extend(std::iter::repeat_n(*knot, count + raise));
            // The higher degree alone can be sufficient.
            if raise == 0 && far.get(index) == Some(&true) {
                knots.push((knot + unique[index + 1]) / 2.0);
            }
        }
        let degree = self.degree + raise;
        Ok(Self { degree, knots })
    }
}

fn check_span_count(spans: usize) -> Result<(), String> {
    if spans <= MAX_SPANS {
        return Ok(());
    }
    Err(format!(
        "surface with {spans} spans is more than {SURFACE_FIT_TOL_CM} cm from its rule: \
         expected a source without an edge inside, and a smaller distance"
    ))
}

/// The columns of a net as rows.
pub(super) fn transposed<const D: usize>(net: &[Vec<[f64; D]>]) -> Vec<Vec<[f64; D]>> {
    let column = |index: usize| net.iter().map(|row| row[index]).collect();
    (0..net[0].len()).map(column).collect()
}
