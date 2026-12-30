// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::kernel::body_queries::collect_unique_shapes;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis};

const RADIUS: f64 = 2.0;
const HEIGHT: f64 = 6.0;

/// A cylinder about the Z axis from the XY plane.
fn cylinder() -> Shape {
    let (at, up) = (Point3::new(0.0, 0.0, 0.0), Direction3::new(0.0, 0.0, 1.0));
    let axes = Axis2::new(at, up.unwrap()).unwrap();
    let mut solid = BRepPrimAPIMakeCylinder::with_axes(axes, RADIUS, HEIGHT);
    solid.solid().unwrap().into()
}

fn parts(kind: ShapeEnum) -> Vec<Shape> {
    collect_unique_shapes(&cylinder(), kind, ShapeEnum::Shape).unwrap()
}

fn round_face() -> Shape {
    let is_round = |face: &Shape| {
        let face = topods::face(face).unwrap();
        let surface = BRepAdaptorSurface::with_face(&face, false).unwrap();
        surface.get_type().unwrap() == SurfaceType::Cylinder
    };
    parts(ShapeEnum::Face).into_iter().find(is_round).unwrap()
}

fn circles() -> Vec<Shape> {
    let is_round = |edge: &Shape| adaptor(edge).unwrap().get_type().unwrap() == CurveType::Circle;
    let mut edges = parts(ShapeEnum::Edge);
    edges.retain(is_round);
    edges
}

fn near(a: Vec3, b: Vec3) -> bool {
    vec3::dist(a, b) < GEOMETRIC_COINCIDENCE_TOL
}

#[test]
fn a_centroid_is_the_center_of_all_edges_or_of_a_face() {
    let center = edges_centroid(&circles()).unwrap();
    assert!(near(center, [0.0, 0.0, HEIGHT / 2.0]), "{center:?}");
    let center = face_centroid(&round_face()).unwrap();
    assert!(near(center, [0.0, 0.0, HEIGHT / 2.0]), "{center:?}");
    assert!(edges_centroid(&[]).unwrap_err().contains("more than zero"));
}

#[test]
fn a_line_meets_a_round_face_at_two_points_in_its_direction() {
    let face = MeetingSurface::Face(round_face());
    let line = |height| WorkAxisLine::new([9.0, 0.0, height], [-1.0, 0.0, 0.0]).unwrap();
    let points = curve_meetings(MeetingCurve::Line(line(1.0)), &face).unwrap();
    assert_eq!(points.len(), 2, "{points:?}");
    assert!(near(points[0], [RADIUS, 0.0, 1.0]), "{points:?}");
    assert!(near(points[1], [-RADIUS, 0.0, 1.0]), "{points:?}");
    let above = curve_meetings(MeetingCurve::Line(line(HEIGHT + 1.0)), &face).unwrap();
    assert!(above.is_empty(), "the face stops at its edges: {above:?}");
}

#[test]
fn a_circle_meets_a_plane_at_two_points() {
    let circle = circles().remove(0);
    let plane = MeetingSurface::Plane(SketchPlane::xz());
    let points = curve_meetings(MeetingCurve::Edge(circle.clone()), &plane).unwrap();
    assert_eq!(points.len(), 2, "{points:?}");
    for at in points {
        assert!((at[0].abs() - RADIUS).abs() < GEOMETRIC_COINCIDENCE_TOL && at[1].abs() < 1e-9);
    }
    let level = MeetingSurface::Plane(SketchPlane::xy());
    let beside = curve_meetings(MeetingCurve::Edge(circle), &level);
    assert!(beside.is_ok_and(|points| points.is_empty()));
}

#[test]
fn a_normal_goes_out_of_a_round_face_and_the_axis_has_none() {
    let line = surface_normal_line(&round_face(), [3.0, 3.0, 1.0]).unwrap();
    let half = 0.5f64.sqrt();
    assert!(near(line.origin(), [3.0, 3.0, 1.0]), "{line:?}");
    assert!(near(line.direction(), [half, half, 0.0]), "{line:?}");
    let refused = surface_normal_line(&round_face(), [0.0, 0.0, 1.0]).unwrap_err();
    assert!(refused.contains("nearest point"), "{refused}");
}
