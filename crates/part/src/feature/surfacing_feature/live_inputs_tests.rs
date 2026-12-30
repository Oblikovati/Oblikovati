// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::non_parametric_base::{
    BrepEdgeUseModel, BrepLoopModel, BsplineCurve2dModel, BsplinePoint2, BsplineSurfaceModel,
};

#[test]
fn a_face_and_its_curves_get_the_unit_domain() {
    let mut face = BrepFaceModel::default();
    face.surface.bspline = Some(BsplineSurfaceModel {
        degree_u: 1,
        degree_v: 1,
        knots_u: vec![0.0, 0.0, 1.0, 1.0],
        knots_v: vec![-6.0, -6.0, -3.0, 0.0, 0.0],
        ..Default::default()
    });
    face.curves_on_surface = vec![BsplineCurve2dModel {
        poles: vec![BsplinePoint2 { x: 0.5, y: -4.5 }],
        ..Default::default()
    }];
    use_unit_parameters(&mut face);
    let surface = face.surface.bspline.unwrap();
    assert_eq!(surface.knots_u, [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(surface.knots_v, [0.0, 0.0, 0.5, 1.0, 1.0]);
    let pole = &face.curves_on_surface[0].poles[0];
    assert_eq!([pole.x, pole.y], [0.5, 0.25]);
}

#[test]
fn knots_without_a_length_do_not_change() {
    let mut knots = [2.0; 4];
    assert_eq!(unit_scale(&mut knots, 1), (0.0, 1.0));
    assert_eq!(knots, [2.0; 4]);
}

/// Regression for #4432: an untrimmed surface had its earlier boundary in the old parameters.
#[test]
fn the_earlier_boundaries_of_a_trimmed_face_get_the_unit_domain() {
    let boundary = BrepLoopModel {
        uses: vec![BrepEdgeUseModel {
            pcurve: Some(BsplineCurve2dModel {
                poles: vec![BsplinePoint2 { x: 0.5, y: -4.5 }],
                ..Default::default()
            }),
            ..Default::default()
        }],
    };
    let mut face = BrepFaceModel {
        loops: vec![boundary],
        ..Default::default()
    };
    face.surface.bspline = Some(BsplineSurfaceModel {
        degree_u: 1,
        degree_v: 1,
        knots_u: vec![0.0, 0.0, 1.0, 1.0],
        knots_v: vec![-6.0, -6.0, 0.0, 0.0],
        ..Default::default()
    });
    face.trim_stages = face.stages_after_trim();
    use_unit_parameters(&mut face);
    let earlier = &face.trim_stages.last().unwrap().loops;
    assert_eq!(*earlier, face.loops);
    let pole = &face.loops[0].uses[0].pcurve.as_ref().unwrap().poles[0];
    assert_eq!([pole.x, pole.y], [0.5, 0.25]);
}
