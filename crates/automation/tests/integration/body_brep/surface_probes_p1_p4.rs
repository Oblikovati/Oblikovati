// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for Cross-Tool Probes P1, P2, P3, and P4 (#4253, #4261):
//! - P1: Stitch mixed (existing surface body + ADR-0044 NURBS surface body sharing an edge)
//! - P2: Stitch two new (two ADR-0044 NURBS surface bodies sharing an edge)
//! - P3: Section to sketch (`sketch.projectCutEdges` on a NURBS surface body)
//! - P4: Section updates (moving work plane offset recomputes projected cut edges associatively)

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{
    client::Client,
    json::{EmptyObject, JsonValue},
    types::WORK_REF_XY_PLANE,
    wire::*,
};
use oblikovati_automation::{
    DocumentObserverFactory, FileHost, PartReplayService, PartUpdateAccess,
};
use oblikovati_martensite::{
    PrismResolution, PrismResolutionPolicy, TransientBrepRegistry, analyze_stitch_surfaces,
};
use oblikovati_model::feature::thicken_offset::{
    ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean, ThickenDirection,
    ThickenOutputMode,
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

/// Build a bicubic NURBS surface spanning `x in [x0, x1]`, `y in [y0, y1]` with Z profile.
fn nurbs_patch_def(
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z_fn: impl Fn(f64, f64) -> f64,
) -> serde_json::Value {
    let mut poles = Vec::with_capacity(16);
    for iu in 0..4 {
        let x = x0 + (x1 - x0) * (iu as f64 / 3.0);
        for iv in 0..4 {
            let y = y0 + (y1 - y0) * (iv as f64 / 3.0);
            poles.push(json!({ "x": x, "y": y, "z": z_fn(x, y) }));
        }
    }
    json!({
        "solid": false,
        "faces": [{ "surface": { "kind": "bspline", "bspline": {
            "degreeU": 3, "degreeV": 3, "polesU": 4, "polesV": 4, "poles": poles,
            "knotsU": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            "knotsV": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]
        } } }],
        "lumps": [{ "shells": [{ "faces": [0] }] }]
    })
}

fn new_part_doc(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    name: &str,
) -> u64 {
    let created: DocumentInfo = wire_call(
        host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: name.into(),
            sub_type: String::new(),
        },
    )
    .expect("create part");
    created.id
}

fn add_nurbs_surface(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    name: &str,
    def: serde_json::Value,
) {
    let _: serde_json::Value = wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "nonParametricBaseFeature".into(),
            args: JsonValue(Some(json!({
                "name": name,
                "definition": def,
                "outputType": "surface"
            }))),
        },
    )
    .expect("add NURBS surface");
}

fn add_stitch_and_check_health(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    args: serde_json::Value,
) {
    let _: serde_json::Value = wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: featureargs::KIND_STITCH.into(),
            args: JsonValue(Some(args)),
        },
    )
    .expect("stitch surfaces");
    let health: ModelHealthResult =
        wire_call(host, METHOD_ANALYSIS_MODEL_HEALTH, &ModelHealthArgs {}).unwrap();
    assert_eq!(health.overall, "ok", "unhealthy: {:?}", health.unhealthy);
    assert_eq!(health.sick_count, 0);
}

