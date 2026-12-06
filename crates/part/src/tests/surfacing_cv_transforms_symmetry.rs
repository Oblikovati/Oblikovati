// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests verifying real Martensite B-Rep validity (`BRepCheckAnalyzer`), exact area/bounds,
//! and round-trip integrity for M49 P0 CV editing, pivot transforms, and symmetry-plane modeling (#4249).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::{
    feature::non_parametric_base::{
        BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepFaceModel, BrepLumpModel, BrepShellModel,
        BrepSurfaceModel, BrepVertexModel, BrepWireModel, BsplineCurveModel, BsplinePoint3,
        BsplineSurfaceModel,
    },
    surfacing::{
        ContinuityOrder, CvMoveMode, CvWeightEdit, CvWeightTarget, ObjectPivot,
        ProportionalFalloff, ProportionalFalloffConfig, SurfaceBoundaryEdge, SurfacingTransform,
        SymmetryLayerState, SymmetryPlane, enforce_symmetry_plane_continuity,
        mirror_brep_body_across_plane, move_curve_cv, move_hull_column, move_hull_row,
        move_surface_cv,
    },
};
use std::f64::consts::FRAC_PI_2;

fn p3(x: f64, y: f64, z: f64) -> BsplinePoint3 {
    BsplinePoint3 { x, y, z }
}

fn bicubic_half_hood_body() -> BrepBodyModel {
    let mut poles = Vec::with_capacity(16);
    for iu in 0..4 {
        let x = iu as f64 * 3.0;
        // Intentionally slightly perturbed at v=0 (y=0.05) to exercise centerline snap + G2 alignment.
        poles.push(p3(x, 0.05, 1.2));
        poles.push(p3(x + 0.3, 2.0, 1.4));
        poles.push(p3(x + 0.2, 4.5, 0.9));
        poles.push(p3(x, 6.0, 0.0));
    }
    BrepBodyModel {
        solid: false,
        vertices: vec![
            BrepVertexModel {
                position: vec![0.0, -2.0, 0.0],
                associative_id: 0,
            },
            BrepVertexModel {
                position: vec![9.0, -2.0, 0.0],
                associative_id: 0,
            },
        ],
        edges: vec![BrepEdgeModel {
            start_vertex: 0,
            end_vertex: 1,
            associative_id: 0,
            curve: BrepCurveModel {
                kind: "bspline".into(),
                bspline: Some(BsplineCurveModel {
                    degree: 3,
                    poles: vec![
                        p3(0.0, -2.0, 0.0),
                        p3(3.0, -1.5, 0.5),
                        p3(6.0, -2.5, 0.5),
                        p3(9.0, -2.0, 0.0),
                    ],
                    weights: None,
                    knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    periodic: false,
                }),
                ..Default::default()
            },
        }],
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
            wires: vec![BrepWireModel { edges: vec![0] }],
        }],
    }
}

#[test]
fn cv_edits_and_rational_weights_produce_certified_brep_and_round_trip() {
    let base = bicubic_half_hood_body();
    let mut reg = TransientBrepRegistry::new();
    let base_res = reg.create_from_model_definition(&base).expect("base brep");
    assert!(base_res.issues.is_none());
    reg.certify_handle(base_res.handle).expect("base valid");
    let base_metrics = reg
        .surfacing_metrics(base_res.handle)
        .expect("base metrics");

    // 1. NUV CV move with Bell proportional falloff + hull row/column moves + curve CV move + rational weight.
    let cfg = ProportionalFalloffConfig {
        radius: 5.0,
        falloff: ProportionalFalloff::Bell,
    };
    let e1 = move_surface_cv(&base, 0, 1, 1, CvMoveMode::Nuv, [1.2, 0.0, 0.0], Some(cfg))
        .expect("nuv move");
    let e2 = move_hull_row(&e1, 0, 2, CvMoveMode::Xyz, [0.0, 0.0, 0.4], None).expect("hull row");
    let e3 =
        move_hull_column(&e2, 0, 2, CvMoveMode::Slide, [0.0, 0.2, 0.0], None).expect("hull col");
    let e4 = move_curve_cv(&e3, 0, 1, CvMoveMode::Xyz, [0.0, 0.3, 0.6], None).expect("curve cv");
    let edited = CvWeightEdit {
        target: CvWeightTarget::SurfaceCv {
            face_index: 0,
            u_index: 1,
            v_index: 1,
        },
        weight: 2.0,
    }
    .apply(&e4)
    .expect("weight edit");

    // Verify JSON persistence round-trip integrity.
    let json = serde_json::to_string(&edited).expect("serialize");
    let round_tripped: BrepBodyModel = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(round_tripped, edited);

    let edit_res = reg
        .create_from_model_definition(&round_tripped)
        .expect("edited brep");
    assert!(edit_res.issues.is_none());
    assert_eq!(edit_res.stats.faces, 1);
    reg.certify_handle(edit_res.handle).expect("edited valid");
    let edit_metrics = reg
        .surfacing_metrics(edit_res.handle)
        .expect("edit metrics");
    assert!(
        edit_metrics.surface_area > base_metrics.surface_area,
        "crowning CVs should increase surface area ({} vs {})",
        edit_metrics.surface_area,
        base_metrics.surface_area
    );
    assert!(edit_metrics.bbox_max[2] > base_metrics.bbox_max[2]);
}

