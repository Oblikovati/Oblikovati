// SPDX-License-Identifier: GPL-2.0-only
//! Real-kernel Martensite feature-replay certification for M49 Step 7B remaining Class-A
//! surfacing features (`SurfaceFillet`, `TrimSurface`, `UntrimSurface`, `ExtendSurface`,
//! `AlignSurface`, `RebuildSurface`, `FairSurface`, `SubdSurface`; #4252, #4253, #4254, #4257, #4261).

use crate::document_snapshot::empty_snapshot;
use oblikovati_martensite::{CertifiedNamedSolidEvaluator, NamedSolid, PrismResolution};
use oblikovati_model::{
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
            50.0,
            85.0,
        ),
        (
            "TrimSurface1",
            SurfacingOperation::TrimSurface {
                base_surface: base.clone(),
                tool: SurfaceTrimTool::UvLoop {
                    uv_loop: vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
                },
                keep: TrimKeepRegion::KeepInside,
            },
            3.9,
            4.1,
        ),
        (
            "UntrimSurface1",
            SurfacingOperation::UntrimSurface {
                body: Box::new(trimmed_body),
                face_index: 0,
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
        assert!(body.is_surface(), "{name}: expected surface body");
        let area = total_surface_area_cm2(body, &history, doc);
        assert!(
            (min_area..=max_area).contains(&area),
            "{name}: surface area {area:.4} cm^2 outside expected [{min_area}, {max_area}]"
        );
    }
}