fn hex_decode(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn probe_p1_stitch_mixed_existing_extrude_surface_and_nurbs_surface() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(200);
    let extrude = TestExtrudeAccess(policy);

    let doc_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        let doc_id = new_part_doc(&host, "probe-p1-mixed-stitch");

        // 1. Existing tool: Extrude a centered 100mm x 100mm rectangle ([-5..5, -5..5] cm) by 20mm,
        //    then extract its z=0 face as a zero-offset surface body (OffsetSrf1).
        let sketch: CreateSketchResult = wire_call(
            &host,
            METHOD_SKETCH_CREATE,
            &CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            },
        )
        .expect("create sketch");
        let _: SketchRectangleResult = wire_call(
            &host,
            METHOD_SKETCH_RECTANGLE,
            &SketchRectangleArgs {
                sketch_index: sketch.sketch_index,
                width: "100 mm".into(),
                height: "100 mm".into(),
            },
        )
        .expect("add rectangle");
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: featureargs::KIND_EXTRUDE.into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sketch.sketch_index,
                    "distance": "20 mm",
                    "operation": "new"
                }))),
            },
        )
        .expect("extrude solid");

        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let solid_key = hex_decode(&bodies.bodies.as_ref().unwrap()[0].key);
        let ref_keys: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let z0_face_hex = ref_keys.bodies.as_ref().unwrap()[0]
            .faces
            .as_ref()
            .unwrap()
            .iter()
            .find(|f| f.point.as_ref().unwrap()[2].abs() < 1e-4)
            .expect("find z=0 face on extruded solid")
            .key
            .clone();
        let z0_face_key = hex_decode(&z0_face_hex);
        drop(host);

        let inputs = oblikovati_automation::ThickenOffsetInputs {
            target_body: solid_key,
            faces: vec![z0_face_key],
            output: ThickenOutputMode::Surface,
            distance: 0.0,
            direction: ThickenDirection::Positive,
            boolean: ThickenBoolean::NewSolid,
            automatic_face_chain: false,
            automatic_blending: false,
            allow_approximation: false,
            approximation_type: ThickenApproximationType::Mean,
            approximation_tolerance: ThickenApproximationTolerance::Optimized,
            approximation_percent: None,
        };
        let prepared = oblikovati_automation::prepare_thicken_offset_definition(
            files.workspace().session(doc_id).unwrap().snapshot(),
            &inputs,
        )
        .expect("prepare zero-offset surface");
        files
            .commands(doc_id)
            .unwrap()
            .run("Create Offset Surface", |snap, ids| {
                prepared.create(snap, ids)
            })
            .expect("create OffsetSrf1");
        doc_id
    };

    // 2. New tool: ADR-0044 NURBS surface spanning [10..20, 0..10, z=0], sharing edge x=10.
    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        add_nurbs_surface(
            &host,
            "NurbsRight",
            nurbs_patch_def(10.0, 20.0, 0.0, 10.0, |_, _| 0.0),
        );

        // 3. Stitch existing OffsetSrf1 + NURBS NurbsRight at tolerance 0.01 mm.
        add_stitch_and_check_health(
            &host,
            json!({
                "surfaceRefs": ["OffsetSrf1", "NurbsRight"],
                "tolerance": "0.01 mm",
                "maintainAsSurface": true
            }),
        );
    }

    assert_stitched_shell_no_shared_free_edge(&mut files, &mut replay, doc_id, 10.0);
}

#[test]
fn probe_p2_stitch_two_nurbs_surfaces_sharing_curved_edge() {
    let (mut files, mut guids, _policy, mut replay, mut registry, mut factory) = new_harness(300);

    let doc_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_transient_brep(&mut registry);
        let doc_id = new_part_doc(&host, "probe-p2-two-nurbs");

        let z_profile = |_x: f64, y: f64| {
            let t = y / 10.0;
            1.5 * t * (1.0 - t)
        };
        add_nurbs_surface(
            &host,
            "PatchLeft",
            nurbs_patch_def(0.0, 10.0, 0.0, 10.0, z_profile),
        );
        add_nurbs_surface(
            &host,
            "PatchRight",
            nurbs_patch_def(10.0, 20.0, 0.0, 10.0, z_profile),
        );

        add_stitch_and_check_health(
            &host,
            json!({ "tolerance": "0.01 mm", "maintainAsSurface": true }),
        );
        doc_id
    };

    assert_stitched_shell_no_shared_free_edge(&mut files, &mut replay, doc_id, 10.0);
}

fn assert_stitched_shell_no_shared_free_edge(
    files: &mut FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    replay: &mut PartReplayService,
    doc_id: u64,
    shared_x: f64,
) {
    replay.ensure_part(files, doc_id).unwrap();
    let eval = replay.current_part(files, doc_id).unwrap();
    let session = files.workspace().session(doc_id).unwrap();
    let guid = files.workspace().identity(doc_id).unwrap().internal_name;
    let surfaces: Vec<_> = eval
        .ordered_body_outputs()
        .filter(|(_, b)| b.is_surface())
        .collect();
    assert_eq!(
        surfaces.len(),
        1,
        "expected Stitch to consume its 2 input surfaces, leaving 1 stitched surface"
    );
    let stitched = surfaces[0].1;
    let analysis = analyze_stitch_surfaces(&[stitched], session.history(), guid, 0.001)
        .expect("analyze stitch");
    assert_eq!(analysis.stitched_edge_count, 1, "expected 1 stitched edge");
    assert!(
        analysis.free_edges.iter().all(|e| {
            let mid = e.polyline[e.polyline.len() / 2];
            (mid[0] - shared_x).abs() > 1e-2
        }),
        "expected 0 free edges along shared boundary x={shared_x}, got {:?}",
        analysis.free_edges
    );
    let key = stitched
        .body_reference_key(session.history(), guid)
        .unwrap();
    let summary = stitched
        .topology_summary(session.history(), guid, key)
        .unwrap();
    assert_eq!(summary.shells, 1, "expected 1 stitched shell");
    assert_eq!(summary.faces, 2, "expected 2 faces in stitched shell");
}

