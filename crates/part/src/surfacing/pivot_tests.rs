// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::non_parametric_base::{
    BrepCurveModel, BrepEdgeModel, BrepFaceModel, BrepSurfaceModel, BsplineCurve2dModel,
    BsplineCurveModel, BsplinePoint2, BsplinePoint3, BsplineSurfaceModel,
};

fn sample_nurbs_body() -> BrepBodyModel {
    let surface = BsplineSurfaceModel {
        degree_u: 1,
        degree_v: 1,
        poles_u: 2,
        poles_v: 2,
        poles: vec![
            BsplinePoint3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            BsplinePoint3 {
                x: 0.0,
                y: 10.0,
                z: 0.0,
            },
            BsplinePoint3 {
                x: 10.0,
                y: 0.0,
                z: 2.0,
            },
            BsplinePoint3 {
                x: 10.0,
                y: 10.0,
                z: 2.0,
            },
        ],
        weights: None,
        knots_u: vec![0.0, 0.0, 1.0, 1.0],
        knots_v: vec![0.0, 0.0, 1.0, 1.0],
        periodic_u: false,
        periodic_v: false,
    };
    let curve = BsplineCurveModel {
        degree: 1,
        poles: vec![
            BsplinePoint3 {
                x: 0.0,
                y: -2.0,
                z: 0.0,
            },
            BsplinePoint3 {
                x: 10.0,
                y: -2.0,
                z: 0.0,
            },
        ],
        weights: None,
        knots: vec![0.0, 0.0, 1.0, 1.0],
        periodic: false,
    };
    let cos = BsplineCurve2dModel {
        degree: 1,
        poles: vec![
            BsplinePoint2 { x: 0.1, y: 0.1 },
            BsplinePoint2 { x: 0.9, y: 0.9 },
        ],
        weights: None,
        knots: vec![0.0, 0.0, 1.0, 1.0],
        periodic: false,
    };
    BrepBodyModel {
        solid: false,
        vertices: vec![],
        edges: vec![BrepEdgeModel {
            start_vertex: 0,
            end_vertex: 1,
            curve: BrepCurveModel {
                kind: "bspline".into(),
                bspline: Some(curve),
                ..Default::default()
            },
            associative_id: 0,
        }],
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(surface),
                ..Default::default()
            },
            loops: vec![],
            curves_on_surface: vec![cos],
            param_reversed: false,
            associative_id: 0,
        }],
        lumps: vec![],
    }
}

#[test]
fn inspects_nurbs_body_and_centers_pivot() {
    let body = sample_nurbs_body();
    let info = NurbsBodyInspection::inspect(&body);
    assert_eq!(info.nurbs_surface_count, 1);
    assert_eq!(info.nurbs_curve_count, 1);
    assert_eq!(info.total_cv_count, 6);
    assert_eq!(info.cos_curve_count, 1);
    assert_eq!(info.trimmed_face_count, 0);
    assert_eq!(
        info.bounding_box,
        Some(([0.0, -2.0, 0.0], [10.0, 10.0, 2.0]))
    );

    let pivot = ObjectPivot::center_of_brep_body(&body).unwrap();
    assert_eq!(pivot.origin, [5.0, 4.0, 1.0]);
}

#[test]
fn pivot_local_axes_transform_round_trips() {
    let mut pivot = ObjectPivot::at([2.0, 3.0, 4.0]);
    pivot.set_axes([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]).unwrap();
    assert_eq!(pivot.z_axis, [0.0, 0.0, 1.0]);
    let world = pivot.local_to_world([1.0, 2.0, 3.0]);
    assert_eq!(world, [0.0, 4.0, 7.0]);
    assert_eq!(pivot.world_to_local(world), [1.0, 2.0, 3.0]);
    assert!(pivot.set_axes([1.0, 0.0, 0.0], [2.0, 0.0, 0.0]).is_err());
}
