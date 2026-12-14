// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn assert_vec_close(actual: [f64; 3], expected: [f64; 3]) {
    for axis in 0..3 {
        assert!(
            (actual[axis] - expected[axis]).abs() < 1e-12,
            "axis {axis}: got {actual:?}, expected {expected:?}"
        );
    }
}

#[test]
fn transform_sketch_plane_reflection_preserves_reflected_normal() {
    let top = SketchPlane::new(
        [0.0, 0.0, 0.4],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    let mirror = ResolvedBodyMotion::Reflection {
        origin: [0.0, 0.0, 0.2],
        normal: [0.0, 0.0, 1.0],
    };
    let reflected = transform_sketch_plane(top, &mirror).unwrap();
    assert_vec_close(reflected.recipe().origin, [0.0, 0.0, 0.0]);
    assert_vec_close(reflected.normal(), [0.0, 0.0, -1.0]);
}

#[test]
fn transform_sketch_plane_rotation_and_translation_preserve_frame() {
    let plane = SketchPlane::xy();
    let rot = ResolvedBodyMotion::Rotation {
        origin: [0.0; 3],
        direction: [1.0, 0.0, 0.0],
        radians: std::f64::consts::FRAC_PI_2,
    };
    let rotated = transform_sketch_plane(plane, &rot).unwrap();
    assert_vec_close(rotated.normal(), [0.0, -1.0, 0.0]);
    let shifted =
        transform_sketch_plane(rotated, &ResolvedBodyMotion::Translation([1.0, 2.0, 3.0])).unwrap();
    assert_vec_close(shifted.recipe().origin, [1.0, 2.0, 3.0]);
    assert_vec_close(shifted.normal(), [0.0, -1.0, 0.0]);
}
