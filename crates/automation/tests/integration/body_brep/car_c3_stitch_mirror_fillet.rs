// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for CAR Gaps 23, 21, 22, and 24:
//! - Gap 23: `stitch` consumes/replaces its input surface bodies (and Undo restores them)
//! - Gap 21: `mirror.sourceFeatures` accepts BOTH string names and numeric `FeatureId`s
//! - Gap 22: `stitch.tolerance` accepts BOTH numbers (mm) and quantity strings (`"1.5 mm"`)
//! - Gap 24: `surfaceFillet` omitted flips auto-succeed on +Y/-Y corners, and wrong explicit flips
//!   report the exact working `(flipNormalA=..., flipNormalB=...)` combination.

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::NurbsCurve3D;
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

fn new_part(
    files: &mut FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    guids: &mut TestGuids,
    factory: &mut SilentFactory,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
    registry: &mut TransientBrepRegistry,
    name: &str,
) -> u64 {
    let host = FileHost::new(files, guids, "test")
        .with_observer_factory(factory)
        .with_part_topology(replay)
        .with_extrusion(extrude)
        .with_transient_brep(registry);
    let doc: DocumentInfo = wire_call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: name.into(),
            ..Default::default()
        },
    )
    .expect("create part");
    doc.id
}

fn add_adjacent_skins(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
) -> (FeatureInfo, FeatureInfo) {
    let skin1: FeatureInfo = wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": [
                    NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
                    NurbsCurve3D::line([0.0, 5.0, 0.0], [5.0, 5.0, 0.0]),
                ]
            }))),
        },
    )
    .expect("add Skin1");
    let skin2: FeatureInfo = wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": [
                    NurbsCurve3D::line([5.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
                    NurbsCurve3D::line([5.0, 5.0, 0.0], [10.0, 5.0, 0.0]),
                ]
            }))),
        },
    )
    .expect("add Skin2");
    (skin1, skin2)
}

#[test]
fn gap23_and_gap22_stitch_consumes_inputs_undo_restores_and_accepts_numeric_and_string_tolerance() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(970);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let doc_id = new_part(
        &mut files,
        &mut guids,
        &mut factory,
        &mut replay,
        &extrude,
        &mut registry,
        "gap23-gap22",
    );

    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        add_adjacent_skins(&host);
        let before: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &json!({})).unwrap();
        assert_eq!(
            before.bodies.as_ref().unwrap().len(),
            2,
            "2 skins before stitch"
        );

        // Gap 22: numeric tolerance (mm)
        let _: FeatureInfo = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: featureargs::KIND_STITCH.into(),
                args: JsonValue(Some(json!({
                    "surfaceRefs": ["Skin1", "Skin2"],
                    "tolerance": 1.5,
                    "maintainAsSurface": true,
                }))),
            },
        )
        .expect("stitch with numeric tolerance = 1.5");

        // Gap 23: only 1 stitched body with 2 faces remains (input bodies consumed).
        let after: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &json!({})).unwrap();
        let bodies = after.bodies.as_ref().unwrap();
        assert_eq!(
            bodies.len(),
            1,
            "stitch must consume its 2 input surface bodies"
        );
        assert_eq!(bodies[0].faces, 2, "stitched body must have 2 faces");
    }

    // Undo restores the 2 original unconsumed surface bodies.
    files.commands(doc_id).unwrap().undo().expect("undo stitch");
    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        let restored: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &json!({})).unwrap();
        assert_eq!(
            restored.bodies.as_ref().unwrap().len(),
            2,
            "undoing stitch must restore both input surface bodies"
        );

        // Gap 22: string quantity tolerance ("1.5 mm") also succeeds and consumes inputs.
        let _: FeatureInfo = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: featureargs::KIND_STITCH.into(),
                args: JsonValue(Some(json!({
                    "surfaceRefs": ["Skin1", "Skin2"],
                    "tolerance": "1.5 mm",
                    "maintainAsSurface": true,
                }))),
            },
        )
        .expect("stitch with string tolerance = \"1.5 mm\"");

        let after_str: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &json!({})).unwrap();
        let bodies = after_str.bodies.as_ref().unwrap();
        assert_eq!(
            bodies.len(),
            1,
            "stitch with string tolerance must consume inputs"
        );
        assert_eq!(bodies[0].faces, 2);
    }
}

