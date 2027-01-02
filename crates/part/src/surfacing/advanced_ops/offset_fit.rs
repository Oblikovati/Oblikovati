// SPDX-License-Identifier: GPL-2.0-only
//! The curves of an offset surface that have the wanted distance from the source everywhere. The
//! offset of a curved surface has no exact form with the knots of the source (#4405).

use crate::surfacing::{
    fit_axis::{FitAxis, SURFACE_FIT_TOL_CM, transposed},
    primary_surfaces::NurbsSurfacePatch,
};
use crate::vec3;

type PointAt<'a> = dyn Fn(f64, f64) -> Result<[f64; 3], String> + 'a;

/// The surface through the places that `point_at` gives for U and V. It has the degrees and the
/// knots of `source` when they are sufficient.
///
/// Example: `let offset = fit_over(&patch, &|u, v| Ok(patch.eval(u, v)))?;`
pub(super) fn fit_over(
    source: &NurbsSurfacePatch,
    point_at: &PointAt<'_>,
) -> Result<NurbsSurfacePatch, String> {
    let mut axes = [
        FitAxis::new(source.u_degree, &source.u_knots),
        FitAxis::new(source.v_degree, &source.v_knots),
    ];
    loop {
        let fit = interpolate(&axes, point_at)?;
        let far = far_spans(&fit, &axes, point_at)?;
        if !far.iter().flatten().any(|is_far| *is_far) {
            return Ok(fit);
        }
        let is_far = |(_, far): &(_, Vec<bool>)| far.contains(&true);
        for (axis, far) in axes.iter_mut().zip(far).filter(is_far) {
            *axis = axis.refined(&far, SURFACE_FIT_TOL_CM)?;
        }
    }
}

fn interpolate([u, v]: &[FitAxis; 2], point_at: &PointAt<'_>) -> Result<NurbsSurfacePatch, String> {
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
    fit: &NurbsSurfacePatch,
    [u, v]: &[FitAxis; 2],
    point_at: &PointAt<'_>,
) -> Result<[Vec<bool>; 2], String> {
    let is_far = |u: f64, v: f64| {
        let gap = vec3::norm(vec3::sub(fit.eval(u, v), point_at(u, v)?));
        Ok::<bool, String>(gap > SURFACE_FIT_TOL_CM)
    };
    let (at_u, at_v) = (u.places(), v.places());
    let along_u = u.far_spans(&|u| any_far(&at_v, |v| is_far(u, v)))?;
    let along_v = v.far_spans(&|v| any_far(&at_u, |u| is_far(u, v)))?;
    Ok([along_u, along_v])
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
