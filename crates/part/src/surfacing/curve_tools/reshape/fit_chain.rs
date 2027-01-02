// SPDX-License-Identifier: GPL-2.0-only
//! Fit Curve: one curve with few spans for a curve, or for a chain of curves (#4405).
use crate::{
    surfacing::{
        align_rebuild::{MOST_SPANS, fitted_curve},
        curve_tools::reverse_curve,
        curves::NurbsCurve3D,
        curves_math::join_nurbs_curves_exact,
    },
    tolerances::SPATIAL_CLOSURE_TOL_CM,
    vec3,
};
use serde::{Deserialize, Serialize};

/// The structure of the new curve.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChainFit {
    pub degree: usize,
    pub spans: usize,
    /// The largest permitted distance from the sources in cm. The fit adds spans to reach it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<f64>,
}

/// Fit one curve to `pieces`, which follow one another.
///
/// # Example
/// `let curve = fit_chain(&pieces, ChainFit { degree: 3, spans: 1, tolerance: None })?;`
pub(crate) fn fit_chain(pieces: &[NurbsCurve3D], fit: ChainFit) -> Result<NurbsCurve3D, String> {
    let (source, _) = join_nurbs_curves_exact(&head_to_tail(pieces)?)?;
    if !(1..=MOST_SPANS).contains(&fit.spans) {
        return Err(format!("{} spans: expected 1 to {MOST_SPANS}", fit.spans));
    }
    let Some(tolerance) = fit.tolerance else {
        return Ok(fitted_curve(&source, fit.degree, fit.spans)?.curve);
    };
    fit_within(&source, fit, tolerance)
}

/// Add spans until the curve is in the tolerance.
fn fit_within(
    source: &NurbsCurve3D,
    fit: ChainFit,
    tolerance: f64,
) -> Result<NurbsCurve3D, String> {
    let mut nearest = f64::INFINITY;
    for spans in fit.spans..=MOST_SPANS {
        let made = fitted_curve(source, fit.degree, spans)?;
        if made.max_deviation <= tolerance {
            return Ok(made.curve);
        }
        nearest = nearest.min(made.max_deviation);
    }
    Err(format!(
        "tolerance {tolerance} cm: {MOST_SPANS} spans of degree {} reach {nearest} cm, expected a \
         larger tolerance or another degree",
        fit.degree
    ))
}

/// The pieces with the directions that make one chain. The second piece gives the direction of the
/// first one.
fn head_to_tail(pieces: &[NurbsCurve3D]) -> Result<Vec<NurbsCurve3D>, String> {
    let [first, rest @ ..] = pieces else {
        return Err("got 0 curves: expected one curve or more to fit".into());
    };
    let mut chain = vec![before_next(first, rest.first())];
    for (index, piece) in rest.iter().enumerate() {
        let [_, reached] = ends(&chain[index]);
        let gap = gap_to_ends(piece, reached);
        if gap > SPATIAL_CLOSURE_TOL_CM {
            return Err(format!(
                "curve {} of the chain: expected an end at {reached:?}, the gap is {gap} cm",
                index + 2
            ));
        }
        chain.push(from_place(piece, reached));
    }
    Ok(chain)
}

/// The first piece in the direction that ends at the next one.
fn before_next(first: &NurbsCurve3D, next: Option<&NurbsCurve3D>) -> NurbsCurve3D {
    let is_turned = next.is_some_and(|next| {
        let [start, end] = ends(first).map(|at| gap_to_ends(next, at));
        start < end
    });
    turned_if(is_turned, first)
}

fn turned_if(is_turned: bool, curve: &NurbsCurve3D) -> NurbsCurve3D {
    match is_turned {
        true => reverse_curve(curve),
        false => curve.clone(),
    }
}

/// The piece in the direction that starts at `reached`.
fn from_place(piece: &NurbsCurve3D, reached: [f64; 3]) -> NurbsCurve3D {
    let [start, end] = ends(piece).map(|at| vec3::dist(at, reached));
    turned_if(end < start, piece)
}

fn ends(curve: &NurbsCurve3D) -> [[f64; 3]; 2] {
    let (start, end) = curve.domain();
    [curve.eval(start), curve.eval(end)]
}

fn gap_to_ends(curve: &NurbsCurve3D, at: [f64; 3]) -> f64 {
    let [start, end] = ends(curve).map(|own| vec3::dist(own, at));
    start.min(end)
}

#[cfg(test)]
#[path = "fit_chain_tests.rs"]
mod tests;