#[test]
fn probe_p3_and_p4_project_cut_edges_on_nurbs_surface_and_associative_plane_update() {
    let (mut files, mut guids, _policy, mut replay, mut registry, mut factory) = new_harness(400);

    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut registry);
    let _doc_id = new_part_doc(&host, "probe-p3-p4-section");

    // Sloped NURBS surface: z(x, y) = 0.2 * x for x in [0..10], y in [0..10].
    // Plane z = Z intersects this surface along the exact line x = 5 * Z, y in [0..10].
    add_nurbs_surface(
        &host,
        "SlopedNurbs",
        nurbs_patch_def(0.0, 10.0, 0.0, 10.0, |x, _y| 0.2 * x),
    );

    let client = Client::new(host);
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec![WORK_REF_XY_PLANE.into()]),
            offset: "10 mm".into(),
            ..Default::default()
        })
        .expect("create offset work plane");
    let wp_index = wp.index;

    let sketch = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp_index)),
            ..Default::default()
        })
        .expect("create sketch on offset work plane");

    // Probe P3: sketch.projectCutEdges projects the NURBS surface cross-section into the sketch.
    let projected = client
        .sketch()
        .project_cut_edges(&ProjectCutEdgesArgs {
            sketch_index: sketch.sketch_index,
        })
        .expect("projectCutEdges on NURBS surface");
    assert!(projected.healthy);
    assert!(
        !projected.created.as_deref().unwrap_or_default().is_empty(),
        "expected projected cut-edge entities"
    );

    let lines_at_z1 = projected_line_x_coords(&client, sketch.sketch_index);
    assert!(!lines_at_z1.is_empty(), "expected projected cut-edge lines");
    for x in &lines_at_z1 {
        assert!(
            (*x - 5.0).abs() < 1e-3,
            "expected cut-edge x ≈ 5.0 cm at z = 1.0 cm, got {x}"
        );
    }

    // Negative check: plane at z = 500 mm cuts no body -> informative error.
    let wp_miss = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec![WORK_REF_XY_PLANE.into()]),
            offset: "500 mm".into(),
            ..Default::default()
        })
        .expect("create non-intersecting work plane");
    let sketch_miss = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp_miss.index)),
            ..Default::default()
        })
        .expect("create miss sketch");
    let err = client
        .sketch()
        .project_cut_edges(&ProjectCutEdgesArgs {
            sketch_index: sketch_miss.sketch_index,
        })
        .expect_err("non-intersecting plane must fail");
    assert!(
        err.to_string().contains("cuts no solid or surface body"),
        "{err}"
    );

    // Probe P4: move work plane offset from 10 mm to 16 mm -> intersection moves to x = 8.0 cm.
    client
        .work_planes()
        .redefine(&RedefineWorkPlaneArgs {
            index: wp_index,
            scalars: Some(vec![ScalarEdit {
                index: 0,
                value: "16 mm".into(),
            }]),
            ..Default::default()
        })
        .expect("redefine work plane offset");
    client
        .documents()
        .update(&UpdateDocumentArgs::default())
        .expect("documents.update");
    let lines_at_z16 = projected_line_x_coords(&client, sketch.sketch_index);
    assert!(!lines_at_z16.is_empty(), "expected updated cut-edge lines");
    for x in &lines_at_z16 {
        assert!(
            (*x - 8.0).abs() < 1e-3,
            "expected x ≈ 8.0 cm at z = 1.6 cm, got {x}"
        );
    }
}

fn projected_line_x_coords(
    client: &Client<FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>>,
    sketch_index: i64,
) -> Vec<f64> {
    let listed = client
        .sketch()
        .entities(&SketchArgs { sketch_index })
        .expect("sketch.entities");
    listed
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
        .collect()
}
