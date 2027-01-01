// SPDX-License-Identifier: GPL-2.0-only
//! Each place of the projector is the one of the full search (#4405).

use super::*;
use crate::kernel::body_queries::face_samples::face_place_near;
use martensite_tkbo::brep_algo_api::BRepAlgoAPICut;
use martensite_tkernel::ncollection::{Array1, Array2};
use martensite_tkg3d::geom::GeomBSplineSurface;
use martensite_tkmath::gp::{Axis2, Axis3, Cylinder3, Direction3, Sphere3};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeCylinder;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakeShape};
use std::f64::consts::TAU;

/// A surface of 10 cm by 10 cm with waves that are 1 cm high.
fn wavy() -> Shape {
    let mut poles = Array2::with_bounds(1, 9, 1, 9).unwrap();
    for (u, v) in (0..81).map(|index| (index / 9, index % 9)) {
        let [x, y] = [u, v].map(|at| 1.25 * f64::from(at));
        let pole = Point3::new(x, y, (1.3 * x).sin() * (0.9 * y).cos());
        poles.set_value(u + 1, v + 1, pole).unwrap();
    }
    let knots = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let (knots, counts) = (Array1::from_shared(&knots, 1), [4, 1, 1, 1, 1, 1, 4]);
    let counts = Array1::from_shared(&counts, 1);
    let side = (&knots, &counts);
    let surface = GeomBSplineSurface::new(&poles, side, side, (3, 3), (false, false)).unwrap();
    let face = BRepBuilderAPIMakeFace::from_surface(&Handle::new(surface).cast(), 1e-6);
    face.unwrap().face().unwrap().into()
}

/// The waves with a round hole of 4 cm at their middle.
fn trimmed() -> Shape {
    let up = Direction3::new(0.0, 0.0, 1.0).unwrap();
    let axes = Axis2::new(Point3::new(5.0, 5.0, -3.0), up).unwrap();
    let mut tool = BRepPrimAPIMakeCylinder::with_axes(axes, 2.0, 6.0);
    let cut = BRepAlgoAPICut::from_shapes(&wavy(), tool.shape().unwrap()).unwrap();
    let faces = collect_unique_shapes(&cut.shape().to_shape(), ShapeEnum::Face, ShapeEnum::Shape);
    faces.unwrap().remove(0)
}

fn cylinder() -> Shape {
    let round = Cylinder3::new(Axis3::default(), 2.0).unwrap();
    let face = BRepBuilderAPIMakeFace::from_cylinder_bounds(round, (0.0, TAU, 0.0, 3.0));
    face.unwrap().face().unwrap().into()
}

fn sphere() -> Shape {
    let ball = Sphere3::new(Axis3::default(), 2.0).unwrap();
    let face = BRepBuilderAPIMakeFace::from_sphere(ball);
    face.unwrap().face().unwrap().into()
}

/// A grid of places in and around a box. No place is on a line of symmetry of the surfaces.
fn places(low: Vec3, high: Vec3, count: usize) -> Vec<Vec3> {
    let part = |step: usize| (step as f64 + 0.37) / count as f64;
    let all = (0..count.pow(3))
        .map(|index| [index % count, index / count % count, index / count / count]);
    all.map(|steps| {
        std::array::from_fn(|axis| low[axis] + (high[axis] - low[axis]) * part(steps[axis]))
    })
    .collect()
}

/// The number of places that did not need the full search.
fn compared(face: &Shape, places: &[Vec3]) -> usize {
    let projector = FaceProjector::new(face).unwrap();
    let mut direct = 0;
    for &at in places {
        let (found, known) = (
            projector.foot(at).unwrap(),
            face_place_near(face, at).unwrap(),
        );
        let gap = dist(found.at, at) - dist(known.at, at);
        assert!(
            gap.abs() <= CONFUSION_TOL,
            "{at:?}: {found:?}, expected {known:?}"
        );
        direct += usize::from(found.uv.is_some());
        if dist(found.at, known.at) > 1e-5 {
            continue; // Two places are as near.
        }
        let place = projector.place_on(&found).unwrap();
        assert!(
            dist(place.normal, known.normal) < 1e-5,
            "{at:?}: {place:?}, {known:?}"
        );
        assert!(
            (place.hollow - known.hollow).abs() < 1e-4,
            "{at:?}: {place:?}, {known:?}"
        );
    }
    direct
}

#[test]
fn a_wavy_surface_has_the_same_places() {
    let all = places([-1.0, -1.0, -2.0], [11.0, 11.0, 2.0], 9);
    let direct = compared(&wavy(), &all);
    assert!(direct > all.len() / 2, "{direct} of {}", all.len());
}

#[test]
fn a_trimmed_surface_has_the_same_places() {
    let all = places([1.0, 1.0, -2.0], [9.0, 9.0, 2.0], 9);
    let direct = compared(&trimmed(), &all);
    assert!(
        direct > all.len() / 2 && direct < all.len(),
        "{direct} of {}",
        all.len()
    );
}

#[test]
fn a_closed_surface_has_the_same_places() {
    let all = places([-3.0, -3.0, -1.0], [3.0, 3.0, 4.0], 8);
    for face in [cylinder(), sphere()] {
        let direct = compared(&face, &all);
        assert!(direct > all.len() / 3, "{direct} of {}", all.len());
    }
}

/// The nearest place is then on the border, also when a different place is square to the point.
#[test]
fn a_border_that_is_nearer_than_the_surface_wins() {
    let face = cylinder();
    let foot = FaceProjector::new(&face)
        .unwrap()
        .foot([1.9, 0.3, 3.01])
        .unwrap();
    assert!(
        foot.uv.is_none() && (foot.at[2] - 3.0).abs() < CONFUSION_TOL,
        "{foot:?}"
    );
}
