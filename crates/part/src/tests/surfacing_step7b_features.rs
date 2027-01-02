// SPDX-License-Identifier: GPL-2.0-only
//! Real-kernel Martensite feature-replay certification for M49 Step 7B remaining Class-A
//! surfacing features (`SurfaceFillet`, `TrimSurface`, `UntrimSurface`, `ExtendSurface`,
//! `AlignSurface`, `RebuildSurface`, `FairSurface`, `SubdSurface`; #4252, #4253, #4254, #4257, #4261).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot::empty_snapshot;
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, NamedSolid, PrismResolution,
};
use crate::tests::harness::oblikovati_model::{
    feature::surfacing_feature::{
        SubdEdgeCrease, SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingOperation,
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
    surfacing::{
        ContinuityOrder,
        fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec},
        primary_surfaces::{NurbsSurfacePatch, primitive_plane},
        subd::SubdCage,
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{ExtendMode, TrimKeepRegion, trim_surface_with_uv_loop},
    },
};
use std::collections::BTreeMap;

fn certified_resolution() -> PrismResolution {
    PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    }
}

fn total_surface_area_cm2(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    doc: DocumentGuid,
) -> f64 {
    body.face_reference_keys(history, doc)
        .expect("face_reference_keys")
        .iter()
        .map(|key| body.face_area(history, doc, key).expect("face_area"))
        .sum()
}

fn cubic_plane(x_offset: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            *pt = [
                x_offset + 3.0 * (iu as f64 / 3.0),
                4.0 * (iv as f64 / 3.0),
                0.0,
            ];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("cubic plane")
}

