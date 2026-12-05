// SPDX-License-Identifier: GPL-2.0-only
//! Persistence, undo/redo, suppress/unsuppress, and construction-plane promotion tests
//! for first-class M49 `Surfacing` features (#4251, #4261).

use oblikovati_model::{
    feature::{
        AuthoredFeature,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
        work_plane::WorkPlaneDefinition,
    },
    history::{DocumentEditHistory, DocumentSnapshot, HistoryError},
    identity::RecipeIdAllocator,
    parameter::ParameterCollection,
    surfacing::{ConstructionPlaneAid, NurbsCurve3D},
    units::UnitsOfMeasure,
};
use oblikovati_persistence::package::DocumentPackage;

fn base_package() -> DocumentPackage {
    DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\nmodel: {}\n").unwrap()
}

fn empty_snapshot() -> DocumentSnapshot {
    DocumentSnapshot {
        work_geometry: Default::default(),
        sketches: Default::default(),
        attributes: Default::default(),
        attachments: Default::default(),
        interests: Default::default(),
        resources: Default::default(),
        assets: Default::default(),
        model_states: None,
        ipart_factory: None,
        assembly: None,
        drawing: None,
        body_names: Default::default(),
        origin_visibility: Default::default(),
        export_objects: Default::default(),
        design_views: Default::default(),
        part_design_views: None,
        sketch_settings: None,
        parameters: ParameterCollection::new(UnitsOfMeasure::default()),
        properties: Default::default(),
    }
}

