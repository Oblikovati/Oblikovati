// SPDX-License-Identifier: GPL-2.0-only
//! The sectors between two crossing lines on the screen (#4430).

use crate::steps::camera_view::Pixel;

pub type Segment = [Pixel; 2];

/// Two sectors differ by much more than this.
pub const SECTOR_DEGREES: f64 = 0.1;

/// True when `at` is in a sector of `degrees` between the two lines and their extensions.
///
/// # Example
/// `in_sector([[[0., 0.], [1., 0.]], [[0., 0.], [0., 1.]]], 90.0, [3., 3.])` is true.
pub fn in_sector([first, second]: [Segment; 2], degrees: f64, at: Pixel) -> bool {
    let [u, v] = [first, second].map(|[from, to]| from_to(from, to));
    let turn = cross(u, v);
    let between = turn.abs().atan2(u[0] * v[0] + u[1] * v[1]).to_degrees();
    let corner = {
        let along = cross(from_to(first[0], second[0]), v) / turn;
        [first[0][0] + along * u[0], first[0][1] + along * u[1]]
    };
    let arm = from_to(corner, at);
    let is_between = cross(arm, v) / turn * (cross(u, arm) / turn) > 0.0;
    let wanted = if is_between { between } else { 180.0 - between };
    (wanted - degrees).abs() < SECTOR_DEGREES
}

pub fn from_to(from: Pixel, to: Pixel) -> Pixel {
    [to[0] - from[0], to[1] - from[1]]
}

pub fn cross(a: Pixel, b: Pixel) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
