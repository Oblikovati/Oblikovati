// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbo::brep_algo_api::BRepAlgoAPICut;
use martensite_tkbrep::{brep::BRepBuilder, topods::Compound};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::geom::GeomPlane;
use martensite_tkmath::gp::{Axis2, Direction3, Point3};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeFace;

const OPTIONS: PrismMeshOptions = PrismMeshOptions {
    chord_error: 0.002,
    angular_error: 0.35,
};

fn cylinder(center: [f64; 2], radius: f64) -> Shape {
    let up = Direction3::new(0.0, 0.0, 1.0).unwrap();
    let start = Axis2::new(Point3::new(center[0], center[1], 0.0), up).unwrap();
    BRepPrimAPIMakeCylinder::with_axes(start, radius, 1.0)
        .solid()
        .unwrap()
        .into()
}

/// A cylinder with an eccentric hole. The thinnest wall between them is `wall`.
fn eccentric_ring(radius: f64, angle: f64, wall: f64) -> Shape {
    let shift = 1.0 - radius - wall;
    let hole = cylinder([shift * angle.cos(), shift * angle.sin()], radius);
    BRepAlgoAPICut::from_shapes(&cylinder([0.0; 2], 1.0), &hole)
        .unwrap()
        .shape()
        .to_shape()
}

fn faces_with_triangles(shape: &Shape) -> (usize, usize) {
    let faces = faces_of(shape);
    let shown = faces.iter().filter(|face| has_triangles(face));
    (shown.count(), faces.len())
}

/// The kernel refuses the two flat faces of this ring, because of the thin wall.
#[test]
fn a_refused_face_is_meshed_again_with_a_smaller_chord_error() {
    let ring = eccentric_ring(0.9, 1.0, 3e-5);
    mesh_shape(&ring, OPTIONS).unwrap_err();
    assert_eq!(faces_with_triangles(&ring), (2, 4));
    mesh_for_display(&ring, OPTIONS).unwrap();
    assert_eq!(faces_with_triangles(&ring), (4, 4));
}

fn faces_of(shape: &Shape) -> Vec<Shape> {
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Face, &mut faces).unwrap();
    (1..=faces.extent())
        .map(|i| faces.find_key(i).unwrap().clone())
        .collect()
}

/// A face without a border. The kernel has no triangles for it in any attempt.
fn endless_plane() -> Shape {
    let up = Direction3::new(0.0, 0.0, 1.0).unwrap();
    let plane = GeomPlane::from_point(Point3::new(0.0, 0.0, 9.0), up).unwrap();
    let surface = Handle::new(plane).cast();
    let face = BRepBuilderAPIMakeFace::from_surface(&surface, 1e-6).unwrap();
    face.face().unwrap().into()
}

#[test]
fn a_face_that_stays_refused_does_not_hide_the_body() {
    let builder = BRepBuilder::default();
    let mut body = Compound::default();
    builder.make_compound(&mut body);
    for shape in [cylinder([0.0; 2], 1.0), endless_plane()] {
        builder.add(&mut body, &shape).unwrap();
    }
    let body: Shape = body.into();
    let shown = named_face_display_triangles(&body, &faces_of(&body), OPTIONS, true).unwrap();
    let empty = shown.iter().filter(|triangles| triangles.is_empty());
    assert_eq!((shown.len(), empty.count()), (4, 1));
}

#[test]
fn a_body_without_triangles_is_an_error() {
    mesh_for_display(&endless_plane(), OPTIONS).unwrap_err();
}