#[test]
fn m49_step7b_all_remaining_surfacing_features_evaluate_to_certified_named_surface_bodies() {
    let doc: DocumentGuid = "00000000-0000-4000-8000-000000007b01".parse().unwrap();
    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();

    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).expect("plane");
    let sa = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sa");
    let sb = primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sb");
    let trimmed_body = trim_surface_with_uv_loop(
        &base,
        &[[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
        TrimKeepRegion::KeepInside,
    )
    .expect("trimmed_body");
    let mut noisy = cubic_plane(0.0);
    noisy.cv_grid[1][1][2] = 0.6;
    let cage = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box cage");

    let cases: Vec<(&str, SurfacingOperation, f64, f64)> = vec![
        (
            "SurfaceFillet1",
            SurfacingOperation::SurfaceFillet {
                spec: Box::new(SurfaceFilletSpec {
                    contact: None,
                    surface_a: sa,
                    surface_b: sb,
                    mode: SurfaceFilletMode::Circular,
                    radius: 1.0,
                    radius_law: None,
                    size: Default::default(),
                    curvature_side: Default::default(),
                    crown: Default::default(),
                    spans: Default::default(),
                    form_factor: 1.0,
                    continuity: ContinuityOrder::G1Tangent,
                    trim_type: FilletTrimType::Automatic,
                    flip_normal_a: false,
                    flip_normal_b: true,
                    u_samples: 9,
                }),
            },
            50.0,
            85.0,
        ),
        (
            "TrimSurface1",
            SurfacingOperation::TrimSurface {
                base_surface: base.clone(),
                base_body: None,
                tool: SurfaceTrimTool::UvLoop {
                    uv_loop: vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
                },
                keep: TrimKeepRegion::KeepInside,
                regions: Default::default(),
            },
            3.9,
            4.1,
        ),
        (
            "UntrimSurface1",
            SurfacingOperation::UntrimSurface {
                body: Box::new(trimmed_body),
                face_index: 0,
                last_only: false,
            },
            15.9,
            16.1,
        ),
        (
            "ExtendSurface1",
            SurfacingOperation::ExtendSurface {
                base_surface: base.clone(),
                edge: SurfaceBoundaryEdge::UMax,
                distance: Some(2.0),
                percent: None,
                mode: ExtendMode::Linear,
                merge: true,
            },
            23.9,
            24.1,
        ),
        (
            "AlignSurface1",
            SurfacingOperation::AlignSurface {
                master_surface: cubic_plane(0.0),
                master_edge: SurfaceBoundaryEdge::UMax,
                slave_surface: cubic_plane(3.2),
                slave_edge: SurfaceBoundaryEdge::UMin,
                continuity: ContinuityOrder::G2Curvature,
                gap: None,
                options: None,
            },
            11.0,
            14.0,
        ),
        (
            "RebuildSurface1",
            SurfacingOperation::RebuildSurface {
                base_surface: base,
                u_degree: 3,
                v_degree: 3,
                u_spans: 2,
                v_spans: 2,
                non_rational: false,
                max_deviation: None,
            },
            15.9,
            16.1,
        ),
        (
            "FairSurface1",
            SurfacingOperation::FairSurface {
                base_surface: noisy,
                smoothing_factor: 0.5,
                iterations: 8,
                lock_boundary: true,
                smooth_u: true,
                smooth_v: true,
                edge_influence: 1.0,
            },
            11.5,
            13.5,
        ),
        (
            "SubdSurface1",
            SurfacingOperation::SubdSurface {
                vertices: cage.vertices,
                faces: cage.faces,
                subdiv_levels: 2,
                edge_creases: vec![SubdEdgeCrease {
                    v0: 0,
                    v1: 1,
                    sharpness: 0.5,
                }],
                vertex_creases: BTreeMap::new(),
            },
            10.0,
            96.0,
        ),
    ];

    let mut feature_ids = Vec::new();
    for (name, op, min_area, max_area) in cases {
        let def = SurfacingFeatureDefinition::new(op)
            .unwrap_or_else(|e| panic!("{name}: construction failed: {e}"));
        let tok = history.begin(&format!("Create {name}")).unwrap();
        let id = history
            .edit(&tok, |snapshot, ids| {
                snapshot.create_surfacing_feature(name, def, ids)
            })
            .unwrap();
        history.commit(&tok, false).unwrap();
        feature_ids.push((name, id, min_area, max_area));
    }

    let mut eval = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let part = history
        .snapshot()
        .evaluate_part_features(&mut eval)
        .expect("evaluate all Step 7B surfacing features");

    for (name, id, min_area, max_area) in feature_ids {
        let body = part
            .body(id)
            .unwrap_or_else(|| panic!("{name}: expected evaluated NamedSolid body"));
        // The cage of SubdSurface1 is closed, thus its surface contains a volume.
        let is_closed = name == "SubdSurface1";
        assert_eq!(body.is_surface(), !is_closed, "{name}: type of the body");
        let area = total_surface_area_cm2(body, &history, doc);
        assert!(
            (min_area..=max_area).contains(&area),
            "{name}: surface area {area:.4} cm^2 outside expected [{min_area}, {max_area}]"
        );
    }
}

#[test]
fn curve3d_evaluates_as_zero_face_wire_and_deform_mesh_evaluate_as_certified_surfaces() {
    use crate::tests::harness::oblikovati_model::{
        feature::surfacing_feature::{SurfacingCurveKind, SurfacingDeformKind, SurfacingMeshKind},
        surfacing::{NurbsCurve3D, mesh::TriangleMesh},
    };

    let doc: DocumentGuid = "00000000-0000-4000-8000-000000007b03".parse().unwrap();
    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();

    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [2.0, 0.0, 1.0],
            [3.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curve");
    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).expect("plane");
    let mut vertices = Vec::new();
    for iy in 0..4 {
        for ix in 0..4 {
            vertices.push([ix as f64, iy as f64, 0.1 * ((ix + iy) as f64).sin()]);
        }
    }
    let mut triangles = Vec::new();
    for iy in 0..3 {
        for ix in 0..3 {
            let a = iy * 4 + ix;
            triangles.push([a, a + 1, a + 5]);
            triangles.push([a, a + 5, a + 4]);
        }
    }
    let mesh = TriangleMesh {
        vertices,
        triangles,
    };

    let curve_def = SurfacingFeatureDefinition::new(SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::CvCurve,
        curve,
    })
    .unwrap();
    let deform_def = SurfacingFeatureDefinition::new(SurfacingOperation::DeformSurface {
        kind: SurfacingDeformKind::Bend,
        base_surface: base,
        magnitude: 20.0,
        axis: 0,
        axis_origin: None,
        range_min: 0.0,
        range_max: 1.0,
        lattice_counts: None,
    })
    .unwrap();
    let mesh_def = SurfacingFeatureDefinition::new(SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::MeshSmooth,
        mesh,
        iterations: 2,
        factor: 0.5,
        inputs: Default::default(),
    })
    .unwrap();

    let mut add_feat = |name: &str, def: SurfacingFeatureDefinition| {
        let tok = history.begin(&format!("Create {name}")).unwrap();
        let id = history
            .edit(&tok, |snapshot, ids| {
                snapshot.create_surfacing_feature(name, def, ids)
            })
            .unwrap();
        history.commit(&tok, false).unwrap();
        id
    };
    let curve_id = add_feat("CvCurve1", curve_def);
    let deform_id = add_feat("BendDeform1", deform_def);
    let mesh_id = add_feat("MeshSmooth1", mesh_def);

    let mut eval = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let part = history
        .snapshot()
        .evaluate_part_features(&mut eval)
        .expect("evaluate Curve3D + DeformSurface + MeshSurface");

    let curve_body = part.body(curve_id).expect("CvCurve1 evaluated body");
    let curve_faces = curve_body
        .face_reference_keys(&history, doc)
        .expect("CvCurve1 face_reference_keys");
    assert!(
        curve_faces.is_empty(),
        "Curve3D must evaluate to a 0-face wire body, not a surface ribbon"
    );
    let curve_edges = curve_body
        .edge_reference_keys(&history, doc)
        .expect("CvCurve1 edge_reference_keys");
    assert!(
        !curve_edges.is_empty(),
        "Curve3D must produce at least 1 3D NURBS edge"
    );

    let deform_body = part.body(deform_id).expect("BendDeform1 evaluated body");
    assert!(deform_body.is_surface());
    assert!(total_surface_area_cm2(deform_body, &history, doc) > 10.0);

    let mesh_body = part.body(mesh_id).expect("MeshSmooth1 evaluated body");
    assert!(mesh_body.is_surface());
    assert!(total_surface_area_cm2(mesh_body, &history, doc) > 5.0);
}

