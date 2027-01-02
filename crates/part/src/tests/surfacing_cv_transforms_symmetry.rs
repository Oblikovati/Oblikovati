// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests verifying real Martensite B-Rep validity (`BRepCheckAnalyzer`), exact area/bounds,
//! and round-trip integrity for M49 P0 pivot transforms and symmetry-plane mirroring (#4249).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::{
    feature::non_parametric_base::{
        BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
        BsplinePoint3, BsplineSurfaceModel,
    },
    surfacing::{ObjectPivot, SurfacingTransform, SymmetryPlane, mirror_brep_body_across_plane},
};
use std::f64::consts::FRAC_PI_2;

fn p3(x: f64, y: f64, z: f64) -> BsplinePoint3 {
    BsplinePoint3 { x, y, z }
}

fn bicubic_half_hood_body() -> BrepBodyModel {
    let mut poles = Vec::with_capacity(16);
    for iu in 0..4 {
        let x = iu as f64 * 3.0;
        poles.push(p3(x, 0.0, 1.2));
        poles.push(p3(x + 0.3, 2.0, 1.4));
        poles.push(p3(x + 0.2, 4.5, 0.9));
        poles.push(p3(x, 6.0, 0.0));
    }
    BrepBodyModel {
        solid: false,
        vertices: vec![],
        edges: vec![],
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(BsplineSurfaceModel {
                    degree_u: 3,
                    degree_v: 3,
                    poles_u: 4,
                    poles_v: 4,
                    poles,
                    weights: None,
                    knots_u: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    knots_v: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    periodic_u: false,
                    periodic_v: false,
                }),
                ..Default::default()
            },
            ..Default::default()
        }],
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel { faces: vec![0] }],
            wires: vec![],
        }],
    }
}

#[test]
fn pivot_transforms_preserve_brep_validity_and_scale_area_accurately() {
    let base = bicubic_half_hood_body();
    let mut reg = TransientBrepRegistry::new();
    let base_res = reg.create_from_model_definition(&base).expect("base");
    let base_metrics = reg.surfacing_metrics(base_res.handle).expect("metrics");
    let pivot = ObjectPivot {
        origin: [4.5, 3.0, 0.7],
        ..ObjectPivot::default()
    };

    let rot_res = reg
        .apply_surfacing_transform_to_model(
            base_res.handle,
            &pivot,
            SurfacingTransform::RotateAxis {
                axis: [0.0, 0.0, 1.0],
                angle_rad: FRAC_PI_2,
            },
        )
        .expect("rotate");
    assert!(rot_res.issues.is_none());
    reg.certify_handle(rot_res.handle).expect("rotated valid");
    let rot_metrics = reg.surfacing_metrics(rot_res.handle).expect("rot metrics");
    assert!((rot_metrics.surface_area - base_metrics.surface_area).abs() < 1e-4);

    let scale_res = reg
        .apply_surfacing_transform_to_model(
            base_res.handle,
            &pivot,
            SurfacingTransform::UniformScale { factor: 2.0 },
        )
        .expect("scale");
    assert!(scale_res.issues.is_none());
    reg.certify_handle(scale_res.handle).expect("scaled valid");
    let scale_metrics = reg
        .surfacing_metrics(scale_res.handle)
        .expect("scale metrics");
    assert!((scale_metrics.surface_area - 4.0 * base_metrics.surface_area).abs() < 1e-3);
}

#[test]
fn symmetry_plane_mirror_stitches_into_certified_full_hood() {
    let half = bicubic_half_hood_body();
    let plane = SymmetryPlane::new([0.0; 3], [0.0, 1.0, 0.0]).expect("xz plane");

    let mut reg = TransientBrepRegistry::new();
    let orig_res = reg.create_from_model_definition(&half).expect("half hood");
    assert!(orig_res.issues.is_none());
    reg.certify_handle(orig_res.handle).expect("orig valid");

    let mir_res = reg
        .mirror_model_across_plane(orig_res.handle, &plane)
        .expect("mirrored half");
    assert!(mir_res.issues.is_none());
    reg.certify_handle(mir_res.handle).expect("mirrored valid");

    let m_orig = reg
        .surfacing_metrics(orig_res.handle)
        .expect("orig metrics");
    let m_mir = reg.surfacing_metrics(mir_res.handle).expect("mir metrics");
    assert!((m_orig.surface_area - m_mir.surface_area).abs() < 1e-5);

    let mirrored_model = mirror_brep_body_across_plane(&half, &plane).expect("mirror model");
    let stitched = BrepBodyModel {
        solid: false,
        vertices: vec![],
        edges: vec![],
        faces: vec![half.faces[0].clone(), mirrored_model.faces[0].clone()],
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel { faces: vec![0, 1] }],
            wires: vec![],
        }],
    };
    let full_res = reg
        .create_from_model_definition(&stitched)
        .expect("stitched full hood");
    assert!(full_res.issues.is_none());
    assert_eq!(full_res.stats.shells, 1);
    assert_eq!(full_res.stats.faces, 2);
    assert_eq!(full_res.stats.edges, 7, "centerline edge must be shared");
    reg.certify_handle(full_res.handle).expect("stitched valid");
    let m_full = reg
        .surfacing_metrics(full_res.handle)
        .expect("full metrics");
    assert!((m_full.surface_area - 2.0 * m_orig.surface_area).abs() < 1e-4);
}
