// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation `features.add` tests for M49 Product Fix 2:
//! S1/S2/S3 (cube + caps + degree/spans/sweep), S7/S8 (skin crown + coincident rejection),
//! S14 (sketchCurveRefs & bodyRefs referencing existing Part geometry),
//! S15/S20/S21/S28 (fillet G0/G3 + normal hint + extend alongEdge/merge + fair U/V/edgeInfluence),
//! and S24 (trimSurface keep="divide" passing BRepCheckAnalyzer).

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use serde_json::json;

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

fn cubic_plane() -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            *pt = [4.0 * (iu as f64 / 3.0), 4.0 * (iv as f64 / 3.0), 0.0];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("cubic")
}

#[test]
fn automation_s1_to_s28_fixes_and_document_geometry_references() {
    let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(900);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;

    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_update(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);

    let _doc: DocumentInfo = wire_call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: "m49-s1-s28".into(),
            ..Default::default()
        },
    )
    .expect("create part");

    // S1/S2/S3: cube, cylinder with caps=2, sphere with degree/spans/sweep.
    let cube: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "cube",
                "width": 2.0,
                "name": "Cube1"
            }))),
        },
    )
    .expect("S1 cube");
    assert_eq!(cube.name, "Cube1");

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "cylinder",
                "radius": 1.0,
                "height": 2.0,
                "caps": 2,
                "name": "CappedCyl1"
            }))),
        },
    )
    .expect("S3 capped cylinder");

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "sphere",
                "radius": 1.0,
                "degree": 1,
                "spans": 8,
                "sweep": 360,
                "name": "SphereDeg1"
            }))),
        },
    )
    .expect("S2 sphere degree/spans/sweep");

    // S7/S8: skin with crown succeeds, coincident sections rejected.
    let sec0 = json!({"degree": 1, "controlPoints": [[0,0,0],[4,0,0]], "knots": [0,0,1,1]});
    let sec1 = json!({"degree": 1, "controlPoints": [[0,4,0],[4,4,0]], "knots": [0,0,1,1]});
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": [sec0, sec1],
                "crown": 0.2,
                "name": "CrownedSkin1"
            }))),
        },
    )
    .expect("S7 skin crown");

    let dup_err = wire_call::<_, FeatureInfo>(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": [sec0, sec0]
            }))),
        },
    )
    .unwrap_err();
    assert!(dup_err.0.contains("coincident"), "S8: {dup_err}");

    // S24: trimSurface with keep="divide" passes certified evaluation.
    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).expect("plane");
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "trimSurface".into(),
            args: JsonValue(Some(json!({
                "baseSurface": base,
                "tool": {
                    "kind": "uvLoop",
                    "params": { "uvLoop": [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]] }
                },
                "keep": "divide",
                "name": "TrimDivide1"
            }))),
        },
    )
    .expect("S24 trimSurface divide");

    // S14: create two planes and reference them via bodyRefs in surfaceFillet (G3) + extendSurface (alongEdge) + fairSurface (smoothU/V/edgeInfluence).
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "plane",
                "origin": [0, 0, 0],
                "uAxis": [1, 0, 0],
                "vAxis": [0, 1, 0],
                "width": 6.0,
                "height": 6.0,
                "name": "FloorPlane"
            }))),
        },
    )
    .expect("FloorPlane");

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "plane",
                "origin": [0, 0, 0],
                "uAxis": [0, 0, 1],
                "vAxis": [0, 1, 0],
                "width": 6.0,
                "height": 6.0,
                "name": "WallPlane"
            }))),
        },
    )
    .expect("WallPlane");

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfaceFillet".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": [
                    {"kind": "surfaceBody", "feature": "FloorPlane"},
                    {"kind": "surfaceBody", "feature": "WallPlane"}
                ],
                "mode": "g3Curvature",
                "radius": 1.0,
                "flipNormalB": true,
                "name": "FilletG3Ref"
            }))),
        },
    )
    .expect("S14+S15 surfaceFillet via bodyRefs with g3Curvature");

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "extendSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": [{"kind": "surfaceBody", "feature": "FloorPlane"}],
                "edge": "uMax",
                "distance": 1.0,
                "mode": "alongEdge",
                "merge": false,
                "name": "ExtendAlongEdgeRef"
            }))),
        },
    )
    .expect("S14+S21 extendSurface alongEdge via bodyRefs");

    let mut noisy = cubic_plane();
    noisy.cv_grid[1][1][2] = 0.5;
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "fairSurface".into(),
            args: JsonValue(Some(json!({
                "baseSurface": noisy,
                "smoothingFactor": 0.5,
                "iterations": 4,
                "lockBoundary": true,
                "smoothU": true,
                "smoothV": false,
                "edgeInfluence": 0.5,
                "name": "FairUOnly"
            }))),
        },
    )
    .expect("S28 fairSurface smoothU/smoothV/edgeInfluence");

    // S14: create two 2D sketches and build an associative Skin via sketchCurveRefs!
    let sk1: CreateSketchResult = wire_call(
        &host,
        METHOD_SKETCH_CREATE,
        &CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    )
    .expect("create Sketch1");
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        &json!({
            "sketchIndex": sk1.sketch_index,
            "kind": "line",
            "points": [[0.0, 0.0], [4.0, 0.0]]
        }),
    )
    .expect("add line 1");
    let sk2: CreateSketchResult = wire_call(
        &host,
        METHOD_SKETCH_CREATE,
        &CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    )
    .expect("create Sketch2");
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        &json!({
            "sketchIndex": sk2.sketch_index,
            "kind": "line",
            "points": [[0.0, 3.0], [4.0, 3.0]]
        }),
    )
    .expect("add line 2");

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sketchCurveRefs": [
                    {"kind": "sketchCurve", "sketch": "Sketch1", "entityIndex": 0},
                    {"kind": "sketchCurve", "sketch": "Sketch2", "entityIndex": 0}
                ],
                "name": "SketchRefSkin1"
            }))),
        },
    )
    .expect("S14 skin from sketchCurveRefs");

    // Section 5i line 231: fairSurface defaults smoothingFactor=0.5 (and rejects outside (0, 1]),
    // extendSurface defaults edge="uMin" and mode="linear" when omitted.
    let fair_default: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "fairSurface".into(),
            args: JsonValue(Some(json!({
                "baseSurface": cubic_plane(),
                "name": "FairDefaultSmoothing"
            }))),
        },
    )
    .expect("fairSurface with omitted smoothingFactor defaults to 0.5");
    assert_eq!(fair_default.name, "FairDefaultSmoothing");

    assert!(
        wire_call::<_, FeatureInfo>(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "fairSurface".into(),
                args: JsonValue(Some(json!({
                    "baseSurface": cubic_plane(),
                    "smoothingFactor": 0.0,
                    "name": "FairZeroRejected"
                }))),
            },
        )
        .is_err(),
        "fairSurface must still reject smoothingFactor <= 0"
    );

    let ext_default: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "extendSurface".into(),
            args: JsonValue(Some(json!({
                "baseSurface": primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap(),
                "distance": 1.5,
                "name": "ExtendDefaultEdgeAndMode"
            }))),
        },
    )
    .expect("extendSurface with omitted edge and mode defaults to uMin + linear");
    assert_eq!(ext_default.name, "ExtendDefaultEdgeAndMode");
}
