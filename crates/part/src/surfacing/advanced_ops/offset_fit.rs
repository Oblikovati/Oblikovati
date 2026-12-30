// SPDX-License-Identifier: GPL-2.0-only
//! The curves of an offset surface that have the wanted distance from the source everywhere. The
//! offset of a curved surface has no exact form with the knots of the source (#4405).

use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{collocation_matrix, compress_knots, greville_abscissae, solve_linear_system},
};
use crate::vec3;

/// Largest distance of the new surface from the true offset.
const OFFSET_FIT_TOL_CM: f64 = 1.0e-3; // tol:offset-fit — 0.01 mm between the fit and the offset
/// A curve with a lower degree needs many more spans for the same accuracy.
const FIT_DEGREE: usize = 3;
/// A surface that needs more spans has an edge inside, and its offset is not one surface.
const MAX_SPANS: usize = 128;
/// Places in each span where the fit is measured. It is exact at other places.
const PROBES: [f64; 3] = [0.25, 0.5, 0.75];

type PointAt<'a> = dyn Fn(f64, f64) -> Result<[f64; 3], String> + 'a;
type Net = Vec<Vec<[f64; 3]>>;

/// The degree and the knots of one direction.
#[derive(Clone, Debug, PartialEq)]
struct Axis {
    degree: usize,
    knots: Vec<f64>,
}

impl Axis {
    fn new(degree: usize, knots: &[f64]) -> Self {
        let knots = knots.to_vec();
        Self { degree, knots }
    }

    fn places(&self) -> Vec<f64> {
        greville_abscissae(self.knots.len() - self.degree - 1, self.degree, &self.knots)
    }

    /// Raise the degree, and divide the spans that are `far` from the offset. An inner knot keeps
    /// its continuity.
    fn refined(&self, far: &[bool]) -> Result<Self, String> {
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
        "offset surface with {spans} spans is more than {OFFSET_FIT_TOL_CM} cm from the offset: \
         expected a source without an edge inside, and a smaller distance"
    ))
}

/// The surface through the places that `point_at` gives for U and V. It has the degrees and the
/// knots of `source` when they are sufficient.
///
/// Example: `let offset = fit_over(&patch, &|u, v| Ok(patch.eval(u, v)))?;`
pub(super) fn fit_over(
    source: &NurbsSurfacePatch,
    point_at: &PointAt<'_>,
) -> Result<NurbsSurfacePatch, String> {
    let mut axes = [
        Axis::new(source.u_degree, &source.u_knots),
        Axis::new(source.v_degree, &source.v_knots),
    ];
    loop {
        let fit = interpolate(&axes, point_at)?;
        let far = far_spans(&fit, &axes, point_at)?;
        if !far.iter().flatten().any(|is_far| *is_far) {
            return Ok(fit);
        }
        let is_far = |(_, far): &(_, Vec<bool>)| far.contains(&true);
        for (axis, far) in axes.iter_mut().zip(far).filter(is_far) {
            *axis = axis.refined(&far)?;
        }
    }
}

fn interpolate([u, v]: &[Axis; 2], point_at: &PointAt<'_>) -> Result<NurbsSurfacePatch, String> {
    let (at_u, at_v) = (u.places(), v.places());
    let row = |u: f64| at_v.iter().map(|&v| point_at(u, v)).collect();
    let samples: Net = at_u.iter().map(|&u| row(u)).collect::<Result<_, _>>()?;
    let across = solve_rows(&at_v, v, samples)?;
    let poles = transposed(&solve_rows(&at_u, u, transposed(&across))?);
    let knots = [u, v].map(|axis| axis.knots.clone());
    let [u_knots, v_knots] = knots;
    NurbsSurfacePatch::new(u.degree, v.degree, u_knots, v_knots, poles, None).map_err(text)
}

/// The poles of the curve through each row of places.
fn solve_rows(places: &[f64], axis: &Axis, rows: Net) -> Result<Net, String> {
    let matrix = collocation_matrix(places, axis.degree, &axis.knots);
    let solve = |row| solve_linear_system(matrix.clone(), row).map_err(text);
    rows.into_iter().map(solve).collect()
}

fn text(cause: PrimarySurfaceError) -> String {
    cause.to_string()
}

fn transposed(net: &Net) -> Net {
    let column = |index: usize| net.iter().map(|row| row[index]).collect();
    (0..net[0].len()).map(column).collect()
}

/// Which spans of U and of V are too far from the wanted places. On a line through the solved
/// places of one direction, the error comes from the other direction only.
fn far_spans(
    fit: &NurbsSurfacePatch,
    [u, v]: &[Axis; 2],
    point_at: &PointAt<'_>,
) -> Result<[Vec<bool>; 2], String> {
    let is_far = |u: f64, v: f64| {
        let gap = vec3::norm(vec3::sub(fit.eval(u, v), point_at(u, v)?));
        Ok::<bool, String>(gap > OFFSET_FIT_TOL_CM)
    };
    let along_u = spans(u, &v.places(), &is_far)?;
    let along_v = spans(v, &u.places(), &|v, u| is_far(u, v))?;
    Ok([along_u, along_v])
}

fn spans(
    axis: &Axis,
    lines: &[f64],
    is_far: &dyn Fn(f64, f64) -> Result<bool, String>,
) -> Result<Vec<bool>, String> {
    let (unique, _) = compress_knots(&axis.knots);
    let mut far = vec![false; unique.len() - 1];
    for (span, ends) in unique.windows(2).enumerate() {
        for share in PROBES {
            let at = ends[0] + (ends[1] - ends[0]) * share;
            for &line in lines {
                far[span] |= is_far(at, line)?;
            }
        }
    }
    Ok(far)
}

#[cfg(test)]
#[path = "offset_fit_tests.rs"]
mod tests;
