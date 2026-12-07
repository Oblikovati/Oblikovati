// SPDX-License-Identifier: GPL-2.0-only
//! Wave 1 end-to-end automation + Martensite integration tests:
//! 1. Analytic Extrude + Skin NURBS interoperability (Fillet, Align, Extend, Trim)
//! 2. Parametric expression `"0.05 * panel_width"` driving Skin crown + recompute
//! 3. Non-destructive `cvSculpt` in-place superseding + rename resilience
//! 4. Bidirectional `sketch.project` + `sketch.projectSilhouette` + `sketch.projectCutEdges`
//!    on Class-A Skin with WorkPlane offset recompute + `convertFreeformToNurbs`
//!
//! (#4248, #4249, #4251, #4252, #4253, #4261).

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{
    client::Client,
    json::{EmptyObject, JsonValue},
    types::WORK_REF_XY_PLANE,
    wire::*,
};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::{
    feature::{
        freeform::{FreeformBoxSpec, FreeformDefinition},
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    surfacing::NurbsCurve3D,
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

fn new_harness(
    seed: u64,
) -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    TestGuids,
    PrismResolutionPolicy,
    PartReplayService,
    TransientBrepRegistry,
    SilentFactory,
) {
    let policy = test_policy();
    (
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default()),
        TestGuids(seed),
        policy,
        PartReplayService::with_policy(policy).unwrap(),
        TransientBrepRegistry::new(),
        SilentFactory,
    )
}

fn create_part_doc(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    name: &str,
) -> u64 {
    let doc: DocumentInfo = wire_call(
        host,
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

fn add_feat(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    kind: &str,
    args: serde_json::Value,
) -> FeatureInfo {
    wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: kind.into(),
            args: JsonValue(Some(args)),
        },
    )
    .unwrap_or_else(|e| panic!("features.add({kind}): {e}"))
}

#[test]
fn w1_analytic_extrude_and_skin_nurbs_interoperate_via_automation() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(801);
    let extrude = TestExtrudeAccess(policy);
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);
    create_part_doc(&host, "w1-analytic-interop");

    let sk: CreateSketchResult = wire_call(
        &host,
        METHOD_SKETCH_CREATE,
        &CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let _: SketchRectangleResult = wire_call(
        &host,
        METHOD_SKETCH_RECTANGLE,
        &SketchRectangleArgs {
            sketch_index: sk.sketch_index,
            width: "100 mm".into(),
            height: "100 mm".into(),
        },
    )
    .unwrap();
    let ext = add_feat(
        &host,
        featureargs::KIND_EXTRUDE,
        json!({ "sketchIndex": sk.sketch_index, "distance": "60 mm", "operation": "new" }),
    );
    add_feat(
        &host,
        "skin",
        json!({
            "name": "DeckSkin",
            "sections": [
                NurbsCurve3D::line([0.0, 0.0, 6.0], [10.0, 0.0, 6.0]),
                NurbsCurve3D::line([0.0, 8.0, 6.0], [10.0, 8.0, 6.0]),
            ]
        }),
    );
    let ext_ref = json!({"kind": "surfaceBody", "feature": ext.name, "faceIndex": 0});
    let deck_ref = json!({"kind": "surfaceBody", "feature": "DeckSkin", "faceIndex": 0});
    add_feat(
        &host,
        "surfaceFillet",
        json!({ "bodyRefs": [ext_ref, deck_ref], "radius": 0.75, "name": "FilletMixed" }),
    );
    add_feat(
        &host,
        "alignSurface",
        json!({
            "bodyRefs": [ext_ref, deck_ref],
            "masterEdge": "vMax",
            "slaveEdge": "vMin",
            "continuity": "g1Tangent",
            "name": "AlignMixed"
        }),
    );
    add_feat(
        &host,
        "extendSurface",
        json!({
            "bodyRefs": [ext_ref],
            "edge": "uMax",
            "distance": 1.5,
            "mode": "linear",
            "name": "ExtAnalytic"
        }),
    );
    add_feat(
        &host,
        "trimSurface",
        json!({
            "bodyRefs": [ext_ref],
            "tool": {"kind": "plane", "params": {"origin": [0.0, 0.0, 3.0], "normal": [0.0, 0.0, 1.0]}},
            "keep": "keepInside",
            "name": "TrimAnalytic"
        }),
    );
}