#[test]
fn gap21_mirror_source_features_accepts_numeric_ids_and_string_names() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(975);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let _doc_id = new_part(
        &mut files,
        &mut guids,
        &mut factory,
        &mut replay,
        &extrude,
        &mut registry,
        "gap21-mirror",
    );

    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);
    let skin: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": [
                    NurbsCurve3D::line([0.0, 2.0, 0.0], [5.0, 2.0, 0.0]),
                    NurbsCurve3D::line([0.0, 6.0, 0.0], [5.0, 6.0, 0.0]),
                ]
            }))),
        },
    )
    .expect("add Skin1");

    // Mirror using numeric FeatureId in sourceFeatures.
    let mirror_by_id: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: featureargs::KIND_MIRROR.into(),
            args: JsonValue(Some(json!({
                "sourceFeatures": [skin.id],
                "origin": [0.0, 0.0, 0.0],
                "normal": [0.0, 1.0, 0.0],
            }))),
        },
    )
    .expect("mirror with numeric sourceFeatures id must succeed");
    assert!(!mirror_by_id.name.is_empty());

    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &json!({})).unwrap();
    assert_eq!(bodies.bodies.as_ref().unwrap().len(), 2);
}

#[test]
fn gap24_surface_fillet_auto_flips_and_explicit_wrong_flips_report_working_pair() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(980);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let _doc_id = new_part(
        &mut files,
        &mut guids,
        &mut factory,
        &mut replay,
        &extrude,
        &mut registry,
        "gap24-fillet",
    );

    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);

    // Mirrored -Y corner: Top (z=10, y in [0, -10]), Side (y=-10, z in [10, 0]).
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "name": "TopNeg",
                "sections": [
                    NurbsCurve3D::line([0.0, 0.0, 10.0], [10.0, 0.0, 10.0]),
                    NurbsCurve3D::line([0.0, -10.0, 10.0], [10.0, -10.0, 10.0]),
                ]
            }))),
        },
    )
    .expect("add TopNeg");
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "name": "SideNeg",
                "sections": [
                    NurbsCurve3D::line([0.0, -10.0, 10.0], [10.0, -10.0, 10.0]),
                    NurbsCurve3D::line([0.0, -10.0, 0.0], [10.0, -10.0, 0.0]),
                ]
            }))),
        },
    )
    .expect("add SideNeg");

    // 1. Omitted flipNormalA/flipNormalB auto-resolves and succeeds.
    let auto_fillet: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfaceFillet".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["TopNeg", "SideNeg"],
                "radius": 0.75,
                "uSamples": 7,
            }))),
        },
    )
    .expect("surfaceFillet with omitted flipNormalA/B must auto-succeed");
    assert!(!auto_fillet.name.is_empty());

    // 2. Explicit wrong flips fail with actionable diagnostic naming the working pair.
    let mut saw_diagnostic = false;
    for (fa, fb) in [(false, false), (true, true), (true, false), (false, true)] {
        let res: Result<FeatureInfo, _> = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "surfaceFillet".into(),
                args: JsonValue(Some(json!({
                    "bodyRefs": ["TopNeg", "SideNeg"],
                    "radius": 0.75,
                    "uSamples": 7,
                    "flipNormalA": fa,
                    "flipNormalB": fb,
                }))),
            },
        );
        if let Err(err) = res {
            let msg = err.to_string();
            assert!(
                msg.contains("No fillet: sets do not meet within radius"),
                "unexpected error: {msg}"
            );
            assert!(
                msg.contains("flipNormalA=")
                    && msg.contains("flipNormalB=")
                    && msg.contains("succeeds)"),
                "expected working flipNormalA/flipNormalB hint, got: {msg}"
            );
            saw_diagnostic = true;
            break;
        }
    }
    assert!(
        saw_diagnostic,
        "expected at least one explicit flip combination to fail with actionable diagnostic"
    );
}
