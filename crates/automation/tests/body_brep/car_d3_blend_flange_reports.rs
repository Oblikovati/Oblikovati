// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation integration tests for Worker D3 Gaps 26, 27, 28, and B6:
//! - Gap 26: `freeformBlend` and `flange` accept `bodyRefs` / `faceRefs`
//! - Gap 27 & B6: `setPlanar` accepts `curveRefs`, feature-name `boundary`, or point-loop `boundary`;
//!   `flange` has intuitive Lua-friendly arguments; schemas document `setPlanar`, `flange`,
//!   `freeformBlend`, and `trimSurface.keep`
//! - Gap 28: `fairSurface` returns `fairReport` and `rebuildSurface` returns `rebuildReport`

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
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
fn gap26_freeform_blend_and_flange_via_body_refs() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(2601);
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
        "d3-blend-flange",
    );

    // Create two separated skinned surface bodies along X: [0, 4] and [8, 12], Y in [0, 6].
    for (name, x0, x1) in [("SkinA", 0.0, 4.0), ("SkinB", 8.0, 12.0)] {
        let _: FeatureInfo = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "skin".into(),
                args: JsonValue(Some(json!({
                    "sections": [
                        {
                            "degree": 1,
                            "controlPoints": [[x0, 0.0, 0.0], [x1, 0.0, 0.5]],
                            "knots": [0.0, 0.0, 1.0, 1.0]
                        },
                        {
                            "degree": 1,
                            "controlPoints": [[x0, 6.0, 0.0], [x1, 6.0, 0.5]],
                            "knots": [0.0, 0.0, 1.0, 1.0]
                        }
                    ],
                    "name": name
                }))),
            },
        )
        .unwrap_or_else(|e| panic!("add {name}: {e}"));
    }

    // Gap 26: freeformBlend via bodyRefs between SkinA (uMax) and SkinB (uMin).
    let blend: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "freeformBlend".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["SkinA", "SkinB"],
                "edgeA": "uMax",
                "edgeB": "uMin",
                "continuity": "g2Curvature",
                "scaleA": 1.0,
                "scaleB": 1.0,
                "name": "BlendAB"
            }))),
        },
    )
    .expect("freeformBlend via bodyRefs must succeed");
    assert_eq!(blend.name, "BlendAB");

    // Gap 26 + 27: flange via bodyRefs on SkinA with Lua-friendly height & angleDeg.
    let flange: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "flange".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["SkinA"],
                "height": 2.5,
                "angleDeg": 12.0,
                "direction": [0.0, 0.0, 1.0],
                "name": "FlangeA"
            }))),
        },
    )
    .expect("flange via bodyRefs must succeed");
    assert_eq!(flange.name, "FlangeA");
}

#[test]
fn gap27_set_planar_accepts_curve_refs_name_and_point_loop() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(2701);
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
        "d3-set-planar",
    );

    // Create a closed planar Curve3D feature.
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "curve3d".into(),
            args: JsonValue(Some(json!({
                "mode": "cv",
                "degree": 1,
                "controlPoints": [
                    [0.0, 0.0, 0.0],
                    [10.0, 0.0, 0.0],
                    [10.0, 8.0, 0.0],
                    [0.0, 8.0, 0.0],
                    [0.0, 0.0, 0.0]
                ],
                "name": "ClosedLoop1"
            }))),
        },
    )
    .expect("add ClosedLoop1");

    // 1. setPlanar via curveRefs.
    let sp1: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "setPlanar".into(),
            args: JsonValue(Some(json!({
                "curveRefs": ["ClosedLoop1"],
                "name": "PlanarFromRef"
            }))),
        },
    )
    .expect("setPlanar via curveRefs must succeed");
    assert_eq!(sp1.name, "PlanarFromRef");

    // 2. setPlanar via boundary as a feature-name string.
    let sp2: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "setPlanar".into(),
            args: JsonValue(Some(json!({
                "boundary": "ClosedLoop1",
                "name": "PlanarFromName"
            }))),
        },
    )
    .expect("setPlanar via feature-name boundary must succeed");
    assert_eq!(sp2.name, "PlanarFromName");

    // 3. setPlanar via inline 3D point loop (auto-closed when last != first).
    let sp3: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "setPlanar".into(),
            args: JsonValue(Some(json!({
                "boundary": [
                    [0.0, 0.0, 2.0],
                    [6.0, 0.0, 2.0],
                    [6.0, 4.0, 2.0],
                    [0.0, 4.0, 2.0]
                ],
                "name": "PlanarFromPoints"
            }))),
        },
    )
    .expect("setPlanar via inline point-loop boundary must succeed");
    assert_eq!(sp3.name, "PlanarFromPoints");
}

