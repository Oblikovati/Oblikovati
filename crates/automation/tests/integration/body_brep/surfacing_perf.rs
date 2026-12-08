// SPDX-License-Identifier: GPL-2.0-only
//! Profiling & performance regression tests for surfacing geometry creation, `body.rangeBox`,
//! and `body.calculateFacets` (P4, Refs #4251, #4260).

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::NurbsCurve3D;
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

fn clamped_uniform_knots(poles: usize, degree: usize) -> Vec<f64> {
    let mut knots = vec![0.0; degree + 1];
    let interior = poles.saturating_sub(degree + 1);
    for i in 1..=interior {
        knots.push(i as f64 / (interior + 1) as f64);
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

fn curve_json(degree: usize, pts: Vec<[f64; 3]>) -> serde_json::Value {
    let knots = clamped_uniform_knots(pts.len(), degree);
    json!({
        "degree": degree,
        "controlPoints": pts,
        "knots": knots,
    })
}

fn canopy_sections(
    stations: usize,
    cvs_per_station: usize,
    x_offset: f64,
) -> Vec<serde_json::Value> {
    (0..stations)
        .map(|s| {
            let t = s as f64 / (stations - 1) as f64;
            let x = x_offset + t * 2300.0;
            let half_w = 380.0 + 180.0 * (std::f64::consts::PI * t).sin();
            let z_crown = 600.0 + 400.0 * (std::f64::consts::PI * t).sin();
            let pts: Vec<[f64; 3]> = (0..cvs_per_station)
                .map(|j| {
                    let u = j as f64 / (cvs_per_station - 1) as f64;
                    let ang = std::f64::consts::PI * u;
                    let y = half_w * ang.cos();
                    let z = 600.0 + (z_crown - 600.0) * ang.sin();
                    [x, y, z]
                })
                .collect();
            curve_json(3, pts)
        })
        .collect()
}

fn splitter_rail_and_profile() -> (serde_json::Value, serde_json::Value, serde_json::Value) {
    let rail_pts: Vec<[f64; 3]> = (0..24)
        .map(|i| {
            let t = i as f64 / 23.0;
            let ang = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * t;
            [560.0 + 760.0 * ang.cos(), 955.0 * ang.sin(), 65.5]
        })
        .collect();
    let rail2_pts: Vec<[f64; 3]> = (0..27)
        .map(|i| {
            let t = i as f64 / 26.0;
            let ang = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * t;
            [550.0 + 550.0 * ang.cos(), 608.0 * ang.sin(), 270.0]
        })
        .collect();
    let p0 = rail_pts[0];
    let p1 = rail2_pts[0];
    let profile_pts: Vec<[f64; 3]> = (0..15)
        .map(|i| {
            let u = i as f64 / 14.0;
            [
                p0[0] + (p1[0] - p0[0]) * u,
                p0[1] + (p1[1] - p0[1]) * u,
                p0[2] + (p1[2] - p0[2]) * (u * u),
            ]
        })
        .collect();
    (
        curve_json(3, rail_pts),
        curve_json(3, rail2_pts),
        curve_json(3, profile_pts),
    )
}

#[test]
fn surfacing_car_workload_profile_and_perf_guard() {
    let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(4251);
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
            name: "perf-car".into(),
            ..Default::default()
        },
    )
    .expect("create part");

    let add = |label: &str, kind: &str, args: serde_json::Value| -> (FeatureInfo, f64) {
        let t0 = Instant::now();
        let info: FeatureInfo = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: kind.into(),
                args: JsonValue(Some(args)),
            },
        )
        .unwrap_or_else(|e| panic!("{label} ({kind}) failed: {e}"));
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        eprintln!("[PERF] add {label:<22} ({kind:<14}): {ms:7.2} ms");
        (info, ms)
    };

    let t_total = Instant::now();
    // 1..10: 10 planar/curved skins to test scaling with N
    let mut skin_ms = Vec::new();
    for i in 0..10 {
        let z = (i as f64) * 50.0;
        let (_, ms) = add(
            &format!("skin_small_{i}"),
            "skin",
            json!({
                "sections": [
                    curve_json(3, vec![[0.0, 0.0, z], [100.0, 0.0, z + 5.0], [200.0, 0.0, z + 5.0], [300.0, 0.0, z]]),
                    curve_json(3, vec![[0.0, 100.0, z], [100.0, 100.0, z + 15.0], [200.0, 100.0, z + 15.0], [300.0, 100.0, z]]),
                    curve_json(3, vec![[0.0, 200.0, z], [100.0, 200.0, z + 5.0], [200.0, 200.0, z + 5.0], [300.0, 200.0, z]]),
                ]
            }),
        );
        skin_ms.push(ms);
    }

    // 11: Large 18x23 canopy skin (like car-canopy-01-skin)
    let (canopy, _) = add(
        "canopy_18x23",
        "skin",
        json!({ "sections": canopy_sections(18, 23, -1890.0) }),
    );
    // 12-13: Two chained extends on canopy
    let (ext1, _) = add(
        "extend_canopy_vMax",
        "extendSurface",
        json!({
            "bodyRefs": [{"kind": "surfaceBody", "feature": canopy.name}],
            "edge": "vMax",
            "distance": 16.0
        }),
    );
    let (_ext2, _) = add(
        "extend_canopy_vMin",
        "extendSurface",
        json!({
            "bodyRefs": [{"kind": "surfaceBody", "feature": ext1.name}],
            "edge": "vMin",
            "distance": 6.0
        }),
    );

    // 14-15: Monorail + Birail splitter (like car-splitter-01/02)
    let (rail1, rail2, profile) = splitter_rail_and_profile();
    let (_mono, _) = add(
        "splitter_monorail",
        "rail",
        json!({ "profile": profile, "rail1": rail1 }),
    );
    let (_bi, _) = add(
        "splitter_birail",
        "rail",
        json!({ "profile": profile, "rail1": rail1, "rail2": rail2 }),
    );

    // 16-17: Flank 11x21 skin + 20-point UV loop trim
    let (flank, _) = add(
        "flank_11x21",
        "skin",
        json!({ "sections": canopy_sections(11, 21, -300.0) }),
    );
    let (_trim, _) = add(
        "trim_flank_arch",
        "trimSurface",
        json!({
            "bodyRefs": [{"kind": "surfaceBody", "feature": flank.name}],
            "tool": {
                "kind": "uvLoop",
                "params": {
                    "uvLoop": [
                        [0.0, 0.0], [0.0, 0.25], [0.5, 0.3], [0.7, 0.45],
                        [0.7, 0.55], [0.5, 0.7], [0.0, 0.75], [0.0, 1.0],
                        [1.0, 1.0], [1.0, 0.0]
                    ]
                }
            },
            "keep": "keepInside"
        }),
    );

    // 18: Surface fillet between two perpendicular patches
    let patch_a = json!({
        "uDegree": 1, "vDegree": 1,
        "uKnots": [0, 0, 1, 1], "vKnots": [0, 0, 1, 1],
        "cvGrid": [[[0, 0, 0], [0, 100, 0]], [[100, 0, 0], [100, 100, 0]]]
    });
    let patch_b = json!({
        "uDegree": 1, "vDegree": 1,
        "uKnots": [0, 0, 1, 1], "vKnots": [0, 0, 1, 1],
        "cvGrid": [[[0, 0, 0], [0, 100, 0]], [[0, 0, 100], [0, 100, 100]]]
    });
    let (_fillet, _) = add(
        "surface_fillet",
        "surfaceFillet",
        json!({
            "spec": {
                "surfaceA": patch_a,
                "surfaceB": patch_b,
                "mode": "circular",
                "radius": 20.0,
                "formFactor": 0.5,
                "continuity": "g1Tangent",
                "trimType": "none",
                "uSamples": 9
            }
        }),
    );

    let build_ms = t_total.elapsed().as_secs_f64() * 1000.0;
    eprintln!("[PERF] TOTAL BUILD (18 features): {build_ms:.2} ms");

    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &json!({})).unwrap();
    let body_count = bodies.bodies.as_ref().map_or(0, Vec::len);
    assert!(body_count >= 15, "expected >= 15 bodies, got {body_count}");

    // Measure body.rangeBox on all bodies (cold)
    let t_rb = Instant::now();
    for idx in 0..body_count {
        let _: BodyRangeBoxResult = wire_call(
            &host,
            METHOD_BODY_RANGE_BOX,
            &BodyRangeBoxArgs {
                body_index: idx as i64,
                precise: false,
                oriented: false,
                ..Default::default()
            },
        )
        .unwrap();
    }
    let rb_ms = t_rb.elapsed().as_secs_f64() * 1000.0;
    eprintln!("[PERF] body.rangeBox x{body_count} (cold): {rb_ms:.2} ms");

    // Measure body.calculateFacets at tolerance = 1.5 and 0.3 on key bodies (canopy, monorail, birail, flank)
    for tol in [1.5, 0.3] {
        let t_f = Instant::now();
        let mut total_verts = 0i64;
        let mut total_facets = 0i64;
        let mut max_json_bytes = 0usize;
        for idx in 0..body_count {
            let t_one = Instant::now();
            let f: FacetSetResult = wire_call(
                &host,
                METHOD_BODY_CALCULATE_FACETS,
                &CalculateFacetsArgs {
                    body_index: idx as i64,
                    tolerance: tol,
                    include_texture_map: false,
                },
            )
            .unwrap();
            let one_ms = t_one.elapsed().as_secs_f64() * 1000.0;
            let json_bytes = serde_json::to_vec(&f).unwrap().len();
            max_json_bytes = max_json_bytes.max(json_bytes);
            total_verts += f.vertex_count;
            total_facets += f.facet_count;
            if one_ms > 5.0 || f.vertex_count > 500 {
                eprintln!(
                    "[PERF]   body[{idx:2}] tol={tol}: {one_ms:7.2} ms, verts={}, facets={}, json={} KB",
                    f.vertex_count,
                    f.facet_count,
                    json_bytes / 1024
                );
            }
        }
        let f_ms = t_f.elapsed().as_secs_f64() * 1000.0;
        eprintln!(
            "[PERF] calculateFacets tol={tol} x{body_count}: {f_ms:.2} ms (verts={total_verts}, facets={total_facets}, max_json={} KB)",
            max_json_bytes / 1024
        );
    }

    // Keep NurbsCurve3D import used if needed
    let _ = std::any::type_name::<NurbsCurve3D>();
}

