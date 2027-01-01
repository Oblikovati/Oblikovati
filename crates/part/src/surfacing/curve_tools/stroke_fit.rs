// SPDX-License-Identifier: GPL-2.0-only
//! Fit a curve near the samples of a freehand stroke (#4405).
//!
//! A least-squares fit with chord parameters. The ends stay at the first and the last sample.
use super::super::{
    align_rebuild::closest_point_distance,
    curves::NurbsCurve3D,
    curves_math::{basis_funs_ders, find_span, solve_linear_system_3d},
};
use crate::vec3;

/// The wanted degree, and how near and with how many spans the curve follows the samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StrokeFit {
    pub degree: usize,
    /// In cm.
    pub tolerance: f64,
    pub max_spans: usize,
}

const FEWEST_SAMPLES: usize = 3;

/// The curve with the fewest spans that is near enough to all samples, and its largest distance
/// from them in cm. When no permitted number of spans is enough, the nearest curve is the result.
///
/// # Example
/// `let (curve, distance) = fit_stroke(&samples, StrokeFit { degree: 3, tolerance: 0.1, max_spans: 2 })?;`
pub(crate) fn fit_stroke(
    samples: &[[f64; 3]],
    wanted: StrokeFit,
) -> Result<(NurbsCurve3D, f64), String> {
    let params = chord_params(samples)?;
    // A curve has one point more than its degree, and each of them needs a sample.
    let degree = wanted.degree.min(samples.len() - 1);
    let most = wanted.max_spans.clamp(1, samples.len() - degree);
    nearest_fit((samples, &params), (degree, most, wanted.tolerance))
}

fn nearest_fit(
    (samples, params): (&[[f64; 3]], &[f64]),
    (degree, most, tolerance): (usize, usize, f64),
) -> Result<(NurbsCurve3D, f64), String> {
    let mut best: Option<(NurbsCurve3D, f64)> = None;
    for spans in 1..=most {
        let fitted = fit_spans(samples, params, degree, spans)?;
        let distance = largest_distance(&fitted, samples, params);
        if best.as_ref().is_none_or(|(_, least)| distance < *least) {
            best = Some((fitted, distance));
        }
        if distance <= tolerance {
            break;
        }
    }
    best.ok_or_else(|| format!("{} samples: expected a finite curve", samples.len()))
}

fn chord_params(samples: &[[f64; 3]]) -> Result<Vec<f64>, String> {
    let steps = samples.windows(2).map(|pair| vec3::dist(pair[0], pair[1]));
    let mut length = 0.0;
    let reached = steps.map(|step| {
        length += step;
        length
    });
    let reached: Vec<f64> = std::iter::once(0.0).chain(reached).collect();
    if samples.len() < FEWEST_SAMPLES || !length.is_normal() {
        let count = samples.len();
        return Err(format!(
            "stroke with {count} samples and a length of {length} cm: expected 3 or more places"
        ));
    }
    Ok(reached.into_iter().map(|at| at / length).collect())
}

fn fit_spans(
    samples: &[[f64; 3]],
    params: &[f64],
    degree: usize,
    spans: usize,
) -> Result<NurbsCurve3D, String> {
    let knots = knots_near(params, degree, spans);
    let count = degree + spans;
    let rows: Vec<Vec<f64>> = params
        .iter()
        .map(|at| basis_row(*at, degree, count, &knots))
        .collect();
    let (first, last) = (samples[0], samples[samples.len() - 1]);
    let mut points = vec![first];
    if count > 2 {
        points.extend(inner_points(samples, &rows, [first, last])?);
    }
    points.push(last);
    NurbsCurve3D::from_explicit(degree, points, None, knots)
}

/// Each span gets samples, thus the equations have one solution (Piegl and Tiller, 9.68).
fn knots_near(params: &[f64], degree: usize, spans: usize) -> Vec<f64> {
    let step = params.len() as f64 / spans as f64;
    let inner = (1..spans).map(|knot| {
        let place = knot as f64 * step;
        let (before, part) = (place.floor() as usize, place.fract());
        params[before - 1] * (1.0 - part) + params[before] * part
    });
    let mut knots = vec![0.0; degree + 1];
    knots.extend(inner);
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

fn basis_row(at: f64, degree: usize, count: usize, knots: &[f64]) -> Vec<f64> {
    let span = find_span(count - 1, degree, at, knots);
    let mut row = vec![0.0; count];
    let values = basis_funs_ders(span, at, degree, 0, knots);
    row[span - degree..=span].copy_from_slice(&values[0]);
    row
}

/// The normal equations for the points between the two fixed ends.
fn inner_points(
    samples: &[[f64; 3]],
    rows: &[Vec<f64>],
    ends: [[f64; 3]; 2],
) -> Result<Vec<[f64; 3]>, String> {
    let inner = rows[0].len() - 2;
    let rests = without_ends(samples, rows, ends);
    let product = |i: usize, j: usize| rows.iter().map(|row| row[i] * row[j]).sum();
    let side = |i: usize| {
        let parts = rows.iter().zip(&rests);
        parts.fold([0.0; 3], |sum, (row, rest)| {
            vec3::add(sum, vec3::scale(*rest, row[i]))
        })
    };
    let line = |i: usize| (1..=inner).map(|j| product(i, j)).collect();
    let matrix = (1..=inner).map(line).collect();
    solve_linear_system_3d(matrix, (1..=inner).map(side).collect())
}

/// The part of each sample that the points between the ends must give.
fn without_ends(
    samples: &[[f64; 3]],
    rows: &[Vec<f64>],
    [first, last]: [[f64; 3]; 2],
) -> Vec<[f64; 3]> {
    let rest = |(row, sample): (&Vec<f64>, &[f64; 3])| {
        let start = vec3::scale(first, row[0]);
        let end = vec3::scale(last, row[row.len() - 1]);
        vec3::sub(*sample, vec3::add(start, end))
    };
    rows.iter().zip(samples).map(rest).collect()
}

fn largest_distance(curve: &NurbsCurve3D, samples: &[[f64; 3]], params: &[f64]) -> f64 {
    let places = samples.iter().zip(params);
    let distances = places.map(|(sample, at)| closest_point_distance(curve, *sample, *at));
    distances.fold(0.0, f64::max)
}
