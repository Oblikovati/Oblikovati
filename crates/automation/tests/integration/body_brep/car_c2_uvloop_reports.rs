// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation integration tests for Worker C2 Gaps 15, 16, 20, 25:
//! - Gap 15: boundary-touching `uvLoop` wheel-arch notch with `keepOutside`
//! - Gap 16: overshoot `uvLoop` clipped to `[0, 1] x [0, 1]` instead of rejected
//! - Gap 20: `alignReport` attached to `features.add` response for `alignSurface`
//! - Gap 25: `trimReport` attached to `features.add` response for `trimSurface`

use super::{SilentObserver, TestExtrudeAccess, TestGuids, approx, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use serde_json::{Value, json};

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

fn make_part_host<'a>(
    files: &'a mut FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    guids: &'a mut TestGuids,
    factory: &'a mut SilentFactory,
    replay: &'a mut PartReplayService,
    extrude: &'a TestExtrudeAccess,
    registry: &'a mut TransientBrepRegistry,
    name: &str,
) -> FileHost<'a, SilentObserver, SilentObserver, MemoryDocumentFiles> {
    let host = FileHost::new(files, guids, "test")
        .with_observer_factory(factory)
        .with_part_topology(replay)
        .with_extrusion(extrude)
        .with_transient_brep(registry);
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
    host
}

#[test]
fn gap15_gap16_gap25_uv_loop_overshoot_and_wheel_arch_notch_with_trim_report() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(1525);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let host = make_part_host(
        &mut files,
        &mut guids,
        &mut factory,
        &mut replay,
        &extrude,
        &mut registry,
        "c2-uvloop-trim-report",
    );

    // 1. Gap 16 + Gap 25: 100x100 plane trimmed with an overshoot uvLoop (keepInside).
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "plane",
                "origin": [0.0, 0.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 100.0,
                "height": 100.0,
                "name": "ClipPlane"
            }))),
        },
    )
    .expect("add ClipPlane");

    let clip_resp: Value = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "trimSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": [{"kind": "surfaceBody", "feature": "ClipPlane"}],
                "tool": {
                    "kind": "uvLoop",
                    "params": {
                        "uvLoop": [[-0.2, 0.25], [0.5, 0.25], [0.5, 0.75], [-0.2, 0.75]]
                    }
                },
                "keep": "keepInside",
                "name": "ClippedTrim"
            }))),
        },
    )
    .expect("Gap 16 overshoot uvLoop trim must succeed");

    let trim_report = clip_resp
        .get("trimReport")
        .expect("Gap 25: trimSurface response must include trimReport");
    assert_eq!(trim_report["outerLoopCount"].as_u64(), Some(1));
    assert_eq!(trim_report["holeLoopCount"].as_u64(), Some(0));
    approx(
        trim_report["untrimmedAreaMm2"].as_f64().unwrap(),
        10_000.0,
        10.0,
    );
    approx(
        trim_report["trimmedAreaMm2"].as_f64().unwrap(),
        2_500.0,
        50.0,
    );
    approx(trim_report["keptFraction"].as_f64().unwrap(), 0.25, 0.01);
    assert!(
        clip_resp.get("perf").is_some(),
        "perf telemetry must still be attached"
    );

    let rb: BodyRangeBoxResult = wire_call(
        &host,
        METHOD_BODY_RANGE_BOX,
        &BodyRangeBoxArgs {
            body_index: 0,
            precise: false,
            oriented: false,
            ..Default::default()
        },
    )
    .expect("rangeBox");
    let min = rb.min.expect("min");
    let max = rb.max.expect("max");
    approx(min[0], 0.0, 0.5);
    approx(max[0], 50.0, 0.5);
    approx(min[1], 25.0, 0.5);
    approx(max[1], 75.0, 0.5);

    // 2. Gap 15 + Gap 25: 100x100 flank with boundary-touching wheel arch notch (keepOutside).
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "plane",
                "origin": [0.0, 0.0, 20.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 100.0,
                "height": 100.0,
                "name": "FlankPanel"
            }))),
        },
    )
    .expect("add FlankPanel");

    let arch_resp: Value = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "trimSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": [{"kind": "surfaceBody", "feature": "FlankPanel"}],
                "tool": {
                    "kind": "uvLoop",
                    "params": {
                        "uvLoop": [
                            [0.2, -0.05], [0.8, -0.05], [0.8, 0.3], [0.65, 0.45],
                            [0.35, 0.45], [0.2, 0.3]
                        ]
                    }
                },
                "keep": "keepOutside",
                "name": "WheelArchCutout"
            }))),
        },
    )
    .expect("Gap 15 boundary-touching arch notch must succeed");

    let arch_report = arch_resp
        .get("trimReport")
        .expect("arch trim must include trimReport");
    assert_eq!(arch_report["outerLoopCount"].as_u64(), Some(1));
    assert_eq!(arch_report["holeLoopCount"].as_u64(), Some(0));
    let kept = arch_report["keptFraction"].as_f64().unwrap();
    assert!(
        kept > 0.70 && kept < 0.85,
        "expected wheel arch cutout keptFraction in (0.70, 0.85), got {kept}"
    );

    // Verify tessellation produces facets and NONE have centroids inside the arch cutout!
    let facets: FacetSetResult = wire_call(
        &host,
        METHOD_BODY_CALCULATE_FACETS,
        &CalculateFacetsArgs {
            body_index: 1,
            tolerance: 1.0,
            include_texture_map: false,
        },
    )
    .expect("calculateFacets on arch flank");
    assert!(facets.facet_count > 0, "expected non-empty facets");
    let coords = facets.vertex_coordinates.expect("vertex_coordinates");
    let indices = facets.vertex_indices.expect("vertex_indices");
    for tri in indices.as_chunks::<3>().0 {
        let mut cx = 0.0;
        let mut cy = 0.0;
        for &idx in tri {
            let base = (idx as usize) * 3;
            cx += coords[base];
            cy += coords[base + 1];
        }
        cx /= 3.0;
        cy /= 3.0;
        assert!(
            !(cx > 25.0 && cx < 75.0 && cy > 0.0 && cy < 25.0),
            "found facet centroid ({cx:.2}, {cy:.2}) inside wheel arch cutout!"
        );
    }
}

