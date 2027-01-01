// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const X: Place = [1.0, 0.0, 0.0];
const Y: Place = [0.0, 1.0, 0.0];
const DOWN: Place = [0.0, 0.0, -1.0];

#[test]
fn a_slice_contains_the_line_and_the_view() {
    let line = [[1.0, 1.0, 0.0], [1.0, 3.0, 0.0]];
    assert_eq!(of_slice(line, X, DOWN), Some([line[0], Y, DOWN]));
    let point = [line[0]; 2];
    assert_eq!(of_slice(point, X, DOWN), Some([line[0], X, DOWN]));
    assert_eq!(of_slice([[0.0; 3], DOWN], X, DOWN), None);
}

#[test]
fn three_points_on_a_line_have_no_plane() {
    let at = |x: f64| [x, 0.0, 0.0];
    assert_eq!(of_three_points([at(0.0), at(1.0), at(2.0)]), None);
    assert_eq!(of_three_points([at(1.0), at(1.0), Y]), None);
    let found = of_three_points([[0.0; 3], at(2.0), [5.0, 3.0, 0.0]]);
    assert_eq!(found, Some([[0.0; 3], X, Y]));
}

#[test]
fn a_surface_gives_its_tangent_plane() {
    let found = of_surface([2.0; 3], [0.0, 0.0, 3.0], [2.0, 0.0, 1.0]);
    assert_eq!(found, Some([[2.0; 3], X, Y]));
    assert_eq!(of_surface([2.0; 3], [0.0; 3], X), None);
}

#[test]
fn a_curve_gives_its_plane_only_when_it_has_one() {
    let arch = [[0.0; 3], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]];
    assert_eq!(of_curve(&arch, &arch), Ok([[0.0; 3], X, Y]));
    let twisted = [arch[0], arch[1], [1.5, 0.5, 0.2], arch[2]];
    assert_eq!(of_curve(&arch, &twisted), Err(NOT_PLANAR.into()));
    let line = [[0.0; 3], X];
    assert_eq!(of_curve(&line, &line), Err(STRAIGHT.into()));
}
