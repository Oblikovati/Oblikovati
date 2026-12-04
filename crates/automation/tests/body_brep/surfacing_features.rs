// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for first-class M49 surfacing features (`skin`, `rail`, `square`,
//! `surfaceRevolve`, `surfacePrimitive`) via `features.add`, `features.list`, and `.opd` save/reopen (#4251, #4261).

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

#[test]
fn automation_features_add_creates_all_primary_surfacing_features_and_persists_in_opd() {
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
                name: "m49-surfacing".into(),
                ..Default::default()
            },
        )
        .expect("create part");

        let kinds: ListFeatureKindsResult =
            wire_call(&host, METHOD_FEATURES_LIST, &json!({})).expect("features.list");
        let registered: Vec<String> = kinds
            .kinds
            .unwrap_or_default()
            .into_iter()
            .map(|k| k.kind)
            .collect();
        for expected in [
            "skin",
            "rail",
            "square",
            "surfaceRevolve",
            "surfacePrimitive",
        ] {
            assert!(
                registered.iter().any(|k| k == expected),
                "features.list missing kind {expected:?}"
            );
        }

        let add = |kind: &str, value: serde_json::Value| {
            let encoded = serde_json::to_string(&value).unwrap();
            let _: serde_json::Value = wire_call(
                &host,
                METHOD_FEATURES_ADD,
                &AddFeatureArgs {
                    kind: kind.into(),
                    args: JsonValue::parse(&encoded).unwrap(),
                },
            )
            .unwrap_or_else(|err| panic!("features.add({kind}) failed: {err}"));
        };

        add(
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]),
                    NurbsCurve3D::line([0.0, 3.0, 0.0], [4.0, 3.0, 0.0]),
                ]
            }),
        );
        add(
            "rail",
            json!({
                "profile": NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 2.0, 0.0]),
                "rail1": NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
            }),
        );
        add(
            "square",
            json!({
                "c0": NurbsCurve3D::line([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
                "c1": NurbsCurve3D::line([0.0, 2.0, 0.0], [2.0, 2.0, 0.0]),
                "d0": NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 2.0, 0.0]),
                "d1": NurbsCurve3D::line([2.0, 0.0, 0.0], [2.0, 2.0, 0.0]),
            }),
        );
        add(
            "surfaceRevolve",
            json!({
                "profile": NurbsCurve3D::line([2.0, 0.0, 0.0], [2.0, 0.0, 3.0]),
                "axisOrigin": [0.0, 0.0, 0.0],
                "axisDir": [0.0, 0.0, 1.0],
                "angleRad": std::f64::consts::PI,
            }),
        );
        add(
            "surfacePrimitive",
            json!({
                "primitive": "plane",
                "origin": [0.0, 0.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 4.0,
                "height": 3.0,
            }),
        );

        let opd_path = "/virtual/m49-surfacing-features.opd";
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
        reopened.id
    };

    let active = files.workspace().session(reopened_id).expect("session");
    let names: Vec<&str> = active
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .map(|f| f.name())
        .collect();
    assert_eq!(
        names,
        ["Skin1", "Rail1", "Square1", "Revolve1", "SurfacePrimitive1"]
    );
}
