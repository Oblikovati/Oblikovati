// SPDX-License-Identifier: GPL-2.0-only
//! Performance profiling and regression tests for:
//! - P2: incremental `features.add` scaling with N single-skin surfacing features
//! - P1: SubD refinement (`catmull_clark_subdivide` + `subd_to_nurbs_patches` + Martensite B-Rep)
//!
//! Refs #4257, #4260.

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::subd::{
    SubdCage, catmull_clark_subdivide, subd_extrude_face, subd_to_nurbs_patches,
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use serde_json::json;
use std::time::Instant;

struct SilentFactory;
impl DocumentObserverFactory for SilentFactory {
    type Observer = SilentObserver;
    fn create(&mut self) -> Result<Self::Observer, String> {
        Ok(SilentObserver)
    }
}

fn test_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

fn patch_sections(index: usize) -> serde_json::Value {
    let x0 = (index as f64) * 50.0;
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let sections: Vec<serde_json::Value> = (0..4)
        .map(|s| {
            let y = (s as f64) * 30.0;
            let pts: Vec<[f64; 3]> = (0..4)
                .map(|j| {
                    let x = x0 + (j as f64) * 10.0;
                    let z = 5.0 * ((j as f64) * 0.5).sin() + 3.0 * ((s as f64) * 0.5).cos();
                    [x, y, z]
                })
                .collect();
            json!({
                "degree": 3,
                "controlPoints": pts,
                "knots": knots,
            })
        })
        .collect();
    json!({ "sections": sections })
}

#[test]
fn p2_incremental_skin_add_scaling_profile() {
    let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(4260);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;

    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);

    let _doc: DocumentInfo = wire_call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: "p2-skins".into(),
            ..Default::default()
        },
    )
    .expect("create part");

    let count = if cfg!(debug_assertions) {
        150usize
    } else {
        300usize
    };
    let t_total = Instant::now();
    let milestones = [1usize, 60, 100, 150, 200, 250, 300];
    for i in 1..=count {
        let t_one = Instant::now();
        let info: FeatureInfo = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "skin".into(),
                args: JsonValue(Some(patch_sections(i))),
            },
        )
        .unwrap_or_else(|e| panic!("skin {i} failed: {e}"));
        assert_eq!(info.name, format!("Skin{i}"));
        let one_ms = t_one.elapsed().as_secs_f64() * 1000.0;
        if milestones.contains(&i) {
            let cum_ms = t_total.elapsed().as_secs_f64() * 1000.0;
            eprintln!("[P2] N={i:3} | last={one_ms:7.2} ms | cumulative={cum_ms:8.2} ms");
        }
    }

    let total_ms = t_total.elapsed().as_secs_f64() * 1000.0;
    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &json!({})).expect("body.list");
    let body_list = bodies.bodies.as_deref().unwrap_or(&[]);
    assert_eq!(body_list.len(), count);
    let budget_ms = if cfg!(debug_assertions) {
        15_000.0
    } else {
        2_500.0
    };
    assert!(
        total_ms < budget_ms,
        "P2 regression: adding {count} single-skin features took {total_ms:.1} ms (budget {budget_ms:.0} ms)"
    );
}

fn eighteen_face_subd_cage() -> SubdCage {
    let mut cage = SubdCage::box_cage(100.0, 100.0, 100.0).expect("box");
    // 6 faces + 3 face extrusions (+4 faces each) = 18 quad faces (closed manifold cage).
    cage = subd_extrude_face(&cage, 1, [0.0, 0.0, 40.0]).expect("extrude +Z");
    cage = subd_extrude_face(&cage, 5, [40.0, 0.0, 0.0]).expect("extrude +X");
    cage = subd_extrude_face(&cage, 3, [0.0, 40.0, 0.0]).expect("extrude +Y");
    assert_eq!(cage.faces.len(), 18);
    cage
}

