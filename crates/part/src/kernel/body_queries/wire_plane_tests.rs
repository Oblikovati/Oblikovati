// SPDX-License-Identifier: GPL-2.0-only
//! The normal of the plane through the corners of a wire.
use super::wire_plane::first_noncollinear_normal;

#[test]
fn corners_on_one_line_have_no_plane() {
    let line = [[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
    assert_eq!(first_noncollinear_normal(&line), None);
    let corner = [[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 0.0]];
    assert_eq!(first_noncollinear_normal(&corner), Some([0.0, 0.0, 1.0]));
}
