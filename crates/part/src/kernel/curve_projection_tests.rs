// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane_with_options};

const TOLERANCE_CM: f64 = 1e-5;

fn line(from: [f64; 3], to: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, vec![from, to], None).unwrap()
}

/// A plate from 0 to 4 cm in X and Y at Z = 0.
fn plate() -> Shape {
    let patch: NurbsSurfacePatch = primitive_plane_with_options(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        4.0,
        4.0,
        None,
        None,
    )
    .unwrap();
    build_model_definition_shape(&patch.to_brep_body_model())
        .unwrap()
        .shape
}

fn cylinder() -> Shape {
    let made = martensite_tkprim::brep_prim_api::BRepPrimAPIMakeCylinder::new(2.0, 10.0);
    let mut made = made;
    made.shape().unwrap().clone()
}

/// The curves of a projection, each on a face that is known.
fn projected(source: &NurbsCurve3D, target: &Shape, rule: ProjectionRule) -> Vec<NurbsCurve3D> {
    let found = project_on_shape(source, target, rule).unwrap().into_iter();
    let curve = |made: CurveOnFace| {
        assert!(made.face.is_some(), "expected the face of the projection");
        made.curve
    };
    found.map(curve).collect()
}

fn along(direction: [f64; 3], reach: Option<[f64; 2]>) -> ProjectionRule {
    ProjectionRule::Along { direction, reach }
}

fn middle(curve: &NurbsCurve3D) -> [f64; 3] {
    let (start, end) = curve.domain();
    curve.eval(0.5 * (start + end))
}

#[test]
fn a_line_across_a_cylinder_hits_the_front_and_the_back() {
    let source = line([-1.0, -5.0, 5.0], [1.0, -5.0, 6.0]);
    let made = projected(&source, &cylinder(), along([0.0, 1.0, 0.0], None));
    let sides = |sign: f64| {
        made.iter()
            .filter(move |curve| sign * middle(curve)[1] > 0.0)
    };
    assert!(sides(1.0).count() > 0 && sides(-1.0).count() > 0);
    for curve in &made {
        let [x, y, z] = middle(curve);
        assert!((x.hypot(y) - 2.0).abs() < TOLERANCE_CM, "{x} {y}");
        assert!((z - (5.5 + 0.5 * x)).abs() < TOLERANCE_CM, "{x} {z}");
    }
}

#[test]
fn the_part_beside_the_face_is_dropped() {
    let (low, _) = plate_range();
    let source = line([low - 3.0, low + 2.0, 3.0], [low + 2.0, low + 2.0, 3.0]);
    let made = projected(&source, &plate(), along([0.0, 0.0, -1.0], None));
    let length: f64 = made.iter().map(|curve| curve.arc_length(32)).sum();
    assert!((length - 2.0).abs() < TOLERANCE_CM, "{length}");
}

#[test]
fn a_limit_refuses_a_face_that_is_too_far() {
    let (low, _) = plate_range();
    let source = line([low + 1.0, low + 1.0, 3.0], [low + 2.0, low + 2.0, 3.0]);
    let down = [0.0, 0.0, -1.0];
    let near = project_on_shape(&source, &plate(), along(down, Some([2.0, 9.0])));
    assert_eq!(near.unwrap_err(), "projection missed all surfaces");
    assert!(project_on_shape(&source, &plate(), along(down, Some([4.0, 0.0]))).is_ok());
}

#[test]
fn a_normal_projection_is_below_the_curve_on_a_flat_face() {
    let (low, _) = plate_range();
    let source = line([low + 1.0, low + 1.0, 3.0], [low + 3.0, low + 2.0, 1.0]);
    let made = projected(&source, &plate(), ProjectionRule::Normal);
    let [x, y, z] = middle(&made[0]);
    assert!(z.abs() < TOLERANCE_CM, "{z}");
    assert!(
        (x - low - 2.0).abs() < 1e-3 && (y - low - 1.5).abs() < 1e-3,
        "{x} {y}"
    );
}

/// The range of the plate in X, which is also its range in Y.
fn plate_range() -> (f64, f64) {
    let [low, high] = shapes_bounds(&[&plate()]).unwrap();
    (low[0].round(), high[0].round())
}

/// The section of a wavy curve with a round face has degree 8 (#4405).
#[test]
fn a_curve_on_a_round_face_has_a_degree_that_a_later_tool_accepts() {
    let points = vec![
        [-1.5, -5.0, 3.0],
        [-0.5, -5.0, 6.0],
        [0.5, -5.0, 3.0],
        [1.5, -5.0, 6.0],
    ];
    let source = NurbsCurve3D::from_cvs(3, points, None).unwrap();
    let rule = along([0.0, 1.0, 0.0], None);
    let made = projected(&source, &cylinder(), rule);
    assert!(made.len() >= 2, "{}", made.len());
    for curve in &made {
        assert!(curve.degree <= MAX_DEGREE, "{}", curve.degree);
        let (start, end) = curve.domain();
        for step in 0..=40 {
            let [x, y, _] = curve.eval(start + (end - start) * f64::from(step) / 40.0);
            assert!((x.hypot(y) - 2.0).abs() < 2.0 * FIT_CM, "{x} {y}");
        }
    }
}
