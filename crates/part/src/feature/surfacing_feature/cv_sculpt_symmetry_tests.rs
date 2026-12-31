// SPDX-License-Identifier: GPL-2.0-only
//! The mirrored half of a control-vertex sculpt (#4405).
use super::*;

/// A flat net of 4 x 2 vertices at X = -3, -1, 1, and 3 cm.
fn net() -> NurbsSurfacePatch {
    let row = |x: f64| vec![[x, 0.0, 0.0], [x, 2.0, 0.0]];
    let grid = [-3.0, -1.0, 1.0, 3.0].map(row).to_vec();
    let u_knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 1, u_knots, vec![0.0, 0.0, 1.0, 1.0], grid, None).unwrap()
}

fn across_x(x: f64) -> SymmetryPlane {
    SymmetryPlane::new([x, 0.0, 0.0], [1.0, 0.0, 0.0]).unwrap()
}

fn moved(place: VertexPlace, by: [f64; 3]) -> MovedVertex {
    let weight = Some(2.0);
    MovedVertex { place, by, weight }
}

#[test]
fn the_other_half_gets_the_mirrored_move() {
    let one = moved((3, 1), [0.5, 0.25, 1.0]);
    let both = with_mirrored_half(&net(), &across_x(0.0), one.place, &[one]).unwrap();
    assert_eq!(both, [one, moved((0, 1), [-0.5, 0.25, 1.0])]);
}

#[test]
fn a_follower_in_the_other_half_has_its_move_from_the_mirror() {
    let near = moved((1, 0), [0.0, 0.0, 1.0]);
    let far = moved((2, 0), [0.0, 0.0, 0.25]);
    let both = with_mirrored_half(&net(), &across_x(0.0), near.place, &[near, far]).unwrap();
    assert_eq!(both, [near, moved((2, 0), [0.0, 0.0, 1.0])]);
}

#[test]
fn a_vertex_on_the_plane_stays_on_it() {
    let one = moved((2, 0), [0.5, 0.0, 1.0]);
    let both = with_mirrored_half(&net(), &across_x(1.0), one.place, &[one]).unwrap();
    assert_eq!(both, [moved((2, 0), [0.0, 0.0, 1.0])]);
}

#[test]
fn a_net_without_a_mirrored_vertex_is_refused() {
    let one = moved((3, 0), [0.0, 0.0, 1.0]);
    let cause = with_mirrored_half(&net(), &across_x(0.5), one.place, &[one]).unwrap_err();
    assert!(
        cause.to_string().contains("symmetric to the plane"),
        "{cause}"
    );
}
