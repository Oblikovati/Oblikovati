// SPDX-License-Identifier: GPL-2.0-only
//! Regression gate for large-scale display tessellation performance and memory bounds
//! on multi-metre surfacing models (Skin + Rail + Trim; Refs #4251, #4260).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot::empty_snapshot;
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismMeshOptions, PrismResolution,
};
use crate::tests::harness::oblikovati_model::{
    feature::surfacing_feature::{SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingOperation},
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
    surfacing::{
        curves::NurbsCurve3D, primary_surfaces::skin_surface, trim_extend::TrimKeepRegion,
    },
};
use std::time::Instant;

const DISPLAY_MESH: PrismMeshOptions = PrismMeshOptions {
    chord_error: 0.002,
    angular_error: 0.1,
};

fn certified_resolution() -> PrismResolution {
    PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-4,
        angular: 1e-9,
        display_chordal: DISPLAY_MESH.chord_error,
        display_angular: DISPLAY_MESH.angular_error,
        maximum_tolerance: 1e-4,
    }
}

fn car_hood_skin_op() -> SurfacingOperation {
    // 8 curved cross-sections over a ~1600 x 1500 mm hood span.
    let mut sections = Vec::with_capacity(8);
    for ix in 0..8 {
        let u = ix as f64 / 7.0;
        let x = 200.0 + u * 1500.0;
        let crown = 45.0 * (std::f64::consts::PI * u).sin();
        let mut pts = Vec::with_capacity(6);
        for iy in 0..6 {
            let v = iy as f64 / 5.0;
            let y = -750.0 + v * 1500.0;
            let z = 620.0 + crown + 80.0 * (1.0 - (2.0 * v - 1.0).powi(2)) - 110.0 * u;
            pts.push([x, y, z]);
        }
        sections.push(NurbsCurve3D::from_cvs(3, pts, None).expect("hood section curve"));
    }
    SurfacingOperation::Skin {
        sections,
        options: None,
    }
}

fn car_splitter_rail_op() -> SurfacingOperation {
    // 16-pole horseshoe rail (~1900 mm wide) + 12-pole tight-curvature lip profile.
    let rail_pts: Vec<[f64; 3]> = (0..16)
        .map(|i| {
            let t = i as f64 / 15.0;
            let angle = (t - 0.5) * std::f64::consts::PI;
            [560.0 + 760.0 * angle.cos(), 950.0 * angle.sin(), 65.0]
        })
        .collect();
    let rail_1 = NurbsCurve3D::from_cvs(3, rail_pts, None).expect("splitter rail");

    let profile_pts = vec![
        [560.0, -950.0, 65.0],
        [560.5, -951.0, 68.5],
        [558.0, -946.0, 72.0],
        [554.0, -935.0, 70.5],
        [548.0, -918.0, 71.0],
        [540.0, -895.0, 72.5],
        [528.0, -860.0, 78.0],
        [514.0, -815.0, 92.0],
        [502.0, -775.0, 128.0],
        [494.0, -752.0, 180.0],
        [491.0, -745.0, 232.0],
        [490.0, -744.0, 275.0],
    ];
    let profile = NurbsCurve3D::from_cvs(3, profile_pts, None).expect("splitter profile");

    SurfacingOperation::Rail {
        profile,
        more_profiles: Vec::new(),
        rail_1,
        rail_2: None,
        crown: 0.0,
        continuity: None,
        parallel: false,
        shape: Default::default(),
    }
}

fn car_flank_trim_op() -> SurfacingOperation {
    // 6-section curved flank (~2400 x 800 mm) trimmed by a vertical plane.
    let mut sections = Vec::with_capacity(6);
    for ix in 0..6 {
        let u = ix as f64 / 5.0;
        let x = -1200.0 + u * 2400.0;
        let mut pts = Vec::with_capacity(5);
        for iz in 0..5 {
            let v = iz as f64 / 4.0;
            let z = 120.0 + v * 780.0;
            let y =
                840.0 + 75.0 * (std::f64::consts::PI * v).sin() - 35.0 * (2.0 * u - 1.0).powi(2);
            pts.push([x, y, z]);
        }
        sections.push(NurbsCurve3D::from_cvs(3, pts, None).expect("flank section"));
    }
    let base_surface = skin_surface(&sections).expect("flank skin");
    SurfacingOperation::TrimSurface {
        base_surface,
        base_body: None,
        tool: SurfaceTrimTool::Plane {
            origin: [200.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        },
        keep: TrimKeepRegion::KeepInside,
        regions: Default::default(),
    }
}

#[test]
fn multi_metre_car_surfacing_display_mesh_is_fast_and_bounded() {
    let mut history =
        DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).expect("history");
    for (name, op) in [
        ("HoodSkin", car_hood_skin_op()),
        ("SplitterRail", car_splitter_rail_op()),
        ("FlankTrim", car_flank_trim_op()),
    ] {
        let def = SurfacingFeatureDefinition::new(op).expect(name);
        let tok = history.begin(&format!("Create {name}")).expect("begin");
        history
            .edit(&tok, |snapshot, ids| {
                snapshot.create_surfacing_feature(name, def, ids)
            })
            .expect("create_surfacing_feature");
        history.commit(&tok, false).expect("commit");
    }

    let doc: DocumentGuid = "42510000-0000-4000-8000-000000004260".parse().unwrap();
    let mut evaluator = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let evaluated = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .expect("evaluate car surfacing");

    let bodies: Vec<_> = evaluated.ordered_body_outputs().collect();
    assert_eq!(bodies.len(), 3, "expected 3 car surfacing bodies");

    let start = Instant::now();
    let mut total_triangles = 0usize;
    let mut total_outline_segments = 0usize;
    for (_, body) in &bodies {
        let meshes = body
            .named_face_meshes(&history, doc, DISPLAY_MESH)
            .expect("named_face_meshes");
        assert!(!meshes.is_empty(), "expected nonempty face meshes");
        for mesh in &meshes {
            total_triangles += mesh.triangles.len();
            let segments = mesh.boundary_segments();
            assert!(!segments.is_empty(), "expected nonempty face boundary");
            total_outline_segments += segments.len();
        }
        // Verify edge display sampling scales cleanly on multi-metre NURBS edges.
        let keys = body
            .subentity_reference_keys(&history, doc)
            .expect("subentity keys");
        for key in keys {
            let env =
                crate::tests::harness::oblikovati_model::identity::ReferenceEnvelope::decode(&key)
                    .expect("env");
            if env.kind == 2 {
                let segs = body
                    .edge_display_segments(&history, doc, &key, DISPLAY_MESH.chord_error)
                    .expect("edge_display_segments on large NURBS edge");
                assert!(!segs.is_empty(), "expected nonempty edge display segments");
                break;
            }
        }
    }
    let elapsed = start.elapsed();

    assert!(
        (100..=50_000).contains(&total_triangles),
        "expected bounded triangle count in 100..=50000 for 3 multi-metre car surfaces, got {total_triangles}"
    );
    assert!(
        total_outline_segments > 0,
        "expected nonempty boundary outline segments"
    );

    #[cfg(debug_assertions)]
    let max_secs = 2.0;
    #[cfg(not(debug_assertions))]
    let max_secs = 0.5;
    assert!(
        elapsed.as_secs_f64() < max_secs,
        "multi-metre car display tessellation took {:.3}s (limit {max_secs:.1}s, {total_triangles} tris)",
        elapsed.as_secs_f64()
    );
}
