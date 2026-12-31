// SPDX-License-Identifier: GPL-2.0-only
//! The tension of an interpolation spline: the curve still goes through its fit points in the same
//! directions, and it is nearer to the straight lines between them (#4430).

use crate::kernel::{
    planar_curve::PlanarSplineDefinition,
    planar_spline::{PlanarSplineSample, evaluate_planar_spline},
};

const CUBIC: f64 = 3.0;
/// The largest tension that a person can set.
const FULL: f64 = 100.0;
/// The part of each derivative that full tension takes away. A curve without a derivative at a fit
/// point has a corner there, and no direction for a relation or an offset.
const LARGEST_CUT: f64 = 0.9;

/// Give the fit spline `spline` this tension, from 0 to 100. `stations` are the parameters of its
/// fit points. Each span becomes one cubic from fit point to fit point, as with handles.
///
/// Example: `tighten(&mut definition, &report.stations, spline.tension())?`.
pub(super) fn tighten(
    spline: &mut PlanarSplineDefinition,
    stations: &[f64],
    tension: u8,
) -> Result<(), String> {
    if tension == 0 || stations.len() < 2 {
        return Ok(());
    }
    let ends = stations
        .iter()
        .map(|at| evaluate_planar_spline(spline, *at, 0.0));
    let ends: Vec<PlanarSplineSample> = ends.collect::<Result<_, _>>()?;
    let last = stations.len() - 1;
    let multiplicity = |knot: usize| if knot == 0 || knot == last { 4 } else { 3 };
    spline.multiplicities = (0..=last).map(multiplicity).collect();
    (spline.knots, spline.degree) = (stations.to_vec(), CUBIC as i32);
    spline.poles = span_poles(stations, &ends, tension);
    Ok(())
}

/// The poles of one cubic for each span, with the shorter derivatives of `tension`.
fn span_poles(stations: &[f64], ends: &[PlanarSplineSample], tension: u8) -> Vec<[f64; 2]> {
    let keep = 1.0 - LARGEST_CUT * f64::from(tension).min(FULL) / FULL;
    let mut poles = vec![ends[0].position];
    for (span, end) in stations.windows(2).zip(ends.windows(2)) {
        let reach = keep * (span[1] - span[0]) / CUBIC;
        let inner = [moved(end[0], reach), moved(end[1], -reach)];
        poles.extend([inner[0], inner[1], end[1].position]);
    }
    poles
}

fn moved(sample: PlanarSplineSample, by: f64) -> [f64; 2] {
    [0, 1].map(|axis| sample.position[axis] + by * sample.tangent[axis])
}

#[cfg(test)]
#[path = "tension_tests.rs"]
mod tests;
