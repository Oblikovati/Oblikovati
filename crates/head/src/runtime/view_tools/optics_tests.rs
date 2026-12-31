// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_scale_has_limits_and_one_number_is_the_vertical_one() {
    assert_eq!(read_scales(&[5.0]), Ok([1.0, 5.0]));
    assert_eq!(read_scales(&[0.001, 500.0]), Ok(SCALES));
    assert!(read_scales(&[1.0, 0.0]).is_err());
    assert!(read_scales(&[1.0, 2.0, 3.0]).is_err());
}

#[test]
fn the_planes_keep_their_order() {
    assert_eq!(valid_planes([0.0, 30.0]), [LEAST_NEAR, 30.0]);
    assert_eq!(valid_planes([5.0, 6.0]), [5.0, 50.0]);
}

#[test]
fn only_an_orthographic_picture_has_two_scales() {
    let optics = ViewOptics {
        scales: Some([2.0, 5.0]),
        planes: Some([1.0, 30.0]),
        ..ViewOptics::default()
    };
    let camera = ViewportCamera::default();
    let shown = optics.dress(camera);
    assert_eq!((shown.scale, shown.stretch), (camera.scale / 2.0, 2.5));
    assert_eq!((shown.near, shown.far), (1.0, 30.0));
    let perspective = ViewportCamera {
        perspective: true,
        ..camera
    };
    assert_eq!(optics.dress(perspective).stretch, 1.0);
}
