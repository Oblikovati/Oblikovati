// SPDX-License-Identifier: GPL-2.0-only
//! A Flat handle: the curve keeps its tangent and has no curvature at the fit point (#4430).
//!
//! A cubic span has no free pole for this condition, because its four poles already give the
//! positions and the tangents of its ends. A span of degree 5 also gives the second derivatives,
//! and the same cubic span has an exact form of that degree.

use crate::kernel::planar_curve::PlanarSplineDefinition;

const CUBIC: usize = 3;
const QUINTIC: usize = 5;

/// Take away the curvature at the fit points `flat` of a handled spline, whose cubic spans go from
/// one fit point to the next. The shape of each span without such an end stays the same.
///
/// Example: `flatten(&mut definition, &[1], spline.closed())`.
pub(super) fn flatten(spline: &mut PlanarSplineDefinition, flat: &[usize], closed: bool) {
    if flat.is_empty() || spline.degree != CUBIC as i32 {
        return;
    }
    let spans = (spline.poles.len() - 1) / CUBIC;
    let fit_points = if closed { spans } else { spans + 1 };
    let mut poles = vec![spline.poles[0]];
    for span in 0..spans {
        let cubic = [0, 1, 2, 3].map(|pole| spline.poles[span * CUBIC + pole]);
        let ends = [span, (span + 1) % fit_points];
        poles.extend(quintic_span(cubic, ends.map(|end| flat.contains(&end))));
    }
    spline.poles = poles;
    spline.degree = QUINTIC as i32;
    // Each cubic multiplicity is 3 between two spans and 4 at an end.
    for multiplicity in &mut spline.multiplicities {
        *multiplicity += (QUINTIC - CUBIC) as i32;
    }
}

/// The poles after the first one. The derivatives are for a span of length 1.
fn quintic_span([a, b, c, d]: [[f64; 2]; 4], [flat_start, flat_end]: [bool; 2]) -> [[f64; 2]; 5] {
    let axis = |k: usize| {
        let (start, end) = (3.0 * (b[k] - a[k]), 3.0 * (d[k] - c[k]));
        let start_bend = end_bend_of([a[k], b[k], c[k]], flat_start);
        let end_bend = end_bend_of([d[k], c[k], b[k]], flat_end);
        [
            a[k] + start / 5.0,
            a[k] + 2.0 * start / 5.0 + start_bend / 20.0,
            d[k] - 2.0 * end / 5.0 + end_bend / 20.0,
            d[k] - end / 5.0,
            d[k],
        ]
    };
    let [x, y] = [axis(0), axis(1)];
    [0, 1, 2, 3, 4].map(|pole| [x[pole], y[pole]])
}

/// The second derivative at the end `near` of a cubic span; a flat end has none.
fn end_bend_of([near, middle, far]: [f64; 3], flat: bool) -> f64 {
    if flat {
        return 0.0;
    }
    6.0 * (near - 2.0 * middle + far)
}

#[cfg(test)]
#[path = "flat_handle_tests.rs"]
mod tests;
