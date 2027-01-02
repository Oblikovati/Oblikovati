// SPDX-License-Identifier: GPL-2.0-only
//! A face is trimmed when its loops remove a part of its surface (#4405).

use super::*;
use martensite_tkernel::ncollection::Array1;
use martensite_tkernel::{ncollection::Array2, standard::Handle};
use martensite_tkg3d::geom::GeomBSplineSurface;
use martensite_tkmath::gp::{Axis3, Cylinder3, Plane3, Point3, Sphere3};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeFace;

type Maker = Result<BRepBuilderAPIMakeFace, martensite_tkernel::standard::Failure>;

/// The result of the query for the face, and its number of loops.
fn read(maker: Maker) -> (bool, usize) {
    let face = maker.expect("maker").face().expect("face");
    let shape = Shape::from(face.clone());
    let read = read_face(&shape, &shared_edges(&shape).unwrap(), false).unwrap();
    (is_face_trimmed(&face, &read), read.loops.len())
}

/// A flat surface of degree 1 with the ranges 0 to 1.
fn nurbs(bounds: Option<(f64, f64, f64, f64)>) -> Maker {
    let mut poles = Array2::with_bounds(1, 2, 1, 2).unwrap();
    for (u, v) in [(1, 1), (1, 2), (2, 1), (2, 2)] {
        let pole = Point3::new(f64::from(u), f64::from(v), 0.0);
        poles.set_value(u, v, pole).unwrap();
    }
    let knots = Array1::from_shared(&[0.0, 1.0], 1);
    let counts = Array1::from_shared(&[2, 2], 1);
    let side = (&knots, &counts);
    let surface = GeomBSplineSurface::new(&poles, side, side, (1, 1), (false, false)).unwrap();
    let surface = Handle::new(surface).cast();
    match bounds {
        Some(bounds) => BRepBuilderAPIMakeFace::from_surface_bounds(&surface, bounds, 1e-6),
        None => BRepBuilderAPIMakeFace::from_surface(&surface, 1e-6),
    }
}

#[test]
fn one_loop_on_the_sides_of_a_nurbs_surface_trims_nothing() {
    assert_eq!(read(nurbs(None)), (false, 1));
    assert_eq!(read(nurbs(Some((0.0, 0.6, 0.0, 1.0)))), (true, 1));
}

#[test]
fn a_loop_trims_a_plane_that_has_no_end() {
    let plane = Plane3::default();
    assert!(!read(BRepBuilderAPIMakeFace::from_plane(plane)).0);
    let bounds = (0.0, 1.0, 0.0, 2.0);
    let part = BRepBuilderAPIMakeFace::from_plane_bounds(plane, bounds);
    assert_eq!(read(part), (true, 1));
}

#[test]
fn a_loop_trims_a_cylinder_that_has_no_end() {
    let cylinder = Cylinder3::new(Axis3::default(), 2.0).unwrap();
    let turn = std::f64::consts::TAU;
    assert!(!read(BRepBuilderAPIMakeFace::from_cylinder(cylinder)).0);
    let part = BRepBuilderAPIMakeFace::from_cylinder_bounds(cylinder, (0.0, turn, 0.0, 3.0));
    assert_eq!(read(part), (true, 1));
}

#[test]
fn the_seam_of_a_full_sphere_trims_nothing() {
    let sphere = Sphere3::new(Axis3::default(), 2.0).unwrap();
    assert_eq!(
        read(BRepBuilderAPIMakeFace::from_sphere(sphere)),
        (false, 1)
    );
    let half = (0.0, std::f64::consts::TAU, 0.0, std::f64::consts::FRAC_PI_2);
    assert_eq!(
        read(BRepBuilderAPIMakeFace::from_sphere_bounds(sphere, half)),
        (true, 1)
    );
}