#[test]
fn pivot_transforms_preserve_brep_validity_and_scale_area_accurately() {
    let base = bicubic_half_hood_body();
    let mut reg = TransientBrepRegistry::new();
    let base_res = reg.create_from_model_definition(&base).expect("base");
    let base_metrics = reg.surfacing_metrics(base_res.handle).expect("metrics");
    let pivot = ObjectPivot::center_of_brep_body(&base).expect("center pivot");

    // Rotate 90 deg about Z through pivot: surface area must remain invariant.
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
    assert!(
        (rot_metrics.surface_area - base_metrics.surface_area).abs() < 1e-4,
        "rotation changed area: {} vs {}",
        rot_metrics.surface_area,
        base_metrics.surface_area
    );

    // Uniform scale 2.0 about pivot: surface area must scale by 4.0x.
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
    assert!(
        (scale_metrics.surface_area - 4.0 * base_metrics.surface_area).abs() < 1e-3,
        "2x scale should quadruple area: {} vs {}",
        scale_metrics.surface_area,
        4.0 * base_metrics.surface_area
    );
}

#[test]
fn symmetry_plane_g2_and_mirror_stitch_into_certified_full_hood() {
    let mut half = bicubic_half_hood_body();
    // Keep surface only for the stitched symmetry check.
    half.edges.clear();
    half.vertices.clear();
    half.lumps = vec![BrepLumpModel {
        shells: vec![BrepShellModel { faces: vec![0] }],
        wires: vec![],
    }];

    let plane = SymmetryPlane::world_xz();
    let mut layer = SymmetryLayerState::new("DefaultLayer", plane.clone());
    layer.set_enabled(true);
    let layer_json = serde_json::to_string(&layer).expect("layer json");
    let layer_rt: SymmetryLayerState = serde_json::from_str(&layer_json).expect("layer rt");
    assert_eq!(layer_rt, layer);

    let aligned = enforce_symmetry_plane_continuity(
        &half,
        0,
        SurfaceBoundaryEdge::VMin,
        &plane,
        ContinuityOrder::G2Curvature,
    )
    .expect("g2 symmetry align");

    let mut reg = TransientBrepRegistry::new();
    let orig_res = reg
        .create_from_model_definition(&aligned)
        .expect("aligned half");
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
    assert!(
        (m_orig.surface_area - m_mir.surface_area).abs() < 1e-5,
        "mirrored area mismatch: {} vs {}",
        m_orig.surface_area,
        m_mir.surface_area
    );
    assert!((m_mir.bbox_min[1] + m_orig.bbox_max[1]).abs() < 1e-4);
    assert!((m_mir.bbox_max[1] + m_orig.bbox_min[1]).abs() < 1e-4);

    // Combine original + mirrored into a single stitched 2-face shell along y = 0.
    let mirrored_model = mirror_brep_body_across_plane(&aligned, &plane).expect("mirror model");
    let stitched = BrepBodyModel {
        solid: false,
        vertices: vec![],
        edges: vec![],
        faces: vec![aligned.faces[0].clone(), mirrored_model.faces[0].clone()],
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
    assert!(
        (m_full.surface_area - 2.0 * m_orig.surface_area).abs() < 1e-4,
        "full hood area should be 2x half: {} vs {}",
        m_full.surface_area,
        2.0 * m_orig.surface_area
    );
}