#[test]
fn p1_subd_refinement_scaling_profile() {
    let cage = eighteen_face_subd_cage();
    let expected = [(1usize, 72usize, 12usize), (2, 288, 228), (3, 1152, 1092)];
    let mut level_ms = [0.0f64; 3];

    for (idx, &(level, exp_refined, exp_patches)) in expected.iter().enumerate() {
        let t0 = Instant::now();
        let refined = catmull_clark_subdivide(&cage, level).expect("subdivide");
        let t_subdiv = t0.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(refined.faces.len(), exp_refined);

        let t1 = Instant::now();
        let conv = subd_to_nurbs_patches(&cage, level).expect("to_nurbs");
        let t_nurbs = t1.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(conv.regular_face_count, exp_patches);

        let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
            FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
        let mut guids = TestGuids(4257);
        let policy = test_policy();
        let mut replay = PartReplayService::with_policy(policy).unwrap();
        let extrude = TestExtrudeAccess(policy);
        let mut registry = TransientBrepRegistry::new();
        let mut factory = SilentFactory;
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        let _doc: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            &CreateDocumentArgs {
                type_: "part".into(),
                name: format!("p1-subd-l{level}"),
                ..Default::default()
            },
        )
        .expect("create part");

        let t2 = Instant::now();
        let _info: FeatureInfo = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "subdSurface".into(),
                args: JsonValue(Some(json!({
                    "vertices": cage.vertices,
                    "faces": cage.faces,
                    "subdivLevels": level,
                }))),
            },
        )
        .expect("add subdSurface");
        let t_full = t2.elapsed().as_secs_f64() * 1000.0;
        level_ms[idx] = t_full;

        let bodies: BodyListResult =
            wire_call(&host, METHOD_BODY_LIST, &json!({})).expect("body.list");
        let body_list = bodies.bodies.as_deref().unwrap_or(&[]);
        assert_eq!(body_list.len(), 1);
        assert_eq!(body_list[0].faces as usize, exp_patches);

        eprintln!(
            "[P1] L={level} | refined_faces={:4} | patches={:4} | subdiv={t_subdiv:7.2} ms | to_nurbs(incl subdiv)={t_nurbs:7.2} ms | full_add={t_full:8.2} ms",
            refined.faces.len(),
            conv.regular_face_count
        );
    }

    let l3_budget_ms = if cfg!(debug_assertions) {
        12_000.0
    } else {
        600.0
    };
    assert!(
        level_ms[2] < l3_budget_ms,
        "P1 regression: SubD L3 on 18-face cage took {:.1} ms (budget {l3_budget_ms:.0} ms)",
        level_ms[2]
    );
    // L3 has 1092/228 = 4.79x as many patches as L2 (vs 22.9x quadratic); allow CI runner jitter.
    let ratio = level_ms[2] / level_ms[1].max(1.0);
    assert!(
        ratio < 10.0,
        "P1 regression: SubD L3/L2 scaling ratio {ratio:.2}x is super-linear (L2={:.1} ms, L3={:.1} ms)",
        level_ms[1],
        level_ms[2]
    );
}

fn grid_patch_sections(ix: usize, iy: usize) -> serde_json::Value {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let sections: Vec<serde_json::Value> = (0..4)
        .map(|s| {
            let y = (iy as f64 + s as f64 / 3.0) * 10.0;
            let pts: Vec<[f64; 3]> = (0..4)
                .map(|j| {
                    let x = (ix as f64 + j as f64 / 3.0) * 10.0;
                    let z = 5.0 * (x * 0.05).sin() + 3.0 * (y * 0.05).cos();
                    [x, y, z]
                })
                .collect();
            json!({ "degree": 3, "controlPoints": pts, "knots": knots })
        })
        .collect();
    json!({ "sections": sections })
}

fn run_with_part<T>(
    seed: u64,
    name: &str,
    f: impl FnOnce(&FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>) -> T,
) -> T {
    let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(seed);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);
    let _doc: DocumentInfo = wire_call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: name.into(),
            ..Default::default()
        },
    )
    .expect("create part");
    f(&host)
}

#[test]
fn g30_incremental_skin_add_800_plus_linear_scaling() {
    run_with_part(4263, "g30-800-skins", |host| {
        let count = if cfg!(debug_assertions) { 200 } else { 800 };
        let half = count / 2;
        let t_total = Instant::now();
        let mut half_ms = 0.0f64;
        for i in 1..=count {
            let info: FeatureInfo = wire_call(
                host,
                METHOD_FEATURES_ADD,
                &AddFeatureArgs {
                    kind: "skin".into(),
                    args: JsonValue(Some(patch_sections(i))),
                },
            )
            .unwrap_or_else(|e| panic!("skin {i} failed: {e}"));
            assert_eq!(info.name, format!("Skin{i}"));
            if i == half {
                half_ms = t_total.elapsed().as_secs_f64() * 1000.0;
            }
        }
        let total_ms = t_total.elapsed().as_secs_f64() * 1000.0;
        let bodies: BodyListResult =
            wire_call(host, METHOD_BODY_LIST, &json!({})).expect("body.list");
        assert_eq!(bodies.bodies.as_deref().unwrap_or(&[]).len(), count);
        let ratio = total_ms / half_ms.max(1.0);
        eprintln!(
            "[G30] N={half} -> {half_ms:.1} ms | N={count} -> {total_ms:.1} ms | ratio={ratio:.2}x"
        );
        let budget_ms = if cfg!(debug_assertions) {
            20_000.0
        } else {
            1_500.0
        };
        assert!(
            total_ms < budget_ms,
            "G30 regression: {count} skins took {total_ms:.1} ms (budget {budget_ms:.0} ms)"
        );
        assert!(
            ratio < 3.2,
            "G30 regression: N={count}/N={half} ratio {ratio:.2}x is super-linear"
        );
    });
}