#[test]
fn surfacing_features_and_promoted_construction_plane_round_trip_in_opd_with_undo_redo() {
    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();

    let skin_def = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
        sections: vec![
            NurbsCurve3D::line([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]),
            NurbsCurve3D::line([0.0, 3.0, 0.0], [4.0, 3.0, 0.0]),
        ],
        options: None,
    })
    .unwrap();
    let plane_def = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
        origin: [0.0, 0.0, 1.0],
        u_axis: [1.0, 0.0, 0.0],
        v_axis: [0.0, 1.0, 0.0],
        width: 5.0,
        height: 2.0,
        degree: None,
        spans: None,
    })
    .unwrap();

    // Promote a 3-point ConstructionPlaneAid into a persisted WorkPlaneDefinition.
    let cplane = ConstructionPlaneAid::from_three_points(
        "cplane#1",
        [0.0, 0.0, 2.0],
        [1.0, 0.0, 2.0],
        [0.0, 1.0, 2.0],
    )
    .unwrap();
    let promoted_wp: WorkPlaneDefinition = cplane.to_work_plane_definition();

    let tok1 = history.begin("Create Skin1").unwrap();
    let skin_id = history
        .edit(&tok1, |snapshot, ids| {
            snapshot.create_surfacing_feature("Skin1", skin_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok1, false).unwrap();

    let tok2 = history.begin("Create PrimitivePlane1").unwrap();
    let plane_id = history
        .edit(&tok2, |snapshot, ids| {
            snapshot.create_surfacing_feature("PrimitivePlane1", plane_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok2, false).unwrap();

    let tok3 = history.begin("Promote cplane#1").unwrap();
    let wp_id = history
        .edit(&tok3, |snapshot, ids| {
            let id = ids.allocate_feature()?;
            snapshot
                .work_geometry
                .append(AuthoredFeature::work_plane(
                    id,
                    "Work Plane1",
                    promoted_wp.clone(),
                ))
                .unwrap();
            Ok::<_, HistoryError>(id)
        })
        .unwrap();
    history.commit(&tok3, false).unwrap();

    let find_name = |history: &DocumentEditHistory, id| {
        history
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.id() == id)
            .unwrap()
            .name()
            .to_string()
    };
    let is_suppressed = |history: &DocumentEditHistory, id| {
        history
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.id() == id)
            .unwrap()
            .suppressed()
    };

    assert_eq!(history.snapshot().work_geometry.features().len(), 3);
    assert_eq!(find_name(&history, skin_id), "Skin1");
    assert_eq!(find_name(&history, plane_id), "PrimitivePlane1");
    assert_eq!(find_name(&history, wp_id), "Work Plane1");

    // Verify undo/redo preserves exact surfacing history.
    assert!(history.undo().is_ok());
    assert_eq!(history.snapshot().work_geometry.features().len(), 2);
    assert!(history.redo().is_ok());
    assert_eq!(history.snapshot().work_geometry.features().len(), 3);

    // Verify suppress/unsuppress works on surfacing features.
    let tok_sup = history.begin("Suppress Skin1").unwrap();
    history
        .edit(&tok_sup, |snapshot, _| {
            snapshot
                .work_geometry
                .set_suppressed(skin_id, true)
                .unwrap();
            Ok::<_, HistoryError>(())
        })
        .unwrap();
    history.commit(&tok_sup, false).unwrap();
    assert!(is_suppressed(&history, skin_id));

    let tok_unsup = history.begin("Unsuppress Skin1").unwrap();
    history
        .edit(&tok_unsup, |snapshot, _| {
            snapshot
                .work_geometry
                .set_suppressed(skin_id, false)
                .unwrap();
            Ok::<_, HistoryError>(())
        })
        .unwrap();
    history.commit(&tok_unsup, false).unwrap();
    assert!(!is_suppressed(&history, skin_id));

    // Verify .opd DocumentPackage encode/decode round-trip (program v98, source v88).
    let program = &history.snapshot().work_geometry;
    let part_recipe = program.part_recipe().unwrap();
    assert_eq!(part_recipe.version, 98);
    assert_eq!(part_recipe.features[0].definition.version, 88);

    let captured = base_package().with_work_planes(program, 10).unwrap();
    let encoded = captured.encode().unwrap();
    let decoded = DocumentPackage::decode(&encoded).unwrap();
    let restored = decoded.restore_work_planes().unwrap();
    assert!(program.same_work_plane_recipe(&restored.program));
    let PartFeatureDefinition::Surfacing(restored_skin) =
        restored.program.features()[0].definition()
    else {
        panic!("expected restored Surfacing feature for Skin1");
    };
    assert_eq!(restored_skin.as_ref(), &skin_def);
}

#[test]
fn step7b_remaining_surfacing_features_round_trip_in_opd() {
    use oblikovati_model::{
        feature::surfacing_feature::{SubdEdgeCrease, SurfaceTrimTool},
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

    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).expect("plane");
    let sa = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sa");
    let sb = primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sb");
    let trimmed = trim_surface_with_uv_loop(
        &base,
        &[[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
        TrimKeepRegion::KeepInside,
    )
    .expect("trimmed");
    let cubic = |x0: f64| {
        let mut grid = vec![vec![[0.0; 3]; 4]; 4];
        for (iu, row) in grid.iter_mut().enumerate() {
            for (iv, pt) in row.iter_mut().enumerate() {
                *pt = [x0 + 3.0 * (iu as f64 / 3.0), 4.0 * (iv as f64 / 3.0), 0.0];
            }
        }
        let k = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        NurbsSurfacePatch::new(3, 3, k.clone(), k, grid, None).expect("cubic")
    };
    let mut noisy = cubic(0.0);
    noisy.cv_grid[1][1][2] = 0.5;
    let cage = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box cage");

    let ops = vec![
        (
            "SurfaceFillet1",
            SurfacingOperation::SurfaceFillet {
                spec: Box::new(SurfaceFilletSpec {
                    surface_a: sa,
                    surface_b: sb,
                    mode: SurfaceFilletMode::Circular,
                    radius: 1.0,
                    radius_law: None,
                    form_factor: 1.0,
                    continuity: ContinuityOrder::G1Tangent,
                    trim_type: FilletTrimType::Automatic,
                    flip_normal_a: false,
                    flip_normal_b: true,
                    u_samples: 9,
                }),
            },
        ),
        (
            "TrimSurface1",
            SurfacingOperation::TrimSurface {
                base_surface: base.clone(),
                base_body: None,
                tool: SurfaceTrimTool::UvLoop {
                    uv_loop: vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
                },
                keep: TrimKeepRegion::KeepInside,
            },
        ),
        (
            "UntrimSurface1",
            SurfacingOperation::UntrimSurface {
                body: Box::new(trimmed),
                face_index: 0,
            },
        ),
        (
            "ExtendSurface1",
            SurfacingOperation::ExtendSurface {
                base_surface: base.clone(),
                edge: SurfaceBoundaryEdge::UMax,
                distance: Some(2.0),
                percent: None,
                mode: ExtendMode::Linear,
                merge: false,
            },
        ),
        (
            "AlignSurface1",
            SurfacingOperation::AlignSurface {
                master_surface: cubic(0.0),
                master_edge: SurfaceBoundaryEdge::UMax,
                slave_surface: cubic(3.2),
                slave_edge: SurfaceBoundaryEdge::UMin,
                continuity: ContinuityOrder::G2Curvature,
                gap: None,
                options: None,
            },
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
        ),
        (
            "FairSurface1",
            SurfacingOperation::FairSurface {
                base_surface: noisy,
                smoothing_factor: 0.5,
                iterations: 5,
                lock_boundary: true,
                smooth_u: true,
                smooth_v: true,
                edge_influence: 1.0,
            },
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
        ),
    ];

    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();
    let mut defs = Vec::new();
    for (name, op) in ops {
        let def = SurfacingFeatureDefinition::new(op).unwrap();
        let tok = history.begin(&format!("Create {name}")).unwrap();
        history
            .edit(&tok, |snapshot, ids| {
                snapshot.create_surfacing_feature(name, def.clone(), ids)
            })
            .unwrap();
        history.commit(&tok, false).unwrap();
        defs.push((name, def));
    }

    let program = &history.snapshot().work_geometry;
    let captured = base_package().with_work_planes(program, 20).unwrap();
    let encoded = captured.encode().unwrap();
    let decoded = DocumentPackage::decode(&encoded).unwrap();
    let restored = decoded.restore_work_planes().unwrap();
    assert!(program.same_work_plane_recipe(&restored.program));
    assert_eq!(restored.program.features().len(), defs.len());
    for (idx, (expected_name, expected_def)) in defs.iter().enumerate() {
        let feature = &restored.program.features()[idx];
        assert_eq!(feature.name(), *expected_name);
        let PartFeatureDefinition::Surfacing(restored_def) = feature.definition() else {
            panic!("expected Surfacing feature for {expected_name}");
        };
        assert_eq!(restored_def.as_ref(), expected_def);
    }
}

#[test]
fn curve_deform_and_mesh_surfacing_features_round_trip_in_opd() {
    use oblikovati_model::{
        feature::surfacing_feature::{SurfacingCurveKind, SurfacingDeformKind, SurfacingMeshKind},
        surfacing::{mesh::TriangleMesh, primary_surfaces::primitive_plane},
    };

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

    let ops = vec![
        (
            "CvCurve1",
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::CvCurve,
                curve: curve.clone(),
            },
        ),
        (
            "BlendCurve1",
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::BlendCurve,
                curve,
            },
        ),
        (
            "LatticeFfd1",
            SurfacingOperation::DeformSurface {
                kind: SurfacingDeformKind::LatticeFfd,
                base_surface: base.clone(),
                magnitude: 0.75,
                axis: 0,
                range_min: 0.0,
                range_max: 1.0,
                lattice_counts: None,
            },
        ),
        (
            "BendDeform1",
            SurfacingOperation::DeformSurface {
                kind: SurfacingDeformKind::Bend,
                base_surface: base,
                magnitude: 20.0,
                axis: 0,
                range_min: 0.0,
                range_max: 1.0,
                lattice_counts: None,
            },
        ),
        (
            "MeshSmooth1",
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::MeshSmooth,
                mesh: mesh.clone(),
                iterations: 2,
                factor: 0.5,
            },
        ),
        (
            "FitNurbsFromMesh1",
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::FitNurbsFromMesh,
                mesh,
                iterations: 3,
                factor: 3.0,
            },
        ),
    ];

    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();
    let mut defs = Vec::new();
    for (name, op) in ops {
        let def = SurfacingFeatureDefinition::new(op).unwrap();
        let tok = history.begin(&format!("Create {name}")).unwrap();
        history
            .edit(&tok, |snapshot, ids| {
                snapshot.create_surfacing_feature(name, def.clone(), ids)
            })
            .unwrap();
        history.commit(&tok, false).unwrap();
        defs.push((name, def));
    }

    let program = &history.snapshot().work_geometry;
    let captured = base_package().with_work_planes(program, 30).unwrap();
    let encoded = captured.encode().unwrap();
    let decoded = DocumentPackage::decode(&encoded).unwrap();
    let restored = decoded.restore_work_planes().unwrap();
    assert!(program.same_work_plane_recipe(&restored.program));
    assert_eq!(restored.program.features().len(), defs.len());
    for (idx, (expected_name, expected_def)) in defs.iter().enumerate() {
        let feature = &restored.program.features()[idx];
        assert_eq!(feature.name(), *expected_name);
        let PartFeatureDefinition::Surfacing(restored_def) = feature.definition() else {
            panic!("expected Surfacing feature for {expected_name}");
        };
        assert_eq!(restored_def.as_ref(), expected_def);
    }
}
