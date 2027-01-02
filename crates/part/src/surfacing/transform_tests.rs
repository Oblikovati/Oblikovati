// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::non_parametric_base::{
    BrepEdgeUseModel, BrepLoopModel, BsplineCurve2dModel, BsplinePoint2,
};
use std::f64::consts::FRAC_PI_2;

fn p3(x: f64, y: f64, z: f64) -> BsplinePoint3 {
    BsplinePoint3 { x, y, z }
}

fn unit_patch() -> BsplineSurfaceModel {
    BsplineSurfaceModel {
        degree_u: 1,
        degree_v: 1,
        poles_u: 2,
        poles_v: 2,
        poles: vec![
            p3(0.0, 1.0, 0.0),
            p3(0.0, 3.0, 0.0),
            p3(2.0, 1.0, 0.0),
            p3(2.0, 3.0, 0.0),
        ],
        weights: Some(vec![1.0, 1.5, 2.0, 2.5]),
        knots_u: vec![0.0, 0.0, 1.0, 1.0],
        knots_v: vec![0.0, 0.0, 1.0, 1.0],
        periodic_u: false,
        periodic_v: false,
    }
}

fn one_face(surface: BsplineSurfaceModel) -> BrepBodyModel {
    let surface = BrepSurfaceModel {
        kind: "bspline".into(),
        bspline: Some(surface),
        ..Default::default()
    };
    let face = BrepFaceModel {
        surface,
        ..Default::default()
    };
    BrepBodyModel {
        faces: vec![face],
        ..Default::default()
    }
}

#[test]
fn translate_rotate_and_scale_about_pivot() {
    let pivot = ObjectPivot {
        origin: [1.0, 2.0, 0.0],
        x_axis: [0.0, 1.0, 0.0],
        y_axis: [-1.0, 0.0, 0.0],
        z_axis: [0.0, 0.0, 1.0],
    };

    let rot = SurfacingTransform::RotateAxis {
        axis: [0.0, 0.0, 1.0],
        angle_rad: FRAC_PI_2,
    };
    let p = rot.apply_point(&pivot, [2.0, 2.0, 0.0]).unwrap();
    assert!((p[0] - 1.0).abs() < 1e-12);
    assert!((p[1] - 3.0).abs() < 1e-12);

    // Local X is world +Y, local Y is world -X.
    let nps = SurfacingTransform::NonProportionalScale {
        factors: [3.0, 2.0, 1.0],
    };
    let scaled = nps.apply_point(&pivot, [1.0, 3.0, 0.0]).unwrap();
    assert!((scaled[0] - 1.0).abs() < 1e-12);
    assert!((scaled[1] - 5.0).abs() < 1e-12);
}

#[test]
fn mirror_plane_reverses_u_poles_and_preserves_outward_normal() {
    let surf = unit_patch();
    let mirror = SurfacingTransform::MirrorPlane {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
    };
    assert!(mirror.is_reflection());
    let mirrored = transform_brep_body(&one_face(surf), &ObjectPivot::default(), mirror).unwrap();
    let mirrored = mirrored.faces[0].surface.bspline.clone().unwrap();
    // Original normal is +Z (dU = +X, dV = +Y). Mirrored across XZ should also have +Z normal!
    let p00 = [
        mirrored.poles[0].x,
        mirrored.poles[0].y,
        mirrored.poles[0].z,
    ];
    let p10 = [
        mirrored.poles[2].x,
        mirrored.poles[2].y,
        mirrored.poles[2].z,
    ];
    let p01 = [
        mirrored.poles[1].x,
        mirrored.poles[1].y,
        mirrored.poles[1].z,
    ];
    let n = vec3::normalize(vec3::cross(vec3::sub(p10, p00), vec3::sub(p01, p00)), EPS).unwrap();
    assert!((n[2] - 1.0).abs() < 1e-12, "expected +Z normal, got {n:?}");
    // Weights swapped along U alongside poles: [2.0, 2.5, 1.0, 1.5]
    assert_eq!(mirrored.weights.unwrap(), vec![2.0, 2.5, 1.0, 1.5]);
}

#[test]
fn mirror_brep_body_remaps_cos_u_coordinates() {
    let body = BrepBodyModel {
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(unit_patch()),
                ..Default::default()
            },
            curves_on_surface: vec![BsplineCurve2dModel {
                degree: 1,
                poles: vec![
                    BsplinePoint2 { x: 0.2, y: 0.3 },
                    BsplinePoint2 { x: 0.7, y: 0.8 },
                ],
                weights: None,
                knots: vec![0.0, 0.0, 1.0, 1.0],
                periodic: false,
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    let mirrored = transform_brep_body(
        &body,
        &ObjectPivot::default(),
        SurfacingTransform::MirrorPlane {
            origin: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
        },
    )
    .unwrap();
    let cos = &mirrored.faces[0].curves_on_surface[0];
    assert!((cos.poles[0].x - 0.8).abs() < 1e-12);
    assert!((cos.poles[1].x - 0.3).abs() < 1e-12);
}

/// An untrim puts the loops of a stage back on the mirrored surface.
#[test]
fn mirror_changes_the_trim_stages_with_the_loops() {
    let side = BrepEdgeUseModel {
        edge: 3,
        opposed: false,
        pcurve: Some(BsplineCurve2dModel {
            degree: 1,
            poles: vec![
                BsplinePoint2 { x: 0.2, y: 0.3 },
                BsplinePoint2 { x: 0.7, y: 0.8 },
            ],
            weights: None,
            knots: vec![0.0, 0.0, 1.0, 1.0],
            periodic: false,
        }),
    };
    let mut face = BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".into(),
            bspline: Some(unit_patch()),
            ..Default::default()
        },
        loops: vec![BrepLoopModel { uses: vec![side] }],
        ..Default::default()
    };
    face.trim_stages = face.stages_after_trim();
    let body = BrepBodyModel {
        faces: vec![face],
        ..Default::default()
    };
    let mirror = SurfacingTransform::MirrorPlane {
        origin: [0.0; 3],
        normal: [0.0, 1.0, 0.0],
    };
    let mirrored = transform_brep_body(&body, &ObjectPivot::default(), mirror).unwrap();
    let [face] = &mirrored.faces[..] else {
        panic!("one face, got {}", mirrored.faces.len());
    };
    let moved = &face.loops[0].uses[0];
    assert!((moved.pcurve.as_ref().unwrap().poles[0].x - 0.8).abs() < 1e-12);
    assert!(moved.opposed && moved.edge == 3, "{moved:?}");
    assert_eq!(face.trim_stages[0].loops, face.loops);
}