#[test]
fn features_add_get_and_perf_expose_per_feature_timing_telemetry() {
    let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(4260);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).expect("policy");
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);

    let _: DocumentInfo = wire_call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: "perf-telemetry".into(),
            ..Default::default()
        },
    )
    .expect("create part");

    // Create a skin surface with 3 stations x 4 CVs = 12 input CVs.
    let sections = canopy_sections(3, 4, 0.0);
    let added: serde_json::Value = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "name": "PerfSkin",
                "sections": sections,
            }))),
        },
    )
    .expect("add skin");

    let id = added["id"].as_u64().expect("feature id");
    let add_perf = added
        .get("perf")
        .expect("features.add response must contain perf record");
    let wall_ms = add_perf["wallMs"].as_f64().expect("wallMs f64");
    assert!(wall_ms.is_finite() && wall_ms >= 0.0);
    assert_eq!(add_perf["inputCvCount"].as_u64(), Some(12));
    assert!(
        add_perf["outputFaceCount"].as_u64().unwrap_or(0) >= 1,
        "expected >= 1 output face, got {add_perf}"
    );
    assert_eq!(add_perf["facetCount"].as_u64(), Some(0));

    // features.get also exposes perf both at top level and under feature.perf.
    let fetched: serde_json::Value =
        wire_call(&host, METHOD_FEATURES_GET, &FeatureRefArgs { id }).expect("features.get");
    assert_eq!(fetched["perf"]["inputCvCount"].as_u64(), Some(12));
    assert_eq!(
        fetched["feature"]["perf"]["inputCvCount"].as_u64(),
        Some(12)
    );

    // features.perf queries by name, by id, and lists all features.
    let by_name: serde_json::Value = wire_call(
        &host,
        oblikovati_automation::METHOD_FEATURES_PERF,
        &json!({ "name": "PerfSkin" }),
    )
    .expect("features.perf by name");
    assert_eq!(by_name["id"].as_u64(), Some(id));
    assert_eq!(by_name["perf"]["inputCvCount"].as_u64(), Some(12));
    assert!(by_name["perf"]["wallMs"].as_f64().unwrap() >= 0.0);

    let all: serde_json::Value = wire_call(
        &host,
        oblikovati_automation::METHOD_FEATURES_PERF,
        &json!({}),
    )
    .expect("features.perf list");
    let entries = all["features"].as_array().expect("features array");
    assert!(
        entries
            .iter()
            .any(|e| e["name"] == "PerfSkin" && e["perf"]["inputCvCount"] == 12),
        "expected PerfSkin in features.perf list: {all}"
    );
}
