// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::topexp::Explorer;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Point3};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeEdge;

#[test]
fn straight_edge_axis_resolves_analytically() {
    let line_edge: Shape =
        BRepBuilderAPIMakeEdge::from_points(Point3::new(1.0, 2.0, 0.0), Point3::new(1.0, 2.0, 5.0))
            .unwrap()
            .edge()
            .unwrap()
            .into();
    let resolved = analytic_edge_axis(&line_edge).unwrap().unwrap();
    assert_eq!(resolved.kind, AnalyticEdgeAxisKind::Straight);
    assert!((resolved.line.direction()[2].abs() - 1.0).abs() < 1e-12);
}

#[test]
fn circular_edge_and_cylindrical_face_resolve_exact_center_axes() {
    let axes = Axis2::new(
        Point3::new(3.0, -2.0, 1.0),
        Direction3::new(0.0, 0.0, 1.0).unwrap(),
    )
    .unwrap();
    let circle = Circle3::new(axes, 0.6).unwrap();
    let edge: Shape = BRepBuilderAPIMakeEdge::from_circ(circle)
        .unwrap()
        .edge()
        .unwrap()
        .into();
    let resolved = analytic_edge_axis(&edge).unwrap().unwrap();
    assert_eq!(resolved.kind, AnalyticEdgeAxisKind::CircularOrElliptical);
    assert_eq!(resolved.line.origin(), [3.0, -2.0, 1.0]);
    assert_eq!(resolved.line.direction(), [0.0, 0.0, 1.0]);

    let mut cyl = BRepPrimAPIMakeCylinder::with_axes(axes, 0.6, 2.0);
    let shape: Shape = cyl.solid().unwrap().into();
    let mut explorer = Explorer::new(&shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
    let mut revolved_count = 0;
    let mut planar_count = 0;
    while explorer.more() {
        let face = explorer.current();
        match analytic_revolved_face_axis(face).unwrap() {
            Some(line) => {
                revolved_count += 1;
                assert!((line.origin()[0] - 3.0).abs() < 1e-12);
                assert!((line.origin()[1] + 2.0).abs() < 1e-12);
                assert!((line.direction()[2].abs() - 1.0).abs() < 1e-12);
            }
            None => planar_count += 1,
        }
        explorer.next().unwrap();
    }
    assert_eq!(revolved_count, 1);
    assert_eq!(planar_count, 2);
}

#[test]
fn a_straight_spline_gives_its_line_and_a_bent_spline_gives_no_axis() {
    let edge_of = |points: Vec<[f64; 3]>| -> Shape {
        let curve = crate::surfacing::NurbsCurve3D::from_cvs(3, points, None).unwrap();
        let model = curve.to_brep_body_model();
        let built = crate::kernel::transient_brep::build_model_definition_shape(&model);
        let shape = built.unwrap().shape;
        Explorer::new(&shape, ShapeEnum::Edge, ShapeEnum::Shape)
            .unwrap()
            .current()
            .to_shape()
    };
    let straight = edge_of(vec![
        [0.0; 3],
        [1.0, 0.0, 1.0],
        [2.0, 0.0, 2.0],
        [4.0, 0.0, 4.0],
    ]);
    let axis = analytic_edge_axis(&straight).unwrap().unwrap();
    assert_eq!(axis.kind, AnalyticEdgeAxisKind::Straight);
    let [x, y, z] = axis.line.direction();
    assert!((x - z).abs() < 1e-9 && y.abs() < 1e-9, "{x} {y} {z}");
    let bent = edge_of(vec![
        [0.0; 3],
        [1.0, 0.0, 1.0],
        [2.0, 0.1, 2.0],
        [4.0, 0.0, 4.0],
    ]);
    assert!(analytic_edge_axis(&bent).unwrap().is_none());
}
