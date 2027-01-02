// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{kernel::curve_projection::source_edge, surfacing::NurbsCurve3D};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::geom::{GeomPlane, GeomSurface};
use martensite_tkmath::gp::{Axis2, Axis3, Circle3, Direction3, Point3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace};
use std::f64::consts::PI;

const NEAR: f64 = 1e-9;

fn up() -> Axis2 {
    let z = Direction3::new(0.0, 0.0, 1.0).unwrap();
    Axis2::new(Point3::new(0.0, 0.0, 0.0), z).unwrap()
}

/// The first half of a circle with the radius 2.
fn half_circle() -> Shape {
    let circle = Circle3::new(up(), 2.0).unwrap();
    let edge = BRepBuilderAPIMakeEdge::from_circ_params(circle, 0.0, PI);
    edge.unwrap().edge().unwrap().into()
}

/// The plane z = 0 from (0, 0) to (4, 2).
fn rectangle() -> Shape {
    let z = Direction3::new(0.0, 0.0, 1.0).unwrap();
    let x = Direction3::new(1.0, 0.0, 0.0).unwrap();
    let axes = Axis3::new(Point3::new(0.0, 0.0, 0.0), z, x).unwrap();
    let plane: Handle<dyn GeomSurface> = Handle::new(GeomPlane::new(axes)).cast();
    let bounds = (0.0, 4.0, 0.0, 2.0);
    let face = BRepBuilderAPIMakeFace::from_surface_bounds(&plane, bounds, 1e-6);
    face.unwrap().face().unwrap().into()
}

fn assert_at(found: Vec3, wanted: Vec3) {
    assert!(norm(sub(found, wanted)) < NEAR, "{found:?} {wanted:?}");
}

#[test]
fn a_curve_gives_its_place_and_its_three_directions() {
    let place = place_on_edge(&half_circle(), PI / 2.0).unwrap();
    assert_at(place.position, [0.0, 2.0, 0.0]);
    let Some(PlaceFrame::Curve {
        tangent,
        normal,
        binormal,
    }) = place.frame
    else {
        panic!("{place:?}");
    };
    assert_at(tangent, [-1.0, 0.0, 0.0]);
    assert_at(normal, [0.0, -1.0, 0.0]);
    assert_at(binormal, [0.0, 0.0, 1.0]);
    assert!(!place.is_out_of_range && !place.is_outside_trim);
}

#[test]
fn a_straight_curve_has_a_normal_that_is_square_to_it() {
    let line = source_edge(&NurbsCurve3D::line([0.0; 3], [3.0, 0.0, 4.0])).unwrap();
    let place = place_on_edge(&line, 0.5).unwrap();
    assert_at(place.position, [1.5, 0.0, 2.0]);
    let Some(PlaceFrame::Curve {
        tangent, normal, ..
    }) = place.frame
    else {
        panic!("{place:?}");
    };
    assert_at(tangent, [0.6, 0.0, 0.8]);
    assert!(dot(tangent, normal).abs() < NEAR && (norm(normal) - 1.0).abs() < NEAR);
}

#[test]
fn a_parameter_past_the_end_goes_to_the_end_and_tells_it() {
    let place = place_on_edge(&half_circle(), 4.0).unwrap();
    assert_at(place.position, [-2.0, 0.0, 0.0]);
    assert!(place.is_out_of_range && !place.is_outside_trim);
}

/// A trim keeps the curve, thus the point stays where the curve was.
#[test]
fn a_parameter_in_a_removed_part_of_a_curve_keeps_its_place() {
    let curve = NurbsCurve3D::line([0.0; 3], [8.0, 0.0, 0.0]);
    let whole = source_edge(&curve).unwrap();
    let (curve, ..) = BRepTool::curve(&topods::edge(&whole).unwrap()).unwrap();
    let part = BRepBuilderAPIMakeEdge::from_curve_params(&curve, 0.0, 0.5).unwrap();
    let part: Shape = part.edge().unwrap().into();
    let place = place_on_edge(&part, 0.75).unwrap();
    assert_at(place.position, [6.0, 0.0, 0.0]);
    assert!(place.is_outside_trim && !place.is_out_of_range);
}

#[test]
fn a_surface_gives_its_place_and_its_three_directions() {
    let face = rectangle();
    let place = place_on_face(&face, [1.0, 0.5]).unwrap();
    assert_at(place.position, [1.0, 0.5, 0.0]);
    let Some(PlaceFrame::Surface {
        tangent_u,
        tangent_v,
        normal,
    }) = place.frame
    else {
        panic!("{place:?}");
    };
    assert_at(tangent_u, [1.0, 0.0, 0.0]);
    assert_at(tangent_v, [0.0, 1.0, 0.0]);
    assert_at(normal, [0.0, 0.0, 1.0]);
    let removed = place_on_face(&face, [5.0, 0.5]).unwrap();
    assert_at(removed.position, [5.0, 0.5, 0.0]);
    assert!(removed.is_outside_trim && !removed.is_out_of_range);
}

#[test]
fn the_nearest_parameters_are_on_the_edge_and_inside_the_face() {
    let parameter = parameter_near(&half_circle(), [0.0, 5.0, 1.0]).unwrap();
    assert!((parameter - PI / 2.0).abs() < 1e-7, "{parameter}");
    let [u, v] = parameters_near(&rectangle(), [9.0, 1.0, 3.0]).unwrap();
    assert!((u - 4.0).abs() < 1e-7 && (v - 1.0).abs() < 1e-7, "{u} {v}");
}
