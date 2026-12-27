// SPDX-License-Identifier: GPL-2.0-only
//! Resolve Through All against conservative analytic bounds of the current target.
use super::{hole_evaluation::analytic_bounds, *};
use crate::{feature::sketch_prism::ThroughAllDirection, sketch::SketchPlane};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn named_prism_through_all_span(
        &self,
        body: &NamedSolid,
        plane: SketchPlane,
        direction: ThroughAllDirection,
    ) -> Result<(f64, f64), String> {
        let resolution = match body {
            NamedSolid::Prism(body) => body
                .certification
                .as_ref()
                .map(|evidence| evidence.resolution),
            NamedSolid::Derived(body) => body.resolution(),
        }
        .ok_or("extrude Through All: expected certified target bounds")?;
        let shape = body.native_shape(self.history, self.document)?;
        let bounds = analytic_bounds(shape, "extrude Through All")?;
        normal_span(bounds, plane, direction, resolution.maximum_tolerance)
    }
}

fn normal_span(
    bounds: [f64; 6],
    plane: SketchPlane,
    dir: ThroughAllDirection,
    tol: f64,
) -> Result<(f64, f64), String> {
    let origin = plane.recipe().origin;
    let [lo, hi] = project_normal_bounds(bounds, origin, plane.normal())?;
    let m = tol
        + 16.
            * f64::EPSILON
            * bounds
                .into_iter()
                .chain(origin)
                .map(f64::abs)
                .fold(0., f64::max);
    let (start, depth) =
        select_directional_span(dir, (lo, hi), ((lo - m).next_down(), (hi + m).next_up()))?;
    require_nonzero_span(start, depth)
}

fn require_nonzero_span(start: f64, depth: f64) -> Result<(f64, f64), String> {
    (start.is_finite() && depth.is_finite() && depth != 0.)
        .then_some((start, depth))
        .ok_or_else(|| {
            format!(
                "extrude Through All start {start}, sweep {depth}: expected a finite nonzero span"
            )
        })
}

fn project_normal_bounds(
    bounds: [f64; 6],
    origin: [f64; 3],
    normal: [f64; 3],
) -> Result<[f64; 2], String> {
    let [lo, hi] = [false, true].map(|u| {
        (0..3)
            .map(|i| {
                (bounds[if u == (normal[i] >= 0.) { i + 3 } else { i }] - origin[i]) * normal[i]
            })
            .sum::<f64>()
    });
    (lo.is_finite() && hi.is_finite() && lo < hi)
        .then_some([lo, hi])
        .ok_or_else(|| format!("extrude Through All projected bounds [{lo}, {hi}]: expected finite increasing offsets"))
}

fn select_directional_span(
    direction: ThroughAllDirection,
    (lower, upper): (f64, f64),
    (before, after): (f64, f64),
) -> Result<(f64, f64), String> {
    match direction {
        ThroughAllDirection::Positive if upper > 0. => Ok((0., after)),
        ThroughAllDirection::Negative if lower < 0. => Ok((0., before)),
        ThroughAllDirection::Symmetric => {
            let start = before.min(0.);
            Ok((start, (after.max(0.) - start).next_up()))
        }
        _ => Err(format!(
            "extrude Through All {direction:?}: target offsets [{lower}, {upper}] do not reach the selected side"
        )),
    }
}

#[cfg(test)]
#[path = "extrusion_span_tests.rs"]
mod tests;
