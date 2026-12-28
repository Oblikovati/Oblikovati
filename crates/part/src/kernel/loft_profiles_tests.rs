// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for guided loft cap classification and deterministic profile-backed wall lineage.
use super::{
    guided_faces::{GuidedFaceClassifier, face_on_plane},
    *,
};
use crate::sketch::SketchEntityId;
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::geom::{GeomCylindricalSurface, GeomPlane, GeomSurface};
use martensite_tkmath::gp::{Axis2, Axis3, Direction3, Point3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakeWire,
};
use oblikovati_sketch::SketchPlane;

fn xy_plane(z: f64) -> SketchPlane {
    SketchPlane::from_directions(
        [0.0, 0.0, z],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap()
}

fn planar_face(origin: [f64; 3], normal: [f64; 3], x_dir: [f64; 3]) -> Shape {
    let ax = Axis3::new(
        Point3::new(origin[0], origin[1], origin[2]),
        Direction3::new(normal[0], normal[1], normal[2]).unwrap(),
        Direction3::new(x_dir[0], x_dir[1], x_dir[2]).unwrap(),
    )
    .unwrap();
    let surf: Handle<dyn GeomSurface> = Handle::new(GeomPlane::new(ax)).cast();
    BRepBuilderAPIMakeFace::from_surface_bounds(&surf, (-1.0, 1.0, -1.0, 1.0), 1e-6)
        .unwrap()
        .face()
        .unwrap()
        .into_shape()
}

fn symmetric_cylinder_face_centered_at_z0() -> Shape {
    let ax = Axis3::new(
        Point3::new(0.0, 0.0, 0.0),
        Direction3::new(0.0, 0.0, 1.0).unwrap(),
        Direction3::new(1.0, 0.0, 0.0).unwrap(),
    )
    .unwrap();
    let cyl = GeomCylindricalSurface::new(ax, 1.0).unwrap();
    let surf: Handle<dyn GeomSurface> = Handle::new(cyl).cast();
    BRepBuilderAPIMakeFace::from_surface_bounds(
        &surf,
        (0.0, std::f64::consts::TAU, -1.0, 1.0),
        1e-6,
    )
    .unwrap()
    .face()
    .unwrap()
    .into_shape()
}

fn square_section(sketch: u64, base_curve: u64, z: f64) -> NativeSection {
    let pts = [
        Point3::new(-1.0, -1.0, z),
        Point3::new(1.0, -1.0, z),
        Point3::new(1.0, 1.0, z),
        Point3::new(-1.0, 1.0, z),
    ];
    let mut wire_maker = BRepBuilderAPIMakeWire::new();
    let mut edges = Vec::new();
    for i in 0..4 {
        let edge = BRepBuilderAPIMakeEdge::from_points(pts[i], pts[(i + 1) % 4])
            .unwrap()
            .edge()
            .unwrap();
        wire_maker.add_edge(&edge).unwrap();
        edges.push((SketchEntityId(base_curve + i as u64), edge));
    }
    let wire = wire_maker.wire().unwrap();
    NativeSection {
        sketch,
        path: NativePath { wire, edges },
    }
}

fn bulging_rail() -> LoftGuideRail {
    let arc_center = Point3::new(1.0, 1.0, 2.0);
    let ax = Axis2::with_x_direction(
        arc_center,
        Direction3::new(1.0, -1.0, 0.0).unwrap(),
        Direction3::new(1.0, 1.0, 0.0).unwrap(),
    )
    .unwrap();
    let edge = BRepBuilderAPIMakeEdge::from_circ_params(
        Circle3::new(ax, 2.0).unwrap(),
        -std::f64::consts::FRAC_PI_2,
        std::f64::consts::FRAC_PI_2,
    )
    .unwrap()
    .edge()
    .unwrap();
    LoftGuideRail::new("r0", edge)
}

#[test]
fn perpendicular_and_curved_faces_centered_on_plane_are_not_classified_as_caps() {
    let start_plane = xy_plane(0.0);
    let end_plane = xy_plane(4.0);
    let perp_face = planar_face([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
    let curved_face = symmetric_cylinder_face_centered_at_z0();
    let start_cap = planar_face([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let end_cap = planar_face([0.0, 0.0, 4.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);

    assert!(!face_on_plane(&perp_face, start_plane, 1e-3));
    assert!(!face_on_plane(&curved_face, start_plane, 1e-3));
    assert!(face_on_plane(&start_cap, start_plane, 1e-3));
    assert!(face_on_plane(&end_cap, end_plane, 1e-3));

    // Even when visited before the true caps, perpendicular and curved faces stay in wall.
    let mut cls = GuidedFaceClassifier::new([start_plane, end_plane], 1e-3);
    cls.classify(perp_face.clone());
    cls.classify(curved_face.clone());
    cls.classify(start_cap.clone());
    cls.classify(end_cap.clone());

    assert!(cls.start.as_ref().unwrap().is_same(&start_cap));
    assert!(cls.end.as_ref().unwrap().is_same(&end_cap));
    assert_eq!(cls.wall.len(), 2);
}

#[test]
fn guided_loft_wall_lineage_is_profile_backed_and_order_independent() {
    let sections = [square_section(10, 100, 0.0), square_section(20, 200, 4.0)];
    let stations = guided_stations(&sections);
    let options = GuidedLoftOptions::new(1e-6, 1e-2);
    let built = build_guided_loft(&stations, &[bulging_rail()], &options)
        .unwrap()
        .unwrap();
    let solid = built.solid().clone().into_shape();
    let planes = [xy_plane(0.0), xy_plane(4.0)];

    let (caps, wall_faces) = split_guided_faces(&solid, planes, 1e-3).unwrap();
    assert_eq!(wall_faces.len(), 4);

    let forward = guided_wall_lineage(&wall_faces, &caps, &sections, 1e-2).unwrap();
    let reversed_faces: Vec<Shape> = wall_faces.iter().rev().cloned().collect();
    let reversed = guided_wall_lineage(&reversed_faces, &caps, &sections, 1e-2).unwrap();

    let forward_ids: Vec<&[u64]> = forward.iter().map(|(ids, _)| ids.as_slice()).collect();
    let reversed_ids: Vec<&[u64]> = reversed.iter().map(|(ids, _)| ids.as_slice()).collect();
    assert_eq!(forward_ids, reversed_ids);
    assert_eq!(
        forward_ids,
        vec![
            &[10, 100, 20, 200][..],
            &[10, 101, 20, 201][..],
            &[10, 102, 20, 202][..],
            &[10, 103, 20, 203][..],
        ]
    );
    for ((_, f_face), (_, r_face)) in forward.iter().zip(reversed.iter()) {
        assert!(f_face.is_same(r_face));
    }
}

#[test]
fn three_section_guided_loft_wall_lineage_is_profile_backed_and_order_independent() {
    let sections = [
        square_section(10, 100, 0.0),
        square_section(15, 150, 2.0),
        square_section(20, 200, 4.0),
    ];
    let stations = guided_stations(&sections);
    let rail_edge =
        BRepBuilderAPIMakeEdge::from_points(Point3::new(1.0, 1.0, 0.0), Point3::new(1.0, 1.0, 4.0))
            .unwrap()
            .edge()
            .unwrap();
    let options = GuidedLoftOptions::new(1e-6, 1e-2);
    let built = build_guided_loft(&stations, &[LoftGuideRail::new("r0", rail_edge)], &options)
        .unwrap()
        .unwrap();
    let solid = built.solid().clone().into_shape();
    let planes = [xy_plane(0.0), xy_plane(4.0)];

    let (caps, wall_faces) = split_guided_faces(&solid, planes, 1e-3).unwrap();
    assert!(wall_faces.len() >= 4, "got {} wall faces", wall_faces.len());

    let forward = guided_wall_lineage(&wall_faces, &caps, &sections, 1e-2).unwrap();
    let reversed_faces: Vec<Shape> = wall_faces.iter().rev().cloned().collect();
    let reversed = guided_wall_lineage(&reversed_faces, &caps, &sections, 1e-2).unwrap();

    let forward_ids: Vec<&[u64]> = forward.iter().map(|(ids, _)| ids.as_slice()).collect();
    let reversed_ids: Vec<&[u64]> = reversed.iter().map(|(ids, _)| ids.as_slice()).collect();
    assert_eq!(forward_ids, reversed_ids);
    assert_eq!(forward.len(), wall_faces.len());
    for ids in &forward_ids {
        assert!(ids.len() >= 4, "expected >= 2 section curve pairs: {ids:?}");
    }
}
