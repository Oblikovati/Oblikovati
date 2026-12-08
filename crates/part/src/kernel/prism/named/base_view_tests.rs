// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn sheet_rotation_uses_ccw_degrees_and_reduces_large_angles() {
    assert_eq!(sheet_rotation(-90.).unwrap(), [-1., 0.]);
    assert_eq!(sheet_rotation(720.).unwrap(), [0., 1.]);
    let [sin, cos] = sheet_rotation(390.).unwrap();
    assert!((sin - 0.5).abs() < 1e-14);
    assert!((cos - 3_f64.sqrt() / 2.).abs() < 1e-14);
    assert!(
        sheet_rotation(f64::MAX)
            .unwrap()
            .iter()
            .all(|value| value.is_finite())
    );
    assert!(sheet_rotation(f64::NAN).is_err());
}

#[test]
fn standard_frames_follow_go_screen_right_and_up_axes() {
    let cases = [
        (BASE_VIEW_FRONT, [0., 1., 0.], [-1., 0., 0.]),
        (BASE_VIEW_BACK, [0., -1., 0.], [1., 0., 0.]),
        (BASE_VIEW_TOP, [0., 0., -1.], [-1., 0., 0.]),
        (BASE_VIEW_BOTTOM, [0., 0., 1.], [1., 0., 0.]),
        (BASE_VIEW_RIGHT, [-1., 0., 0.], [0., -1., 0.]),
        (BASE_VIEW_LEFT, [1., 0., 0.], [0., 1., 0.]),
        (BASE_VIEW_ISO, [-1., 1., -1.], [-1., -1., 0.]),
    ];
    for (orientation, normal, right) in cases {
        let frame = standard_frame(orientation, [1., 2., 3.]).unwrap();
        assert_eq!(
            (frame.normal, frame.x_direction, frame.origin),
            (normal.map(|value| -value), right, [1., 2., 3.])
        );
    }
    assert!(standard_frame(BaseViewOrientation(255), [0.; 3]).is_err());
}