#[test]
fn gap28_fair_and_rebuild_surface_return_reports() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(2801);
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
        "d3-fair-rebuild-reports",
    );

    // Create a bumpy 4x4 cubic NURBS surface via skin (4 sections x 4 CVs each) so fairing moves CVs.
    let section = |y: f64, bump: f64| {
        json!({
            "degree": 3,
            "controlPoints": [
                [0.0, y, 0.0],
                [3.0, y, bump],
                [6.0, y, -bump],
                [9.0, y, 0.0]
            ],
            "knots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]
        })
    };
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": [
                    section(0.0, 0.0),
                    section(3.0, 1.5),
                    section(6.0, -1.2),
                    section(9.0, 0.0)
                ],
                "name": "BumpySkin"
            }))),
        },
    )
    .expect("add BumpySkin");

    // fairSurface must return fairReport with non-zero maxCvDelta and maxDeviation.
    let fair_resp: Value = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "fairSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["BumpySkin"],
                "smoothingFactor": 0.6,
                "iterations": 8,
                "lockBoundary": true,
                "name": "FairedSkin"
            }))),
        },
    )
    .expect("fairSurface must succeed");
    let fair_report = fair_resp
        .get("fairReport")
        .expect("fairSurface response must include fairReport");
    let max_cv_delta = fair_report["maxCvDelta"].as_f64().expect("maxCvDelta");
    let max_dev = fair_report["maxDeviation"].as_f64().expect("maxDeviation");
    assert!(
        max_cv_delta > 0.0,
        "expected non-zero maxCvDelta on bumpy skin, got {max_cv_delta}"
    );
    assert!(
        max_dev > 0.0,
        "expected non-zero maxDeviation on bumpy skin, got {max_dev}"
    );
    assert_eq!(fair_report["iterations"].as_u64(), Some(8));
    assert!((fair_report["smoothingFactor"].as_f64().unwrap() - 0.6).abs() < 1e-12);

    // rebuildSurface must return rebuildReport with maxDeviation, uSpans, vSpans, uDegree, vDegree.
    let rebuild_resp: Value = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "rebuildSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["BumpySkin"],
                "uDegree": 3,
                "vDegree": 3,
                "uSpans": 4,
                "vSpans": 3,
                "name": "RebuiltSkin"
            }))),
        },
    )
    .expect("rebuildSurface must succeed");
    let rebuild_report = rebuild_resp
        .get("rebuildReport")
        .expect("rebuildSurface response must include rebuildReport");
    assert!(
        rebuild_report["maxDeviation"].as_f64().unwrap().is_finite(),
        "rebuildReport.maxDeviation must be finite"
    );
    assert_eq!(rebuild_report["uSpans"].as_u64(), Some(4));
    assert_eq!(rebuild_report["vSpans"].as_u64(), Some(3));
    assert_eq!(rebuild_report["uDegree"].as_u64(), Some(3));
    assert_eq!(rebuild_report["vDegree"].as_u64(), Some(3));
}

