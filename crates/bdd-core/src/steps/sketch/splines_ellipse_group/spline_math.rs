// SPDX-License-Identifier: GPL-2.0-only
//! Places on a planar control-vertex spline, from its vertices (#4430).

pub type Place = [f64; 2];

/// The largest degree that the application gives to a control-vertex spline.
pub const CUBIC: usize = 3;

/// The place at `part` (0 to 1) of an open spline with the control vertices `vertices`: a clamped
/// uniform B-spline, as the application draws it.
///
/// # Example
/// `curve_at(&[[0.0; 2], [2.0, 0.0]], 0.5) == [1.0, 0.0]`
pub fn curve_at(vertices: &[Place], part: f64) -> Place {
    assert!(!vertices.is_empty(), "spline: expected control vertices");
    let degree = CUBIC.min(vertices.len() - 1);
    let spans = vertices.len() - degree;
    let at = part.clamp(0.0, 1.0) * spans as f64;
    let span = (at as usize).min(spans - 1);
    let mut near: Vec<Place> = vertices[span..=span + degree].to_vec();
    for round in 1..=degree {
        for index in (round..=degree).rev() {
            let [low, high] = [span + index, span + index + degree + 1 - round]
                .map(|knot| knot_at(knot, degree, spans));
            near[index] = between(near[index - 1], near[index], (at - low) / (high - low));
        }
    }
    near[degree]
}

/// The knot `number`: the first and the last one are there `degree + 1` times.
pub fn knot_at(number: usize, degree: usize, spans: usize) -> f64 {
    number.saturating_sub(degree).min(spans) as f64
}

pub fn between(from: Place, to: Place, part: f64) -> Place {
    [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
}

/// `count` places from one end of the spline to the other.
///
/// # Example
/// `curve_samples(&vertices, 100)`
pub fn curve_samples(vertices: &[Place], count: usize) -> Vec<Place> {
    let last = count.saturating_sub(1).max(1) as f64;
    let parts = (0..count).map(|index| index as f64 / last);
    parts.map(|part| curve_at(vertices, part)).collect()
}

#[cfg(test)]
mod tests {
    use super::{Place, curve_at, curve_samples};

    const FOUR: [Place; 4] = [[0.0, 0.0], [1.0, 2.0], [3.0, 2.0], [4.0, 0.0]];

    fn is_near(found: Place, wanted: Place) {
        let gap = (found[0] - wanted[0]).hypot(found[1] - wanted[1]);
        assert!(gap < 1.0e-9, "expected {wanted:?}, got {found:?}");
    }

    #[test]
    fn four_vertices_give_a_cubic_bezier_curve() {
        is_near(curve_at(&FOUR, 0.5), [2.0, 1.5]);
        is_near(curve_at(&FOUR, 0.25), [0.90625, 1.125]);
    }

    #[test]
    fn a_curve_starts_and_ends_at_its_end_vertices() {
        let five = [FOUR[0], FOUR[1], FOUR[2], FOUR[3], [6.0, 1.0]];
        is_near(curve_at(&five, 0.0), five[0]);
        is_near(curve_at(&five, 1.0), five[4]);
        // The middle knot of two spans: a quarter of each neighbor and a half of the vertex.
        is_near(curve_at(&five, 0.5), [2.75, 1.5]);
    }

    #[test]
    fn samples_have_both_ends() {
        let samples = curve_samples(&FOUR, 11);
        assert_eq!(samples.len(), 11);
        is_near(samples[0], FOUR[0]);
        is_near(samples[10], FOUR[3]);
    }
}
