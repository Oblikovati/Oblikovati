// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// Regression for #4405: a step along X moved a CV of a skewed patch in another direction.
#[test]
fn a_world_step_comes_back_from_skew_axes() {
    let axes = [[1.0, 0.0, 0.0], [0.6, 0.8, 0.0], [0.0, 0.0, 1.0]];
    for world in [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.3, -0.4, 0.5]] {
        let parts = along_skew_axes(world, axes);
        let steps = axes.iter().zip(parts);
        let steps = steps.map(|(axis, part)| vec3::scale(*axis, part));
        let back = steps.fold([0.0; 3], vec3::add);
        assert!(vec3::dist(back, world) < 1e-12, "{world:?}: got {back:?}");
    }
}

#[test]
fn a_right_angle_keeps_the_projections() {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert_eq!(along_skew_axes([0.1, -0.2, 0.3], axes), [0.1, -0.2, 0.3]);
}
