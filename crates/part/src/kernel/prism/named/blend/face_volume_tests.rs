// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::{topexp, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Axis2;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeCone;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

const HEIGHT: f64 = 2.0;

/// A cone of the taper that a sweep of 5 degrees along `along` gives.
fn cone(base: Point3, along: [f64; 3], radius: f64) -> Shape {
    let along = Direction3::new(along[0], along[1], along[2]).unwrap();
    let axes = Axis2::new(base, along).unwrap();
    let end = radius + HEIGHT * 5.0_f64.to_radians().tan();
    let mut cone = BRepPrimAPIMakeCone::with_axes(axes, radius, end, HEIGHT).unwrap();
    cone.shape().unwrap().clone()
}

fn faces(body: &Shape) -> Vec<Shape> {
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(body, ShapeEnum::Face, &mut faces).unwrap();
    (1..=faces.extent())
        .map(|index| faces.find_key(index).unwrap().clone())
        .collect()
}

#[test]
fn the_faces_of_a_cone_give_its_volume_and_center() {
    let body = cone(Point3::new(3.0, -2.0, 0.5), [0.0, 0.0, 1.0], 1.0);
    let reference = FaceVolumeReference::outside(&body, "cone").unwrap();
    let mut sum = GProps::with_location(Point3::new(0.0, 0.0, 0.0));
    for face in faces(&body) {
        sum.add(&reference.properties(&face).unwrap(), 1.0).unwrap();
    }
    let end = 1.0 + HEIGHT * 5.0_f64.to_radians().tan();
    let squares = 1.0 + end + end * end;
    let volume = std::f64::consts::PI * HEIGHT / 3.0 * squares;
    let middle = HEIGHT * (1.0 + 2.0 * end + 3.0 * end * end) / (4.0 * squares);
    assert!((sum.mass() - volume).abs() < 1.0e-9, "{}", sum.mass()); // tol:approx
    let center = sum.centre_of_mass();
    let expected = Point3::new(3.0, -2.0, 0.5 + middle);
    assert!(center.distance(&expected) < 1.0e-9, "{center:?}"); // tol:approx
}

/// A wall like this one needed 2 to 6 s, because its first moments about its middle cancel
/// (#4432). Outside the bounds of the body they have one sign in each direction.
#[test]
fn the_point_of_the_first_moments_is_outside_the_body() {
    let body = cone(Point3::new(-1.3, 0.7, 0.2), [0.0, 1.0, 0.0], 0.5);
    let reference = FaceVolumeReference::outside(&body, "cone").unwrap();
    let regions = faces(&body);
    let regions = regions
        .iter()
        .map(|face| reference.properties(face).unwrap());
    // The two caps are vertical, thus only the wall has a volume above the plane.
    let walls: Vec<_> = regions.filter(|props| props.mass() != 0.0).collect();
    assert_eq!(walls.len(), 1);
    for props in walls {
        assert_eq!(props.loc, reference.outside);
        let arm = props.g;
        assert!(arm.x() > 1.0 && arm.y() > 1.0 && arm.z() > 1.0, "{arm:?}");
    }
}

#[test]
fn a_body_without_bounds_is_refused() {
    let refused = FaceVolumeReference::outside(&Shape::default(), "empty");
    assert!(refused.err().unwrap().contains("empty"));
}
