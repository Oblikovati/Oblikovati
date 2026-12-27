// SPDX-License-Identifier: GPL-2.0-only
//! Envelopes and voids of Simplify, on shapes from the kernel (#4433).
use crate::{
    feature::simplify::SimplifyEnvelopeType,
    kernel::{
        envelope::{envelope_box, envelope_solid},
        prism::named::assembly_projection::transform_shape_mat4,
        shape_voids::{fill_voids, is_hidden_in},
    },
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPICut;
use martensite_tkbrep::topods::Shape;
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::Point3;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
use martensite_tktopalgo::brep_gprop::BRepGProp;

fn cube(low: f64, high: f64) -> Shape {
    let corner = |at: f64| Point3::new(at, at, at);
    let mut maker = BRepPrimAPIMakeBox::from_points(corner(low), corner(high)).unwrap();
    maker.solid().unwrap().into()
}

fn volume(shape: &Shape) -> f64 {
    let mut found = GProps::default();
    BRepGProp::volume_properties(shape, &mut found, true, false, false).unwrap();
    found.mass()
}

/// A cube of 4 cm with an empty cube of 2 cm in it.
fn hollow_cube() -> Shape {
    let cut = BRepAlgoAPICut::from_shapes(&cube(0.0, 4.0), &cube(1.0, 3.0)).unwrap();
    cut.shape().to_shape()
}

fn assert_near(found: f64, expected: f64) {
    assert!((found - expected).abs() < 1e-5, "{found} != {expected}");
}

#[test]
fn a_filled_solid_has_no_void() {
    assert_near(volume(&hollow_cube()), 56.0);
    assert_near(volume(&fill_voids(&hollow_cube()).unwrap()), 64.0);
    assert_near(volume(&fill_voids(&cube(0.0, 2.0)).unwrap()), 8.0);
}

#[test]
fn a_part_in_a_void_is_hidden_and_a_part_through_the_wall_is_not() {
    let case = hollow_cube();
    assert!(is_hidden_in(&cube(1.5, 2.5), &case).unwrap());
    assert!(!is_hidden_in(&cube(3.5, 5.0), &case).unwrap());
    assert!(!is_hidden_in(&cube(6.0, 7.0), &case).unwrap());
    assert!(!is_hidden_in(&case, &case).unwrap());
}

/// The cube turned 45 degrees about Z needs a larger orthogonal box, but the same oriented box.
#[test]
fn the_oriented_envelope_follows_a_turned_part() {
    let (sin, cos) = std::f64::consts::FRAC_PI_4.sin_cos();
    let turn = [
        cos, -sin, 0.0, 5.0, sin, cos, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let turned = transform_shape_mat4(&cube(0.0, 2.0), &turn).unwrap();
    let sizes = |kind| envelope_box(&[&turned], kind).unwrap().sizes;
    let orthogonal: f64 = sizes(SimplifyEnvelopeType::OrthogonalBoundingBox)
        .iter()
        .product();
    let oriented = SimplifyEnvelopeType::OrientedMinimumBoundingBox;
    assert_near(orthogonal, 16.0);
    assert_near(sizes(oriented).iter().product(), 8.0);
    let solid = envelope_solid(&[&turned], oriented).unwrap();
    assert_near(volume(&solid), 8.0);
}

#[test]
fn one_envelope_goes_around_all_parts() {
    let (near, far) = (cube(0.0, 1.0), cube(2.0, 3.0));
    let kind = SimplifyEnvelopeType::OrthogonalBoundingBox;
    let solid = envelope_solid(&[&near, &far], kind).unwrap();
    assert_near(volume(&solid), 27.0);
}

fn length([from, to]: [[f64; 3]; 2]) -> f64 {
    let squares = from.iter().zip(to).map(|(a, b)| (a - b).powi(2));
    squares.sum::<f64>().sqrt()
}

/// The labels in the view use the first three lines of a box.
#[test]
fn the_lines_of_a_box_have_its_edges() {
    let corner = |at: [f64; 3]| Point3::new(at[0], at[1], at[2]);
    let (low, high) = (corner([1.0; 3]), corner([2.0, 3.0, 4.0]));
    let mut maker = BRepPrimAPIMakeBox::from_points(low, high).unwrap();
    let solid: Shape = maker.solid().unwrap().into();
    let kind = SimplifyEnvelopeType::OrthogonalBoundingBox;
    let around = envelope_box(&[&solid], kind).unwrap();
    let lines = around.outline(kind);
    assert_eq!(lines.len(), 12);
    for (line, size) in lines.iter().zip(around.extents(kind)) {
        assert_near(length(*line), size);
    }
    let cells = lines.iter().flatten();
    let lowest = cells.map(|at| at[0]).fold(f64::INFINITY, f64::min);
    assert_near(lowest, 1.0);
    assert_near(around.volume(kind), 6.0);
}

#[test]
fn the_lines_of_a_cylinder_are_on_the_solid() {
    let kind = SimplifyEnvelopeType::OrientedMinimumBoundingCylinder;
    let around = envelope_box(&[&cube(0.0, 2.0)], kind).unwrap();
    let [diameter, _, height] = around.extents(kind);
    assert_near(diameter, 8.0_f64.sqrt());
    assert_near(height, 2.0);
    let solid = envelope_solid(&[&cube(0.0, 2.0)], kind).unwrap();
    assert_near(around.volume(kind), volume(&solid));
    let longest = around.outline(kind).into_iter().map(length);
    assert_near(longest.fold(0.0, f64::max), 2.0);
}
