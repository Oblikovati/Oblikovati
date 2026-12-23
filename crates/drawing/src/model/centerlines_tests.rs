// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn the_curve_count_includes_the_strokes_past_the_bounds() {
    let bounds = drawing_view_bounds([[50., 20.], [10., 40.], [f64::NAN, 90.]]).unwrap();
    assert_eq!(bounds, [[10., 20.], [50., 40.]]);
    let axes = DrawingCenterlines::from_view_bounds(bounds);
    assert_eq!(axes.curve_count(), 8);
}
