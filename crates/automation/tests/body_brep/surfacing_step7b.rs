// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for M49 Step 7B remaining Class-A surfacing features
//! (`surfaceFillet`, `trimSurface`, `untrimSurface`, `extendSurface`, `alignSurface`,
//! `rebuildSurface`, `fairSurface`, `subdSurface`) via `features.add`, `features.list`,
//! unknown-key rejection, surface-body evaluation, and `.opd` save/reopen
//! (#4252, #4253, #4254, #4257, #4261).

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::{
    ContinuityOrder,
    fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec},
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    subd::SubdCage,
    trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop},
};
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
fn automation_step7b_creates_all_remaining_surfacing_features_and_persists_in_opd() {
    let mut files: FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles> =
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(700);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;

    let base =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).expect("plane");
    let sa = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sa");
    let sb = primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], 6.0, 6.0).expect("sb");
    let trimmed = trim_surface_with_uv_loop(
        &base,
        &[[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
        TrimKeepRegion::KeepInside,
    )
    .expect("trimmed");
    let mut noisy = cubic_plane(0.0);
    noisy.cv_grid[1][1][2] = 0.6;
    let cage = SubdCage::box_cage(4.0, 4.0, 4.0).expect("box cage");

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
                name: "m49-step7b-surfacing".into(),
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
            "surfaceFillet",
            "trimSurface",
            "untrimSurface",
            "extendSurface",
            "alignSurface",
            "rebuildSurface",
            "fairSurface",
            "subdSurface",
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

        // Reject unknown top-level key before mutation.
        let bad_encoded = serde_json::to_string(&json!({
            "baseSurface": base,
            "bogusKey": true,
        }))
        .unwrap();
        let bad_res: Result<serde_json::Value, _> = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "rebuildSurface".into(),
                args: JsonValue::parse(&bad_encoded).unwrap(),
            },
        );
        assert!(bad_res.is_err(), "unknown key must be rejected");

        add(
            "surfaceFillet",
            json!({
                "spec": SurfaceFilletSpec {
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
                }
            }),
        );
        add(
            "trimSurface",
            json!({
                "baseSurface": base,
                "tool": {
                    "kind": "uvLoop",
                    "params": {
                        "uvLoop": [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]]
                    }
                },
                "keep": "keepInside"
            }),
        );
        add(
            "untrimSurface",
            json!({
                "body": trimmed,
                "faceIndex": 0
            }),
        );
        add(
            "extendSurface",
            json!({
                "baseSurface": base,
                "edge": "uMax",
                "percent": 50.0,
                "mode": "linear"
            }),
        );
        add(
            "alignSurface",
            json!({
                "masterSurface": cubic_plane(0.0),
                "masterEdge": "uMax",
                "slaveSurface": cubic_plane(3.2),
                "slaveEdge": "uMin",
                "continuity": "g2Curvature"
            }),
        );
        add(
            "rebuildSurface",
            json!({
                "baseSurface": base,
                "uDegree": 3,
                "vDegree": 3,
                "uSpans": 2,
                "vSpans": 2
            }),
        );
        add(
            "fairSurface",
            json!({
                "baseSurface": noisy,
                "smoothingFactor": 0.5,
                "iterations": 6,
                "lockBoundary": true
            }),
        );
        add(
            "subdSurface",
            json!({
                "vertices": cage.vertices,
                "faces": cage.faces,
                "subdivLevels": 2
            }),
        );

        let path = "/virtual/m49-step7b-surfacing.opd";
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_SAVE_AS,
            &SaveDocumentAsArgs {
                document: doc.id,
                new_full_document_name: path.into(),
            },
        )
        .expect("save .opd");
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
                full_document_name: path.into(),
                visible: true,
                ..Default::default()
            },
        )
        .expect("reopen .opd");
        reopened.id
    };

    let snapshot = files.workspace().session(reopened_id).unwrap().snapshot();
    let names: Vec<&str> = snapshot
        .work_geometry
        .features()
        .iter()
        .map(|f| f.name())
        .collect();
    assert_eq!(
        names,
        vec![
            "SurfaceFillet1",
            "TrimSurface1",
            "UntrimSurface1",
            "ExtendSurface1",
            "AlignSurface1",
            "RebuildSurface1",
            "FairSurface1",
            "SubdSurface1",
        ]
    );
    let kinds: Vec<&str> = snapshot
        .work_geometry
        .features()
        .iter()
        .map(|f| match f.definition() {
            oblikovati_model::feature::part::PartFeatureDefinition::Surfacing(def) => {
                def.operation().browser_kind_name()
            }
            other => panic!("expected Surfacing feature, got {other:?}"),
        })
        .collect();
    assert_eq!(
        kinds,
        vec![
            "Surface Fillet",
            "Trim Surface",
            "Untrim Surface",
            "Extend Surface",
            "Align Surface",
            "Rebuild Surface",
            "Fair Surface",
            "SubD Surface",
        ]
    );
}
