// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn the_smooth_surface_goes_through_the_points() {
    let points = [0.0, 3.0, -1.0, 4.0, 2.0].map(|height| [height, 1.0, -height]);
    let mut cage = points;
    go_through_points(&mut cage);
    assert_eq!((cage[0], cage[4]), (points[0], points[4]));
    for (three, point) in cage.windows(3).zip(&points[1..]) {
        for axis in 0..3 {
            let smooth = (three[0][axis] + 4.0 * three[1][axis] + three[2][axis]) / 6.0;
            assert!((smooth - point[axis]).abs() < 1e-12, "{three:?} {point:?}");
        }
    }
}

#[test]
fn a_line_with_two_or_three_points_has_a_cage() {
    let mut two = [[0.0; 3], [1.0; 3]];
    go_through_points(&mut two);
    assert_eq!(two, [[0.0; 3], [1.0; 3]]);
    let mut three = [[0.0; 3], [2.0; 3], [1.0; 3]];
    go_through_points(&mut three);
    assert_eq!(three[1], [2.75; 3]);
}
