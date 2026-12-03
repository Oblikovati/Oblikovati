// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for ADR-0044 NURBS `brep.createFromDefinition` and `nonParametricBaseFeature` (#4246).

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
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

fn adr0044_nurbs_definition() -> serde_json::Value {
    json!({
        "solid": false,
        "faces": [
            {
                "surface": {
                    "kind": "bspline",
                    "bspline": {
                        "degreeU": 3,
                        "degreeV": 3,
                        "polesU": 4,
                        "polesV": 4,
                        "poles": [
                            { "x": 0.0,   "y": 0.0,   "z": 0.0 },
                            { "x": 0.0,   "y": 3.333, "z": 0.5 },
                            { "x": 0.0,   "y": 6.667, "z": 0.5 },
                            { "x": 0.0,   "y": 10.0,  "z": 0.0 },
                            { "x": 3.333, "y": 0.0,   "z": 0.4 },
                            { "x": 3.333, "y": 3.333, "z": 1.0 },
                            { "x": 3.333, "y": 6.667, "z": 1.0 },
                            { "x": 3.333, "y": 10.0,  "z": 0.4 },
                            { "x": 6.667, "y": 0.0,   "z": 0.4 },
                            { "x": 6.667, "y": 3.333, "z": 1.0 },
                            { "x": 6.667, "y": 6.667, "z": 1.0 },
                            { "x": 6.667, "y": 10.0,  "z": 0.4 },
                            { "x": 10.0,  "y": 0.0,   "z": 0.0 },
                            { "x": 10.0,  "y": 3.333, "z": 0.5 },
                            { "x": 10.0,  "y": 6.667, "z": 0.5 },
                            { "x": 10.0,  "y": 10.0,  "z": 0.0 }
                        ],
                        "knotsU": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                        "knotsV": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]
                    }
                }
            }
        ],
        "vertices": [
            { "position": [0.0, -2.0, 0.0] },
            { "position": [10.0, -2.0, 0.0] }
        ],
        "edges": [
            {
                "startVertex": 0,
                "endVertex": 1,
                "curve": {
                    "kind": "bspline",
                    "bspline": {
                        "degree": 3,
                        "poles": [
                            { "x": 0.0,   "y": -2.0, "z": 0.0 },
                            { "x": 3.333, "y": -1.0, "z": 0.0 },
                            { "x": 6.667, "y": -3.0, "z": 0.0 },
                            { "x": 10.0,  "y": -2.0, "z": 0.0 }
                        ],
                        "knots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]
                    }
                }
            }
        ],
        "lumps": [
            {
                "shells": [{ "faces": [0] }],
                "wires": [{ "edges": [0] }]
            }
        ]
    })
}

fn test_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-9,
    }
}

#[test]
fn nurbs_create_from_definition_and_promote_to_non_parametric_base_round_trips_opd() {
    let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(100);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();

    let mut factory = SilentFactory;
    let reopened_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_update(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        let doc: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            &CreateDocumentArgs {
                type_: "part".into(),
                name: "two-patch-g0-gap".into(),
                ..Default::default()
            },
        )
        .expect("create part");

        // 1. Create transient NURBS body via brep.createFromDefinition
        let created: BrepCreateFromDefinitionResult = wire_call(
            &host,
            METHOD_BREP_CREATE_FROM_DEFINITION,
            &json!({ "definition": adr0044_nurbs_definition() }),
        )
        .expect("createFromDefinition");
        assert!(created.issues.is_none());
        assert!(created.handle > 0);
        assert_eq!(created.stats.faces, 1);

        // 2. Promote transient handle into persistent NonParametricBaseFeature
        let add_args = serde_json::to_string(&json!({
            "name": "P1AndCurve",
            "bodyHandle": created.handle,
            "outputType": "composite"
        }))
        .unwrap();
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "nonParametricBaseFeature".into(),
                args: JsonValue::parse(&add_args).unwrap(),
            },
        )
        .expect("add nonParametricBaseFeature by handle");

        // 3. Also test inline definition authoring with default naming ("Base1")
        let inline_args = serde_json::to_string(&json!({
            "definition": adr0044_nurbs_definition(),
            "outputType": "surface"
        }))
        .unwrap();
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "nonParametricBaseFeature".into(),
                args: JsonValue::parse(&inline_args).unwrap(),
            },
        )
        .expect("add inline nonParametricBaseFeature");

        // 4. Save as .opd, close, and reopen to verify deterministic replay
        let opd_path = "/virtual/two-patch-g0-gap.opd";
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_SAVE_AS,
            &SaveDocumentAsArgs {
                document: doc.id,
                new_full_document_name: opd_path.into(),
            },
        )
        .expect("saveAs .opd");
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_CLOSE,
            &CloseDocumentArgs {
                id: doc.id,
                force: true,
            },
        )
        .expect("close");
        let reopened: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_OPEN,
            &OpenDocumentArgs {
                full_document_name: opd_path.into(),
                visible: true,
                ..Default::default()
            },
        )
        .expect("reopen .opd");
        assert!(reopened.id > 0);

        let kinds: ListFeatureKindsResult =
            wire_call(&host, METHOD_FEATURES_LIST, &json!({})).expect("features.list");
        assert!(
            kinds
                .kinds
                .unwrap_or_default()
                .iter()
                .any(|k| k.kind == "nonParametricBaseFeature")
        );
        reopened.id
    };
    let active = files
        .workspace()
        .session(reopened_id)
        .expect("reopened session");
    let names: Vec<&str> = active
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .map(|f| f.name())
        .collect();
    assert!(
        names.contains(&"P1AndCurve"),
        "missing P1AndCurve in {names:?}"
    );
    assert!(names.contains(&"Base1"), "missing Base1 in {names:?}");
}

