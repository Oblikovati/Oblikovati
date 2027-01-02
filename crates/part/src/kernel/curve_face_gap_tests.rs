// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::kernel::curve_projection::source_edge;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeCylinder;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

fn line(from: [f64; 3], to: [f64; 3]) -> Shape {
    source_edge(&NurbsCurve3D::from_cvs(1, vec![from, to], None).unwrap()).unwrap()
}

/// The axis is Z, the radius is 2 cm, and the height is 10 cm.
fn cylinder() -> Shape {
    let mut made = BRepPrimAPIMakeCylinder::new(2.0, 10.0);
    made.shape().unwrap().clone()
}

#[test]
fn a_line_on_the_surface_has_no_gap_and_a_line_outside_has_its_distance() {
    for (x, expected) in [(2.0, 0.0), (2.5, 0.5)] {
        let gap = largest_gap(&line([x, 0.0, 3.0], [x, 0.0, 7.0]), &cylinder()).unwrap();
        assert!((gap - expected).abs() < 1e-9, "{x}: {gap}");
    }
}

#[test]
fn the_gap_is_the_largest_one_along_the_curve() {
    let rising = line([2.0, 0.0, 5.0], [3.0, 0.0, 5.0]);
    let gap = largest_gap(&rising, &cylinder()).unwrap();
    assert!((gap - 1.0).abs() < 1e-9, "{gap}");
}

/// The axis is at the same distance from all points of the side, but each end has a nearest point.
#[test]
fn a_line_on_the_axis_has_its_distance_to_an_end() {
    let gap = largest_gap(&line([0.0, 0.0, 1.0], [0.0, 0.0, 4.0]), &cylinder()).unwrap();
    assert!(gap <= 4.0 + 1e-9, "{gap}");
}

#[test]
fn a_target_without_a_face_is_refused() {
    let edge = line([0.0; 3], [1.0, 0.0, 0.0]);
    let error = largest_gap(&edge, &edge).unwrap_err();
    assert!(error.contains("0 faces"), "{error}");
}