#[test]
fn b6_surfacing_schemas_document_set_planar_flange_blend_and_trim_keep() {
    let kinds = oblikovati_automation::feature_args_schema::feature_kind_infos();
    let find_props = |kind: &str| {
        kinds
            .iter()
            .find(|info| info.kind == kind)
            .unwrap_or_else(|| panic!("missing schema for {kind}"))
            .schema
            .0
            .as_ref()
            .expect("schema object")
            .get("properties")
            .and_then(|v| v.as_object())
            .expect("properties")
            .clone()
    };

    let set_planar = find_props("setPlanar");
    let boundary_desc = set_planar["boundary"]["description"]
        .as_str()
        .expect("setPlanar.boundary description");
    assert!(boundary_desc.contains("NurbsCurve3D") && boundary_desc.contains("3D points"));

    let trim = find_props("trimSurface");
    let keep_desc = trim["keep"]["description"]
        .as_str()
        .expect("trimSurface.keep description");
    assert!(keep_desc.contains("dot(p - origin, normal) <= 0"));
    assert!(keep_desc.contains("dot(p - origin, normal) >= 0"));

    let flange = find_props("flange");
    assert!(flange.contains_key("bodyRefs"));
    assert!(flange["edge"]["description"].as_str().is_some());

    let blend = find_props("freeformBlend");
    assert!(blend.contains_key("bodyRefs"));
    assert!(blend["bodyRefs"]["description"].as_str().is_some());
}

#[test]
fn g33_skin_without_knots_and_partial_spec_with_body_refs_on_flange_and_blend() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(3301);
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
        "e2-g33-partial-spec",
    );

    // G33: Create two cubic skins with `knots` (and `weights`) omitted on all sections.
    for (name, x0, x1) in [("SkinA", 0.0, 4.0), ("SkinB", 8.0, 12.0)] {
        let dx = (x1 - x0) / 3.0;
        let _: FeatureInfo = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "skin".into(),
                args: JsonValue(Some(json!({
                    "sections": [
                        {
                            "degree": 3,
                            "controlPoints": [
                                [x0, 0.0, 0.0],
                                [x0 + dx, 0.0, 0.2],
                                [x0 + 2.0 * dx, 0.0, 0.2],
                                [x1, 0.0, 0.0]
                            ]
                        },
                        {
                            "degree": 3,
                            "controlPoints": [
                                [x0, 6.0, 0.0],
                                [x0 + dx, 6.0, 0.2],
                                [x0 + 2.0 * dx, 6.0, 0.2],
                                [x1, 6.0, 0.0]
                            ]
                        }
                    ],
                    "name": name
                }))),
            },
        )
        .unwrap_or_else(|e| panic!("add cubic skin {name} without knots: {e}"));
    }

    // IMPLEMENTATION-GAPS.md:516: flange with bodyRefs + partial spec = { length: 10 }.
    let flange_partial: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "flange".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["SkinA"],
                "spec": { "length": 10.0 },
                "name": "FlangePartialSpec"
            }))),
        },
    )
    .expect("flange with bodyRefs + partial spec must succeed");
    assert_eq!(flange_partial.name, "FlangePartialSpec");

    // flange with bodyRefs + empty spec = {}.
    let flange_empty: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "flange".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["SkinA"],
                "spec": {},
                "name": "FlangeEmptySpec"
            }))),
        },
    )
    .expect("flange with bodyRefs + empty spec must succeed");
    assert_eq!(flange_empty.name, "FlangeEmptySpec");

    // freeformBlend with bodyRefs + partial spec holding only edge fields.
    let blend_partial: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "freeformBlend".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["SkinA", "SkinB"],
                "spec": { "edgeA": "uMax", "edgeB": "uMin" },
                "name": "BlendPartialSpec"
            }))),
        },
    )
    .expect("freeformBlend with bodyRefs + partial edge spec must succeed");
    assert_eq!(blend_partial.name, "BlendPartialSpec");
}
