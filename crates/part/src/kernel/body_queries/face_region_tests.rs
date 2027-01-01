// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Point3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakeWire,
};

/// A plane inside a circle with the radius 2 about the origin.
fn disc() -> Shape {
    let up = Direction3::new(0.0, 0.0, 1.0).unwrap();
    let axes = Axis2::new(Point3::new(0.0, 0.0, 0.0), up).unwrap();
    let edge = BRepBuilderAPIMakeEdge::from_circ(Circle3::new(axes, 2.0).unwrap()).unwrap();
    let wire = BRepBuilderAPIMakeWire::from_edge(&edge.edge().unwrap()).unwrap();
    let face = BRepBuilderAPIMakeFace::from_wire(&wire.wire().unwrap(), true).unwrap();
    face.face().unwrap().into()
}

#[test]
fn a_path_keeps_only_its_part_inside_the_borders() {
    let region = FaceRegion::new(&disc()).unwrap();
    let parts = region
        .inside(&[[-3.0, 0.0], [0.5, 0.0], [3.0, 0.0]])
        .unwrap();
    let [part] = &parts[..] else {
        panic!("expected one part, got {parts:?}");
    };
    let ends = [part[0], part[part.len() - 1]].map(|at| at[0].hypot(at[1]));
    assert!(ends.iter().all(|end| (end - 2.0).abs() < 1e-5), "{ends:?}");
    assert!(region.inside(&[[3.0, 0.0], [3.0, 1.0]]).unwrap().is_empty());
}

#[test]
fn a_plane_has_one_span_between_its_ends() {
    let knots = FaceRegion::new(&disc()).unwrap().knots().unwrap();
    for ends in knots {
        assert_eq!(ends.len(), 2);
        assert!((ends[1] - ends[0] - 4.0).abs() < 1e-3, "{ends:?}");
    }
}
