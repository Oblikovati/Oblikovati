// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::vec3::norm;

#[test]
fn the_strips_of_a_hatch_fill_one_part_of_each_step() {
    let triangle = [[0.0; 3], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
    let strips = hatch_strips(&triangle, 0.5);
    assert!(!strips.is_empty());
    for at in strips.iter().flatten() {
        let steps = (at[0] + at[1]) / 0.5;
        assert!(
            steps - (steps + 1e-9).floor() <= HATCH_PART + 1e-9,
            "{at:?}"
        );
    }
    let area = |[a, b, c]: &[Vec3; 3]| 0.5 * norm(cross(sub(*b, *a), sub(*c, *a)));
    // The area below the line x + y = s is s^2 / 2.
    let below = |steps: f64| 0.125 * steps * steps;
    let expected: f64 = (0..4)
        .map(f64::from)
        .map(|it| below(it + HATCH_PART) - below(it))
        .sum();
    let all: f64 = strips.iter().map(area).sum();
    assert!((all - expected).abs() < 1e-9, "{all} is not {expected}");
}