#[test]
fn s24_trim_divide_and_s1_s3_cube_and_caps_pass_certified_brep_evaluation() {
    let doc: DocumentGuid = "00000000-0000-4000-8000-000000007b02".parse().unwrap();
    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();
    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).expect("plane");

    let cases: Vec<(&str, SurfacingOperation, f64, f64)> = vec![
        (
            "TrimDivide1",
            SurfacingOperation::TrimSurface {
                base_surface: base,
                base_body: None,
                tool: SurfaceTrimTool::UvLoop {
                    uv_loop: vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
                },
                keep: TrimKeepRegion::Divide,
                regions: Default::default(),
            },
            15.9,
            16.1,
        ),
        (
            "PrimitiveCube1",
            SurfacingOperation::PrimitiveCube {
                origin: [0.0; 3],
                size_x: 2.0,
                size_y: 2.0,
                size_z: 2.0,
                degree: None,
                spans: None,
            },
            23.9,
            24.1,
        ),
        (
            "CappedCylinder1",
            SurfacingOperation::PrimitiveCylinder {
                origin: [0.0; 3],
                axis: [0.0, 0.0, 1.0],
                radius: 1.0,
                height: 2.0,
                degree: None,
                spans: None,
                sweep: None,
                caps: Some(2),
            },
            // Lateral 2*pi*1*2 = 12.566 + 2 caps 2*pi*1^2 = 6.283 => 18.8496
            18.7,
            19.0,
        ),
        (
            "CappedCone1",
            SurfacingOperation::PrimitiveCone {
                origin: [0.0; 3],
                axis: [0.0, 0.0, 1.0],
                bottom_radius: 1.0,
                top_radius: 0.5,
                height: 2.0,
                degree: None,
                spans: None,
                sweep: None,
                caps: Some(2),
            },
            13.0,
            14.2,
        ),
    ];

    let mut feature_ids = Vec::new();
    for (name, op, min_area, max_area) in cases {
        let def = SurfacingFeatureDefinition::new(op)
            .unwrap_or_else(|e| panic!("{name}: construction failed: {e}"));
        let tok = history.begin(&format!("Create {name}")).unwrap();
        let id = history
            .edit(&tok, |snapshot, ids| {
                snapshot.create_surfacing_feature(name, def, ids)
            })
            .unwrap();
        history.commit(&tok, false).unwrap();
        feature_ids.push((name, id, min_area, max_area));
    }

    let mut eval = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let part = history
        .snapshot()
        .evaluate_part_features(&mut eval)
        .expect("evaluate S24 Trim Divide + S1 Cube + S3 Caps");

    for (name, id, min_area, max_area) in feature_ids {
        let body = part
            .body(id)
            .unwrap_or_else(|| panic!("{name}: expected evaluated NamedSolid body"));
        assert!(body.is_surface(), "{name}: expected surface body");
        let area = total_surface_area_cm2(body, &history, doc);
        assert!(
            (min_area..=max_area).contains(&area),
            "{name}: surface area {area:.4} cm^2 outside [{min_area}, {max_area}]"
        );
    }
}
