// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::kernel::prism::mesh::body_face_display_triangles;
use crate::kernel::prism::mesh::{DisplayTriangle, display_triangles_with};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeCylinder;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

fn cylinder(radius: f64, height: f64) -> Shape {
    let mut maker = BRepPrimAPIMakeCylinder::new(radius, height);
    maker.shape().unwrap().clone()
}

fn mesh_at(body: &Shape, precision: f64) -> Vec<Vec<DisplayTriangle>> {
    display_triangles_with(body, DisplayDetail::for_precision(precision)).unwrap()
}

fn count(mesh: &[Vec<DisplayTriangle>]) -> usize {
    mesh.iter().map(Vec::len).sum()
}

#[test]
fn the_usual_precision_gives_exactly_the_mesh_of_the_usual_limits() {
    for body in [cylinder(5.0, 2.0), cylinder(80.0, 30.0)] {
        let present = body_face_display_triangles(&body, PrismMeshOptions::DISPLAY).unwrap();
        assert_eq!(mesh_at(&body, DisplayDetail::USUAL_PRECISION), present);
    }
}

/// The limits for a large body must follow the setting too, or it has no effect on a car body.
#[test]
fn a_finer_view_has_more_triangles_on_a_small_and_on_a_large_body() {
    for body in [cylinder(5.0, 2.0), cylinder(80.0, 30.0)] {
        let [coarse, usual, fine] = [0.0, 0.5, 1.0].map(|at| count(&mesh_at(&body, at)));
        assert!(coarse < usual && usual < fine, "{coarse} {usual} {fine}");
    }
}

#[test]
fn the_setting_goes_from_20_degrees_to_5_degrees_and_stays_in_its_range() {
    let angle = |precision| {
        let limits = DisplayDetail::for_precision(precision).limits;
        limits.angular_error.to_degrees()
    };
    assert!((angle(0.0) - 20.0).abs() < 1e-9);
    assert!((angle(1.0) - 5.0).abs() < 1e-9);
    assert_eq!(angle(3.0), angle(1.0));
    let chord = |precision| DisplayDetail::for_precision(precision).limits.chord_error;
    assert!((chord(0.0) / chord(1.0) - 100.0).abs() < 1e-9);
}