#[test]
fn nurbs_patch_and_deviating_stl_scan_mesh_combine_and_round_trip_opd() {
    // Write a small ASCII STL scan mesh in millimeters deviating 0..3 mm from the 100x100 mm NURBS patch.
    let stl_path = std::env::temp_dir().join(format!(
        "oblikovati-patch-and-scan-{}.stl",
        std::process::id()
    ));
    let stl_ascii = "\
solid scan
  facet normal 0 0 1
    outer loop
      vertex 0 0 0
      vertex 100 0 1.5
      vertex 100 100 3.0
    endloop
  endfacet
  facet normal 0 0 1
    outer loop
      vertex 0 0 0
      vertex 100 100 3.0
      vertex 0 100 1.0
    endloop
  endfacet
endsolid scan
";
    std::fs::write(&stl_path, stl_ascii).expect("write stl");

    let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(200);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;

    let reopened_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_update(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);

        let doc: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            &CreateDocumentArgs {
                type_: "part".into(),
                name: "patch-and-scan".into(),
                ..Default::default()
            },
        )
        .expect("create part");

        // 1. Add NURBS patch via nonParametricBaseFeature
        let nurbs_args = serde_json::to_string(&json!({
            "name": "TargetPatch",
            "definition": adr0044_nurbs_definition(),
            "outputType": "surface"
        }))
        .unwrap();
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "nonParametricBaseFeature".into(),
                args: JsonValue::parse(&nurbs_args).unwrap(),
            },
        )
        .expect("add NURBS patch");

        // 2. Add deviating STL scan mesh via features.add{ kind = "import" }
        let import_args = serde_json::to_string(&json!({
            "sourcePath": stl_path.to_string_lossy(),
            "stlUnits": "millimeters"
        }))
        .unwrap();
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "import".into(),
                args: JsonValue::parse(&import_args).unwrap(),
            },
        )
        .expect("add STL scan import");

        // 3. Save .opd, close, and reopen cleanly
        let opd_path = "/virtual/patch-and-scan.opd";
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_SAVE_AS,
            &SaveDocumentAsArgs {
                document: doc.id,
                new_full_document_name: opd_path.into(),
            },
        )
        .expect("saveAs .opd");
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_CLOSE,
            &CloseDocumentArgs {
                id: doc.id,
                force: true,
            },
        )
        .expect("close");
        let reopened: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_OPEN,
            &OpenDocumentArgs {
                full_document_name: opd_path.into(),
                visible: true,
                ..Default::default()
            },
        )
        .expect("reopen .opd");
        assert!(reopened.id > 0);
        reopened.id
    };

    let active = files
        .workspace()
        .session(reopened_id)
        .expect("reopened session");
    let names: Vec<&str> = active
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .map(|f| f.name())
        .collect();
    let expected_import_name = stl_path
        .file_name()
        .and_then(|n| n.to_str())
        .expect("stl filename");
    assert!(
        names.contains(&"TargetPatch"),
        "missing TargetPatch in {names:?}"
    );
    assert!(
        names.contains(&expected_import_name),
        "missing {expected_import_name} in {names:?}"
    );
    let _ = std::fs::remove_file(&stl_path);
}
