// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeVertex,
};

#[test]
fn circular_arc_uses_analytic_center_not_bounds_center() {
    let center = Point3::new(5., 7., 0.);
    let axes = Axis2::new(center, Direction3::new(0., 0., 1.).unwrap()).unwrap();
    let circle = Circle3::new(axes, 2.).unwrap();
    let edge: Shape = BRepBuilderAPIMakeEdge::from_circ_points(
        circle,
        Point3::new(7., 7., 0.),
        Point3::new(5., 9., 0.),
    )
    .unwrap()
    .edge()
    .unwrap()
    .into();
    assert_eq!(analytic_frame_origin(&edge, 2).unwrap(), [5., 7., 0.]);
}
#[test]
fn vertex_is_exact_and_non_circular_edges_are_rejected() {
    let vertex: Shape = BRepBuilderAPIMakeVertex::new(Point3::new(3., 4., 5.))
        .unwrap()
        .vertex()
        .unwrap()
        .into();
    assert_eq!(analytic_frame_origin(&vertex, 3).unwrap(), [3., 4., 5.]);
    let edge: Shape =
        BRepBuilderAPIMakeEdge::from_points(Point3::new(0., 0., 0.), Point3::new(1., 0., 0.))
            .unwrap()
            .edge()
            .unwrap()
            .into();
    assert!(analytic_frame_origin(&edge, 2).is_err());
}