#[test]
fn gap20_align_surface_attaches_align_report_to_features_add() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(2020);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let host = make_part_host(
        &mut files,
        &mut guids,
        &mut factory,
        &mut replay,
        &extrude,
        &mut registry,
        "c2-align-report",
    );

    let make_patch = |x_off: f64, slope_z: f64, z_off: f64| -> Value {
        let mut grid = Vec::new();
        for iu in 0..4 {
            let u = iu as f64 / 3.0;
            let x = x_off + u * 10.0;
            let mut row = Vec::new();
            for iv in 0..4 {
                let v = iv as f64 / 3.0;
                let y = v * 10.0;
                let z = z_off + slope_z * (x - x_off);
                row.push(json!([x, y, z]));
            }
            grid.push(Value::Array(row));
        }
        json!({
            "uDegree": 3,
            "vDegree": 3,
            "uKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            "vKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            "cvGrid": grid
        })
    };

    let master = make_patch(0.0, 0.2, 0.0);
    let slave = make_patch(10.0, -0.2, 3.5);

    let resp: Value = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "alignSurface".into(),
            args: JsonValue(Some(json!({
                "masterSurface": master,
                "masterEdge": "uMax",
                "slaveSurface": slave,
                "slaveEdge": "uMin",
                "continuity": "g1Tangent",
                "name": "AlignedPatch"
            }))),
        },
    )
    .expect("alignSurface");

    let report = resp
        .get("alignReport")
        .expect("Gap 20: alignSurface response must include alignReport");
    let gap_before = report["gapBefore"].as_f64().expect("gapBefore");
    let gap_after = report["gapAfter"].as_f64().expect("gapAfter");
    let angle_before = report["angleBeforeDeg"].as_f64().expect("angleBeforeDeg");
    let angle_after = report["angleAfterDeg"].as_f64().expect("angleAfterDeg");
    let max_cv_delta = report["maxCvDelta"].as_f64().expect("maxCvDelta");

    assert!(
        gap_before > 1.0,
        "expected gapBefore > 1.0, got {gap_before}"
    );
    assert!(
        gap_after < 1e-5,
        "expected gapAfter < 1e-5, got {gap_after}"
    );
    assert!(
        angle_before > 10.0,
        "expected angleBeforeDeg > 10 deg, got {angle_before}"
    );
    assert!(
        angle_after < 1e-2,
        "expected angleAfterDeg < 0.01 deg, got {angle_after}"
    );
    assert!(
        max_cv_delta >= gap_before - 1e-5,
        "expected maxCvDelta >= gapBefore, got {max_cv_delta} vs {gap_before}"
    );
    assert!(
        resp.get("perf").is_some(),
        "perf telemetry must still be attached"
    );
}