#[test]
fn w1_parameter_expression_drives_skin_crown_and_cv_sculpt_supersedes_with_rename() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(802);
    let extrude = TestExtrudeAccess(policy);
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);
    let doc_id = create_part_doc(&host, "w1-param-and-sculpt");

    // 1. Add parameter panel_width = 400 mm and Skin with crown = "0.05 * panel_width" (20 mm = 2.0 cm)
    let client = Client::new(host);
    client
        .parameters()
        .add(&ParameterSetArgs {
            name: "panel_width".into(),
            expression: "400 mm".into(),
            ..Default::default()
        })
        .expect("add panel_width");
    let skin_raw = client
        .features()
        .add(&AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "name": "Skin1",
                "sections": [
                    NurbsCurve3D::line([0.0, 0.0, 0.0], [40.0, 0.0, 0.0]),
                    NurbsCurve3D::line([0.0, 20.0, 0.0], [40.0, 20.0, 0.0]),
                ],
                "parameterExpressions": { "crown": "0.05 * panel_width" }
            }))),
        })
        .expect("add Skin1 with parameterExpressions");
    let skin_id = skin_raw.0.as_ref().unwrap()["id"].as_u64().unwrap();

    let eval_z =
        |client: &Client<FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>>| {
            let refs = client
                .model()
                .reference_keys()
                .expect("model.referenceKeys");
            let face_key = refs.bodies.as_ref().unwrap()[0].faces.as_ref().unwrap()[0]
                .key
                .clone();
            let eval = client
                .body()
                .face_evaluate(&FaceEvaluateArgs {
                    body_index: 0,
                    face_key,
                    mode: FACE_EVAL_POINT_AT_PARAM.into(),
                    inputs: Some(vec![0.5, 0.5]),
                    ..Default::default()
                })
                .expect("body.faceEvaluate on Skin1");
            eval.points.unwrap()[2]
        };
    let z_400 = eval_z(&client);
    assert!(
        (z_400.abs() - 2.0).abs() < 1e-3,
        "expected 2.0 cm crown at panel_width=400mm, got z={z_400}"
    );

    // 2. Edit panel_width = 500 mm -> crown recomputes to 25 mm (2.5 cm)
    client
        .parameters()
        .set(&ParameterSetArgs {
            name: "panel_width".into(),
            expression: "500 mm".into(),
            ..Default::default()
        })
        .expect("update panel_width");
    client
        .documents()
        .update(&UpdateDocumentArgs::default())
        .expect("documents.update");
    let z_500 = eval_z(&client);
    assert!(
        (z_500.abs() - 2.5).abs() < 1e-3,
        "expected 2.5 cm crown at panel_width=500mm, got z={z_500}"
    );

    // 3. Apply CvSculpt (+2.0 mm = +0.2 cm along normal) on interior CV -> supersedes Skin1 in place!
    let _ = client
        .features()
        .add(&AddFeatureArgs {
            kind: "cvSculpt".into(),
            args: JsonValue(Some(json!({
                "name": "CvSculpt1",
                "bodyRefs": ["Skin1"],
                "offsets": [{ "uIndex": 1, "vIndex": 1, "deltaUvn": [0.0, 0.0, 0.2] }]
            }))),
        })
        .expect("add CvSculpt1");
    let bodies = client.body().list(&EmptyObject {}).expect("body.list");
    assert_eq!(
        bodies.bodies.as_deref().unwrap_or_default().len(),
        1,
        "CvSculpt1 must supersede Skin1 in place (body count stays 1)"
    );

    // 4. Rename Skin1 -> HoodOuter and verify documents.update still succeeds cleanly!
    client
        .features()
        .rename(&RenameFeatureArgs {
            id: skin_id,
            name: "HoodOuter".into(),
        })
        .expect("rename Skin1 -> HoodOuter");
    let update = client
        .documents()
        .update(&UpdateDocumentArgs::default())
        .expect("documents.update after rename");
    assert!(update.errors.as_deref().unwrap_or_default().is_empty());
    let _ = doc_id;
}

