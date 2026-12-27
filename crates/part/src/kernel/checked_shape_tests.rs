// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::kernel::step_bodies::read_step_bodies;
use martensite_tkbo::brep_algo_api::{BRepAlgoAPICommon, BRepAlgoAPICut};
use martensite_tkmath::gp::{Axis2, Direction3, Point3};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
};

const INNER: f64 = 30.0;
const OUTER: f64 = 35.0;

fn cylinder(start: f64, radius: f64, length: f64) -> Shape {
    let start = Point3::new(0.0, 0.0, start);
    let along = Direction3::new(0.0, 0.0, 1.0).unwrap();
    BRepPrimAPIMakeCylinder::with_axes(Axis2::new(start, along).unwrap(), radius, length)
        .solid()
        .unwrap()
        .into()
}

fn cut(from: &Shape, tool: &Shape) -> Shape {
    BRepAlgoAPICut::from_shapes(from, tool)
        .unwrap()
        .shape()
        .to_shape()
}

/// A piece of a ring, with the axis of the ring along Z.
fn ring_piece() -> Shape {
    let ring = cut(&cylinder(-15.0, OUTER, 30.0), &cylinder(-20.0, INNER, 40.0));
    let side = BRepPrimAPIMakeBox::at_point(Point3::new(20.0, -100.0, -30.0), 60.0, 200.0, 60.0);
    let side: Shape = side.unwrap().solid().unwrap().into();
    BRepAlgoAPICommon::from_shapes(&ring, &side)
        .unwrap()
        .shape()
        .to_shape()
}

/// The wall has a hole with a radius of 8 mm along X. Its volume, its center on X, and its inertia
/// about the center come from a numerical integral that
/// does not use the kernel: the ring piece, and the strips that the hole removes from it.
const WALL_VOLUME: f64 = 7_834.454_272;
const WALL_CENTER: f64 = 27.780_755;
const WALL_INERTIA: [f64; 3] = [2_844_057.379, 764_539.793, 2_313_792.512];

fn near(found: f64, expected: f64) -> bool {
    (found / expected - 1.0).abs() < 1e-6
}

/// The same wall from a different kernel, in millimetres. Its faces stop the direct integration.
fn wall_from_a_file() -> Shape {
    let file = include_bytes!("../../tests/fixtures/wall_with_a_round_hole.step");
    let mut read = read_step_bodies("wall.step", file).unwrap();
    assert_eq!(read.len(), 1);
    read.remove(0).shape
}

#[test]
fn a_wall_with_a_round_hole_from_a_file_has_a_volume() {
    let wall = wall_from_a_file();
    let mut direct = GProps::new();
    let direct = BRepGProp::volume_properties(&wall, &mut direct, true, false, false);
    assert!(
        direct.is_err(),
        "the kernel now measures this file directly: use a different file for this test"
    );
    let found = crate::kernel::analytic_body::integrate_body(&wall).unwrap();
    let geometry = &found.geometry;
    assert!(near(geometry.volume, WALL_VOLUME), "{geometry:?}");
    assert!(near(geometry.centroid[0], WALL_CENTER), "{geometry:?}");
    for (axis, expected) in WALL_INERTIA.into_iter().enumerate() {
        assert!(near(found.inertia[axis][axis], expected), "{found:?}");
    }
}

#[test]
fn the_statistics_of_a_wall_from_a_file_have_its_volume() {
    let stats = crate::kernel::transient_brep::brep_stats(&wall_from_a_file()).unwrap();
    assert!(near(stats.volume, WALL_VOLUME), "{stats:?}");
}

#[test]
fn a_wall_that_is_inside_out_is_refused() {
    let wall = wall_from_a_file().reversed();
    assert!(crate::kernel::analytic_body::integrate_body(&wall).is_err());
}

#[test]
fn a_shape_that_measures_directly_keeps_its_result() {
    let piece = ring_piece();
    let mut direct = GProps::new();
    BRepGProp::volume_properties(&piece, &mut direct, true, false, false).unwrap();
    let kept = volume_properties(&piece, "piece").unwrap();
    assert_eq!(kept.mass().to_bits(), direct.mass().to_bits());
}
