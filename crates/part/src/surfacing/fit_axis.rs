// SPDX-License-Identifier: GPL-2.0-only
//! The degree and the knots of one direction of a surface that goes through given places. Each fit
//! of a surface measures its error and divides the spans that are too far (#4405).

use super::primary_surfaces::{
    PrimarySurfaceError,
    basis::{
        averaged_clamped_knots, collocation_matrix, compress_knots, greville_abscissae,
        solve_linear_system,
    },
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
    /// The places that the user of the fit needs. The knots come from them, and a fit that is too
    /// far gets more places. Without them the places come from the knots.
    wanted: Option<Vec<f64>>,
    /// The user of the surface permits no more spans than this number.
    most_spans: Option<usize>,
}

impl FitAxis {
    pub(super) fn new(degree: usize, knots: &[f64]) -> Self {
        let knots = knots.to_vec();
        Self {
            degree,
            knots,
            wanted: None,
            most_spans: None,
        }
    }

    /// An axis from 0 to 1 with `spans` equal spans.
    ///
    /// Example: `let rail = FitAxis::uniform(3, 4);`
    pub(super) fn uniform(degree: usize, spans: usize) -> Self {
        let inner = (1..spans).map(|index| index as f64 / spans as f64);
        let mut knots = vec![0.0; degree + 1];
        knots.extend(inner);
        knots.extend(vec![1.0; degree + 1]);
        Self::new(degree, &knots)
    }

    /// Refuse a refinement that has more than `most` spans.
    pub(super) fn with_most_spans(self, most: usize) -> Self {
        Self {
            most_spans: Some(most),
            ..self
        }
    }

    /// An axis for a fit that is exact at `places`, which rise from the start to the end.
    ///
    /// Example: `let rail = FitAxis::through(vec![0.0, 0.3, 1.0]);`
    pub(super) fn through(places: Vec<f64>) -> Self {
        let degree = (places.len() - 1).min(FIT_DEGREE);
        Self {
            degree,
            knots: averaged_clamped_knots(&places, degree),
            wanted: Some(places),
            most_spans: None,
        }
    }

    /// The places where the fit is exact, one for each pole.
    pub(super) fn places(&self) -> Vec<f64> {
        if let Some(places) = &self.wanted {
            return places.clone();
        }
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

    /// The ends of the parts that a refinement can divide.
    fn breaks(&self) -> Vec<f64> {
        let of_knots = || compress_knots(&self.knots).0;
        self.wanted.clone().unwrap_or_else(of_knots)
    }

    /// Which spans have a probe where `is_far` is true.
    pub(super) fn far_spans(
        &self,
        is_far: &dyn Fn(f64) -> Result<bool, String>,
    ) -> Result<Vec<bool>, String> {
        let breaks = self.breaks();
        let mut far = vec![false; breaks.len() - 1];
        for (span, ends) in breaks.windows(2).enumerate() {
            for share in PROBES {
                far[span] |= is_far(part_way(ends, share))?;
            }
        }
        Ok(far)
    }

    /// Raise the degree, and divide the spans that are `far`: more than `limit` cm from the rule. An
    /// inner knot keeps its continuity.
    pub(super) fn refined(&self, far: &[bool], limit: f64) -> Result<Self, String> {
        check_span_count(far.len(), limit)?;
        self.check_most_spans(far, limit)?;
        if let Some(places) = &self.wanted {
            return Ok(Self::through(with_middles(places, far)));
        }
        let raise = FIT_DEGREE.saturating_sub(self.degree);
        let most_spans = self.most_spans;
        Ok(Self {
            most_spans,
            ..Self::new(self.degree + raise, &self.divided_knots(far, raise))
        })
    }

    /// The ends of the spans that the next refinement halves. It can raise the degree first.
    pub(super) fn divided_spans(&self, far: &[bool]) -> Vec<[f64; 2]> {
        if self.wanted.is_none() && self.degree < FIT_DEGREE {
            return Vec::new();
        }
        let breaks = self.breaks();
        let spans = breaks.windows(2).zip(far).filter(|(_, is_far)| **is_far);
        spans.map(|(ends, _)| [ends[0], ends[1]]).collect()
    }

    /// The knots for a degree that is `raise` higher, with a new one in each span that is `far`.
    fn divided_knots(&self, far: &[bool], raise: usize) -> Vec<f64> {
        let (unique, counts) = compress_knots(&self.knots);
        let mut knots = Vec::new();
        for (index, (knot, count)) in unique.iter().zip(counts).enumerate() {
            knots.extend(std::iter::repeat_n(*knot, count + raise));
            // The higher degree alone can be sufficient.
            if raise == 0 && far.get(index) == Some(&true) {
                knots.push((knot + unique[index + 1]) / 2.0);
            }
        }
        knots
    }

    fn check_most_spans(&self, far: &[bool], limit: f64) -> Result<(), String> {
        let needed = far.len() + far.iter().filter(|is_far| **is_far).count();
        match self.most_spans {
            Some(most) if needed > most => Err(format!(
                "surface with at most {most} spans is more than {limit} cm from its rule: \
                 expected a larger number of spans"
            )),
            _ => Ok(()),
        }
    }
}

/// The places, and one more in the middle of each part that is `far`.
fn with_middles(places: &[f64], far: &[bool]) -> Vec<f64> {
    let mut all = vec![places[0]];
    for (ends, is_far) in places.windows(2).zip(far) {
        all.extend(is_far.then(|| part_way(ends, 0.5)));
        all.push(ends[1]);
    }
    all
}

/// The place at a part of the span. A new place is thus equal to the probe at 0.5, which has a
/// solved section already.
fn part_way(ends: &[f64], share: f64) -> f64 {
    ends[0] + (ends[1] - ends[0]) * share
}

fn check_span_count(spans: usize, limit: f64) -> Result<(), String> {
    if spans <= MAX_SPANS {
        return Ok(());
    }
    Err(format!(
        "surface with {spans} spans is more than {limit} cm from its rule: \
         expected a source without an edge inside, and a smaller distance"
    ))
}

/// The columns of a net as rows.
pub(super) fn transposed<const D: usize>(net: &[Vec<[f64; D]>]) -> Vec<Vec<[f64; D]>> {
    let column = |index: usize| net.iter().map(|row| row[index]).collect();
    (0..net[0].len()).map(column).collect()
}