#[test]
fn w1_bidirectional_projections_on_skin_and_convert_freeform_to_nurbs() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(803);
    let extrude = TestExtrudeAccess(policy);
    let doc_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        let client = Client::new(host);
        let doc = client
            .documents()
            .create(&CreateDocumentArgs {
                type_: "part".into(),
                name: "w1-projections-and-freeform".into(),
                ..Default::default()
            })
            .unwrap();

        // 1. Create a Class-A sloped Skin surface: x in [0..10], y in [0..8], z = 0.2 * x.
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "skin".into(),
                args: JsonValue(Some(json!({
                    "name": "Skin1",
                    "sections": [
                        NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 2.0]),
                        NurbsCurve3D::line([0.0, 8.0, 0.0], [10.0, 8.0, 2.0]),
                    ]
                }))),
            })
            .expect("add Skin1");

        // 2. Offset WorkPlane at 10 mm -> sketch.projectCutEdges -> x ≈ 5.0 cm
        let wp = client
            .work_planes()
            .create(&CreateWorkPlaneArgs {
                kind: "plane-offset".into(),
                refs: Some(vec![WORK_REF_XY_PLANE.into()]),
                offset: "10 mm".into(),
                ..Default::default()
            })
            .unwrap();
        let sk_cut = client
            .sketch()
            .create(&CreateSketchArgs {
                work_plane_index: Some(Box::new(wp.index)),
                ..Default::default()
            })
            .unwrap();
        let cut = client
            .sketch()
            .project_cut_edges(&ProjectCutEdgesArgs {
                sketch_index: sk_cut.sketch_index,
            })
            .expect("projectCutEdges on Skin1");
        assert!(cut.healthy && !cut.created.as_deref().unwrap_or_default().is_empty());

        // Move WorkPlane offset to 16 mm -> cut edge shifts to x ≈ 8.0 cm
        client
            .work_planes()
            .redefine(&RedefineWorkPlaneArgs {
                index: wp.index,
                scalars: Some(vec![ScalarEdit {
                    index: 0,
                    value: "16 mm".into(),
                }]),
                ..Default::default()
            })
            .unwrap();
        client
            .documents()
            .update(&UpdateDocumentArgs::default())
            .unwrap();
        let entities = client
            .sketch()
            .entities(&SketchArgs {
                sketch_index: sk_cut.sketch_index,
            })
            .unwrap();
        let xs: Vec<f64> = entities
            .entities
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.kind == "line")
            .flat_map(|e| {
                e.points
                    .unwrap_or_default()
                    .into_iter()
                    .flatten()
                    .filter_map(|p| p.first().copied())
            })
            .collect();
        assert!(
            !xs.is_empty() && xs.iter().all(|x| (*x - 8.0).abs() < 1e-2),
            "got xs={xs:?}"
        );

        // 3. sketch.projectSilhouette on Skin1 onto XY sketch
        let sk_sil = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .unwrap();
        let sil = client
            .sketch()
            .project_silhouette(&ProjectSilhouetteArgs {
                sketch_index: sk_sil.sketch_index,
                face_ref: "Skin1".into(),
                proximity_point: Some(vec![5.0, 4.0, 1.0]),
                include_boundary: true,
            })
            .expect("projectSilhouette on Skin1");
        assert!(sil.healthy && !sil.created.as_deref().unwrap_or_default().is_empty());

        // 4. sketch.project on Skin1 onto XY sketch (projects 3D boundary edges!)
        let sk_proj = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .unwrap();
        let proj = client
            .sketch()
            .project(&ProjectGeometryArgs {
                sketch_index: sk_proj.sketch_index,
                refs: Some(vec!["Skin1".into()]),
                mode: String::new(),
            })
            .expect("sketch.project on Skin1");
        assert!(proj.healthy && !proj.created.as_deref().unwrap_or_default().is_empty());
        doc.id
    };

    // 5. Add a Freeform Box feature and convert it to a first-class NURBS SurfaceBody via convertFreeformToNurbs!
    let ff_def = FreeformDefinition::from_box(
        FreeformBoxSpec {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            ..Default::default()
        },
        true,
    )
    .unwrap();
    files
        .commands(doc_id)
        .unwrap()
        .run("Create Form1", |snap, ids| {
            snap.create_freeform("Form1", ff_def, ids)
        })
        .unwrap();

    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);
    let client = Client::new(host);
    let conv = client
        .features()
        .add(&AddFeatureArgs {
            kind: "convertFreeformToNurbs".into(),
            args: JsonValue(Some(json!({
                "freeformFeature": "Form1",
                "subdivLevels": 1,
                "name": "FormNurbs1"
            }))),
        })
        .expect("convertFreeformToNurbs must succeed");
    assert_eq!(
        conv.0.as_ref().unwrap()["name"].as_str(),
        Some("FormNurbs1")
    );
}
