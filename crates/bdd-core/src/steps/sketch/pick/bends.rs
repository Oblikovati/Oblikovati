// SPDX-License-Identifier: GPL-2.0-only
//! The splines and the equation curves of the sketch as rows of near places, so that a click on a
//! free place is not on one of them (#4430).

use crate::steps::sketch::splines_ellipse_group::spline_math::{Place, curve_samples};

/// The places on one curve, or between two fit points.
const SAMPLES: usize = 24;

/// Places along the curve of the wire kind `kind` with the points `points`, in the unit of the
/// points. Another kind has none. The contract gives only the two ends of an equation curve, thus
/// its row is the straight line between them.
///
/// # Example
/// `places_along("equationCurve", &[[0.0; 2], [2.0, 2.0]])` starts at the first end.
pub fn places_along(kind: &str, points: &[Place]) -> Vec<Place> {
    match (kind, points) {
        (_, [] | [_]) => Vec::new(),
        ("controlSpline" | "equationCurve", _) => curve_samples(points, SAMPLES),
        ("spline", _) => through(points),
        _ => Vec::new(),
    }
}

/// A smooth curve through the fit points. The application can use a different fit, but the
/// difference is much smaller than the space around a free place.
fn through(points: &[Place]) -> Vec<Place> {
    let last = points.len() - 1;
    let legs = 0..last;
    let place = |leg: usize, step: usize| {
        let near = [leg.saturating_sub(1), leg, leg + 1, (leg + 2).min(last)];
        fit_at(near.map(|at| points[at]), step as f64 / SAMPLES as f64)
    };
    let inner = legs.flat_map(|leg| (0..SAMPLES).map(move |step| place(leg, step)));
    inner.chain([points[last]]).collect()
}

/// The Catmull-Rom curve between the second and the third of four places.
fn fit_at([before, from, to, after]: [Place; 4], part: f64) -> Place {
    [0, 1].map(|axis| {
        let [p, q, r, s] = [before[axis], from[axis], to[axis], after[axis]];
        let square = 2.0 * p - 5.0 * q + 4.0 * r - s;
        let cube = 3.0 * (q - r) + s - p;
        q + 0.5 * part * (r - p + part * (square + part * cube))
    })
}

#[cfg(test)]
mod tests {
    use super::{Place, SAMPLES, places_along};

    const BOW: [Place; 3] = [[0.0, 0.0], [2.0, 2.0], [4.0, 0.0]];

    #[test]
    fn an_equation_curve_has_places_between_its_ends() {
        let found = places_along("equationCurve", &[[0.0; 2], [2.0, 2.0]]);
        assert_eq!(found.len(), SAMPLES);
        assert!(found.iter().all(|[x, y]| (x - y).abs() < 1.0e-9));
        assert_eq!(found[SAMPLES - 1], [2.0, 2.0]);
    }

    #[test]
    fn a_fitted_spline_goes_through_each_fit_point() {
        let found = places_along("spline", &BOW);
        for (number, point) in BOW.iter().enumerate() {
            assert_eq!(found[number * SAMPLES], *point);
        }
        let bowed = found[SAMPLES / 2];
        assert!(bowed[1] > bowed[0], "expected above the chord: {bowed:?}");
    }

    #[test]
    fn a_control_spline_stays_below_its_middle_vertex() {
        let found = places_along("controlSpline", &BOW);
        let top = found.iter().map(|at| at[1]).fold(0.0, f64::max);
        assert!((0.9..1.1).contains(&top), "{top}");
    }

    #[test]
    fn a_line_and_one_point_have_no_row() {
        assert!(places_along("line", &BOW).is_empty());
        assert!(places_along("spline", &BOW[..1]).is_empty());
    }
}
