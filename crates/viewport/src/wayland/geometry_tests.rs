// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Wayland fractional and integer drawable scaling.

use super::*;

#[test]
fn fractional_and_integer_drawable_scales_round_trip_points() {
    assert_eq!(scale_dimension(641, 180), 962);
    assert_eq!(scale_dimension(479, 150), 599);
    assert_eq!(scale_dimension(u32::MAX, u32::MAX), i32::MAX as u32);
    let mut scale = DrawableScale {
        logical: [640, 480],
        integer: 2,
        preferred: None,
        fractional: None,
    };
    assert!((scale.factor() - 2.0).abs() < 1e-6);
    assert_eq!(scale.drawable(), [1280, 960]);
    assert_eq!(scale.to_logical([1280, 960]), [640, 480]);
    assert_eq!(scale.surface_point((100.0, 50.0)), [200, 100]);
    scale.preferred = Some(180);
    assert!((scale.factor() - 1.5).abs() < 1e-6);
    assert_eq!(scale.drawable(), [960, 720]);
    assert_eq!(scale.to_logical([960, 720]), [640, 480]);
}
