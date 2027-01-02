// SPDX-License-Identifier: GPL-2.0-only
//! The curves of an offset surface that have the wanted distance from the source everywhere. The
//! offset of a curved surface has no exact form with the knots of the source (#4405).

use crate::surfacing::{
    fit_axis::{FitAxis, transposed},
    primary_surfaces::NurbsSurfacePatch,
};
use crate::vec3;

const MM_PER_CM: f64 = 10.0;

pub(super) type PointAt<'a> = dyn Fn(f64, f64) -> Result<[f64; 3], String> + 'a;

/// The accuracy of a fit, in cm.
#[derive(Clone, Copy, Debug)]
pub(super) struct FitLimits {
    pub(super) tolerance: f64,
    /// The largest distance on the four edges.
    pub(super) edge_tolerance: f64,
    /// The fit makes no span that is shorter. Zero is no limit.
    pub(super) min_span: f64,
}

/// The surface through the places that `point_at` gives for U and V. It has the degrees and the
/// knots of `source` when they are sufficient.
///
/// Example: `let offset = fit_over(&patch, limits, &|u, v| Ok(patch.eval(u, v)))?;`
pub(super) fn fit_over(
    source: &NurbsSurfacePatch,
    limits: FitLimits,
    point_at: &PointAt<'_>,
) -> Result<NurbsSurfacePatch, String> {
    let mut axes = axes_of(source);
    loop {
        let fit = fit_once(&axes, point_at)?;
        let far = far_spans((&fit, limits), &axes, point_at)?;
        if !far.iter().flatten().any(|is_far| *is_far) {
            return Ok(fit);
        }
        check_span_lengths((&fit, limits), &axes, &far)?;
        let is_far = |(_, far): &(_, Vec<bool>)| far.contains(&true);
        for (axis, far) in axes.iter_mut().zip(far).filter(is_far) {
            *axis = axis.refined(&far, limits.tolerance)?;
        }
    }
}

/// The degrees and the knots of a surface.
pub(super) fn axes_of(source: &NurbsSurfacePatch) -> [FitAxis; 2] {
    [
        FitAxis::new(source.u_degree, &source.u_knots),
        FitAxis::new(source.v_degree, &source.v_knots),
    ]
}

/// The surface with these axes that is exact at one place for each pole.
///
/// Example: `let fit = fit_once(&[FitAxis::uniform(3, 1), FitAxis::uniform(3, 1)], &point_at)?;`
pub(super) fn fit_once(
    [u, v]: &[FitAxis; 2],
    point_at: &PointAt<'_>,
) -> Result<NurbsSurfacePatch, String> {
    let (at_u, at_v) = (u.places(), v.places());
    let row = |u: f64| at_v.iter().map(|&v| point_at(u, v)).collect();
    let samples = at_u
        .iter()
        .map(|&u| row(u))
        .collect::<Result<Vec<_>, _>>()?;
    let across = v.solve_rows(samples)?;
    let poles = transposed(&u.solve_rows(transposed(&across))?);
    let knots = [u, v].map(|axis| axis.knots.clone());
    let [u_knots, v_knots] = knots;
    NurbsSurfacePatch::new(u.degree, v.degree, u_knots, v_knots, poles, None)
        .map_err(|cause| cause.to_string())
}

/// Which spans of U and of V are too far from the wanted places. On a line through the solved
/// places of one direction, the error comes from the other direction only.
fn far_spans(
    (fit, limits): (&NurbsSurfacePatch, FitLimits),
    [u, v]: &[FitAxis; 2],
    point_at: &PointAt<'_>,
) -> Result<[Vec<bool>; 2], String> {
    let domain = [fit.u_domain(), fit.v_domain()];
    let is_far = |u: f64, v: f64| {
        let gap = vec3::norm(vec3::sub(fit.eval(u, v), point_at(u, v)?));
        Ok::<bool, String>(gap > limits.at([u, v], domain))
    };
    let (at_u, at_v) = (u.places(), v.places());
    let along_u = u.far_spans(&|u| any_far(&at_v, |v| is_far(u, v)))?;
    let along_v = v.far_spans(&|v| any_far(&at_u, |u| is_far(u, v)))?;
    Ok([along_u, along_v])
}

impl FitLimits {
    fn too_short(&self, needed: f64) -> String {
        let [tolerance, least, needed] =
            [self.tolerance, self.min_span, needed].map(|cm| cm * MM_PER_CM);
        format!(
            "an offset within {tolerance} mm needs a span of {needed:.4} mm, shorter than {least} \
             mm: expected a larger deviation tolerance or a smaller minimum span length"
        )
    }

    /// The permitted distance at the place `uv` of a surface with this domain.
    fn at(&self, uv: [f64; 2], domain: [(f64, f64); 2]) -> f64 {
        let on_edge = |(at, (start, end)): (f64, (f64, f64))| at == start || at == end;
        match uv.into_iter().zip(domain).any(on_edge) {
            true => self.edge_tolerance,
            false => self.tolerance,
        }
    }
}

/// Refuse a division that gives a span shorter than the limit. Without this, the offset would have
/// a larger deviation than the user permits, or shorter spans.
fn check_span_lengths(
    (fit, limits): (&NurbsSurfacePatch, FitLimits),
    [u, v]: &[FitAxis; 2],
    [far_u, far_v]: &[Vec<bool>; 2],
) -> Result<(), String> {
    let (at_u, at_v) = (u.places(), v.places());
    let along_u = |ends| longest(ends, &at_v, &|u, v| fit.eval(u, v));
    let along_v = |ends| longest(ends, &at_u, &|v, u| fit.eval(u, v));
    let of_u = u.divided_spans(far_u).into_iter().map(along_u);
    let lengths = of_u.chain(v.divided_spans(far_v).into_iter().map(along_v));
    let shortest = lengths.fold(f64::INFINITY, f64::min) / 2.0;
    match shortest >= limits.min_span {
        true => Ok(()),
        false => Err(limits.too_short(shortest)),
    }
}

/// The length of a span on the line across it where it is longest.
fn longest([start, end]: [f64; 2], lines: &[f64], eval: &dyn Fn(f64, f64) -> [f64; 3]) -> f64 {
    let middle = 0.5 * (start + end);
    let length = |line: &f64| {
        let [a, b, c] = [start, middle, end].map(|t| eval(t, *line));
        vec3::dist(a, b) + vec3::dist(b, c)
    };
    lines.iter().map(length).fold(0.0, f64::max)
}

fn any_far(lines: &[f64], is_far: impl Fn(f64) -> Result<bool, String>) -> Result<bool, String> {
    let mut far = false;
    for line in lines {
        far |= is_far(*line)?;
    }
    Ok(far)
}

#[cfg(test)]
#[path = "offset_fit_tests.rs"]
mod tests;
