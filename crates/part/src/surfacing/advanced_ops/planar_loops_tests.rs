// SPDX-License-Identifier: GPL-2.0-only
//! Loops that are apart, nested, in parts, and in conflict.

use super::super::set_planar;
use super::*;
use crate::{surfacing::keypoint_curves::keypoint_circle, tolerances::PLANARITY_SEW_TOL};

fn square(center: [f64; 2], half: f64) -> [[f64; 3]; 5] {
    let [x, y] = center;
    let corner = |sx: f64, sy: f64| [x + sx * half, y + sy * half, 1.0];
    [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
        corner(-1.0, -1.0),
    ]
}

fn closed_square(center: [f64; 2], half: f64) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, square(center, half).to_vec(), None).expect("square")
}

fn four_sides(center: [f64; 2], half: f64) -> Vec<NurbsCurve3D> {
    let corners = square(center, half);
    let sides = corners.windows(2);
    sides
        .map(|side| NurbsCurve3D::line(side[0], side[1]))
        .collect()
}

/// The number of loops of each face.
fn loops_of_faces(loops: &[NurbsCurve3D]) -> Vec<usize> {
    let body = set_planar(loops, PLANARITY_SEW_TOL).expect("a planar surface");
    body.faces.iter().map(|face| face.loops.len()).collect()
}

#[test]
fn an_inner_loop_is_a_hole_in_each_order() {
    let (outer, inner) = (closed_square([0.0; 2], 4.0), closed_square([1.0, 0.0], 1.0));
    assert_eq!(loops_of_faces(&[outer.clone(), inner.clone()]), [2]);
    assert_eq!(loops_of_faces(&[inner, outer]), [2]);
}

#[test]
fn an_island_and_a_loop_beside_are_faces() {
    let nested = [8.0, 5.0, 2.0].map(|half| closed_square([0.0; 2], half));
    assert_eq!(loops_of_faces(&nested), [2, 1]);
    let beside = [0.0, 20.0].map(|x| closed_square([x, 0.0], 3.0));
    assert_eq!(loops_of_faces(&beside), [1, 1]);
}

#[test]
fn loops_that_cross_or_touch_are_refused() {
    let wide = NurbsCurve3D::from_cvs(
        1,
        [
            [-9.0, -1.0],
            [9.0, -1.0],
            [9.0, 1.0],
            [-9.0, 1.0],
            [-9.0, -1.0],
        ]
        .map(|[x, y]| [x, y, 1.0])
        .to_vec(),
        None,
    );
    let wide = wide.expect("wide loop");
    let square = closed_square([0.0; 2], 4.0);
    for other in [wide, closed_square([3.0, 3.0], 4.0), square.clone()] {
        let refused = set_planar(&[square.clone(), other], PLANARITY_SEW_TOL);
        assert!(refused.unwrap_err().contains("touch or cross"));
    }
}

#[test]
fn a_loop_in_a_different_plane_is_refused() {
    let raised = keypoint_circle([0.0, 0.0, 1.5], [0.0, 0.0, 1.0], 1.0).expect("circle");
    let refused = set_planar(&[closed_square([0.0; 2], 4.0), raised], PLANARITY_SEW_TOL);
    assert!(refused.unwrap_err().contains("out-of-plane"));
}

#[test]
fn separate_sides_make_their_loops_and_an_open_side_makes_none() {
    let mut curves = four_sides([0.0; 2], 4.0);
    curves.swap(1, 2);
    curves.extend(four_sides([0.0; 2], 1.0));
    let loops = closed_loops(&curves).expect("two loops");
    assert_eq!(loops.len(), 2);
    assert_eq!(loops_of_faces(&loops), [2]);
    curves.pop();
    assert!(closed_loops(&curves).is_none());
}

#[test]
fn the_corners_of_a_joined_loop_stay() {
    let arc = NurbsCurve3D::from_cvs(
        2,
        vec![[-4.0, 4.0, 1.0], [0.0, 9.0, 1.0], [4.0, 4.0, 1.0]],
        None,
    );
    let mut curves = four_sides([0.0; 2], 4.0);
    curves[2] = arc.expect("arc");
    let joined = closed_loops(&curves).expect("one loop");
    let body = set_planar(&joined, PLANARITY_SEW_TOL).expect("a planar surface");
    let boundary = body.faces[0].loops[0].uses.iter();
    let poles = boundary.flat_map(|side| &side.pcurve.as_ref().expect("pcurve").poles);
    let surface = body.faces[0].surface.bspline.as_ref().expect("plane");
    let plane =
        crate::surfacing::primary_surfaces::NurbsSurfacePatch::from_bspline_surface_model(surface);
    let plane = plane.expect("patch");
    let places: Vec<_> = poles.map(|at| plane.eval(at.x, at.y)).collect();
    for corner in &square([0.0; 2], 4.0)[..4] {
        let gap = places.iter().map(|at| vec3::dist(*at, *corner));
        let gap = gap.fold(f64::INFINITY, f64::min);
        assert!(
            gap < PLANARITY_SEW_TOL,
            "{gap} cm from the corner {corner:?}"
        );
    }
}