#[test]
fn g34_multi_patch_stitch_10x10_grid_scaling() {
    run_with_part(4264, "g34-stitch-10x10", |host| {
        let grid = 10usize;
        let mut refs = Vec::with_capacity(grid * grid);
        for iy in 0..grid {
            for ix in 0..grid {
                let info: FeatureInfo = wire_call(
                    host,
                    METHOD_FEATURES_ADD,
                    &AddFeatureArgs {
                        kind: "skin".into(),
                        args: JsonValue(Some(grid_patch_sections(ix, iy))),
                    },
                )
                .expect("grid skin");
                refs.push(info.name);
            }
        }
        let t_stitch = Instant::now();
        let _stitched: FeatureInfo = wire_call(
            host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "stitch".into(),
                args: JsonValue(Some(json!({
                    "surfaceRefs": refs,
                    "tolerance": 0.01,
                    "maintainAsSurface": true,
                }))),
            },
        )
        .expect("stitch 100 skins");
        let stitch_ms = t_stitch.elapsed().as_secs_f64() * 1000.0;
        let bodies: BodyListResult =
            wire_call(host, METHOD_BODY_LIST, &json!({})).expect("body.list");
        let body_list = bodies.bodies.as_deref().unwrap_or(&[]);
        assert_eq!(body_list.len(), 1);
        assert_eq!(body_list[0].faces, 100);
        eprintln!("[G34] 10x10 (100 skins) stitch={stitch_ms:.2} ms | bodies=1 | faces=100");
        let budget_ms = if cfg!(debug_assertions) {
            10_000.0
        } else {
            500.0
        };
        assert!(
            stitch_ms < budget_ms,
            "G34 regression: stitching 100 skins took {stitch_ms:.1} ms (budget {budget_ms:.0} ms)"
        );
    });
}

#[test]
#[ignore = "car-scale 1915-skin and 400-patch stitch benchmark"]
fn g30_car_scale_1915_skins_and_400_patch_stitch_profile() {
    run_with_part(4265, "g30-1915", |host| {
        let t_total = Instant::now();
        for i in 1..=1915usize {
            let t_one = Instant::now();
            let _info: FeatureInfo = wire_call(
                host,
                METHOD_FEATURES_ADD,
                &AddFeatureArgs {
                    kind: "skin".into(),
                    args: JsonValue(Some(patch_sections(i))),
                },
            )
            .unwrap_or_else(|e| panic!("skin {i} failed: {e}"));
            if matches!(i, 400 | 800 | 1200 | 1915) {
                let one_ms = t_one.elapsed().as_secs_f64() * 1000.0;
                let cum_ms = t_total.elapsed().as_secs_f64() * 1000.0;
                eprintln!("[G30-1915] N={i:4} | last={one_ms:7.2} ms | cumulative={cum_ms:9.2} ms");
            }
        }
    });
    for &grid in &[10usize, 14, 20] {
        run_with_part(4266 + grid as u64, &format!("g34-{grid}x{grid}"), |host| {
            for iy in 0..grid {
                for ix in 0..grid {
                    let _info: FeatureInfo = wire_call(
                        host,
                        METHOD_FEATURES_ADD,
                        &AddFeatureArgs {
                            kind: "skin".into(),
                            args: JsonValue(Some(grid_patch_sections(ix, iy))),
                        },
                    )
                    .expect("grid skin");
                }
            }
            let t_stitch = Instant::now();
            let _stitched: FeatureInfo = wire_call(
                host,
                METHOD_FEATURES_ADD,
                &AddFeatureArgs {
                    kind: "stitch".into(),
                    args: JsonValue(Some(
                        json!({ "tolerance": 0.01, "maintainAsSurface": true }),
                    )),
                },
            )
            .expect("stitch grid");
            let stitch_ms = t_stitch.elapsed().as_secs_f64() * 1000.0;
            let bodies: BodyListResult =
                wire_call(host, METHOD_BODY_LIST, &json!({})).expect("body.list");
            let body_list = bodies.bodies.as_deref().unwrap_or(&[]);
            assert_eq!(body_list.len(), 1);
            assert_eq!(body_list[0].faces as usize, grid * grid);
            eprintln!(
                "[G34-NOW] {grid}x{grid} ({:3} skins) | stitch={stitch_ms:8.2} ms | bodies=1 | faces={}",
                grid * grid,
                body_list[0].faces
            );
        });
    }
}
