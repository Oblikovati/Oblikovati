// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn dash_dot_strokes_exceed_the_bounds_and_keep_their_phase_when_clipped() {
    let bounds = drawing_view_bounds([[50., 20.], [10., 40.], [f64::NAN, 90.]]).unwrap();
    let axes = DrawingCenterlines::from_view_bounds(bounds);
    let segments = axes.visible_segments([100., 100.], 0.25);
    assert_eq!(axes.curve_count(), 8);
    assert_eq!(segments.len(), 8);
    assert_eq!(segments[0], [[6., 30.], [18., 30.]]);
    assert_eq!(segments[1], [[20., 30.], [22., 30.]]);
    assert_eq!(segments[4], [[42., 30.], [54., 30.]]);
    assert_eq!(segments[5], [[30., 16.], [30., 28.]]);
    let cropped = axes.visible_segments([21., 60.], 0.25);
    assert_eq!(cropped, [segments[0], [[20., 30.], [21., 30.]]]);
}
