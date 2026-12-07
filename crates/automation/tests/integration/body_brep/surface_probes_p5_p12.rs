// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for Cross-Tool Probes P5–P12 (#4253, #4261):
//! - P5: Trim a NURBS surface body with a projected sketch curve
//! - P6: Thicken a `Surfacing` surface body to a closed solid
//! - P7: Cut/split an extruded solid using a `Surfacing` surface body (`Sculpt`)
//! - P8: Stitch Extrude surface + `Skin1` surface, thicken, and fillet the shared edge
//! - P9–P12: in `surface_probes_p9_p12.rs` (Mirror/Pattern, Save/Reopen, Drawing HLR, Assembly)

#[path = "surface_probes_p8.rs"]
mod p8;
#[path = "surface_probes_p9_p12.rs"]
mod p9_p12;

use super::{SilentObserver, TestExtrudeAccess, TestGuids, approx, wire_call};
use oblikovati_api::{
    client::Client,
    json::{EmptyObject, JsonValue},
    types::Matrix,
    wire::*,
};
use oblikovati_automation::{
    DocumentObserverFactory, FileHost, PartReplayService, PartUpdateAccess, SculptFeatureInputs,
    ThickenOffsetInputs, prepare_sculpt_definition, prepare_thicken_offset_definition,
};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::{
    feature::{
        sculpt::{SculptOperation, SculptSurfaceSelection, SculptSurfaceSide},
        thicken_offset::{
            ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean,
            ThickenDirection, ThickenOutputMode,
        },
    },
    surfacing::{
        NurbsCurve3D,
        primary_surfaces::primitive_plane,
        trim_extend::{TrimKeepRegion, trim_surface_by_3d_curve},
    },
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use serde_json::json;

pub(super) struct SilentFactory;
impl DocumentObserverFactory for SilentFactory {
    type Observer = SilentObserver;
    fn create(&mut self) -> Result<Self::Observer, String> {
        Ok(SilentObserver)
    }
}

pub(super) type TestHarness = (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    TestGuids,
    PrismResolutionPolicy,
    PartReplayService,
    TransientBrepRegistry,
    SilentFactory,
);

pub(super) fn new_harness(seed: u64) -> TestHarness {
    let policy = PrismResolutionPolicy::ModelRelative {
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
    };
    (
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default()),
        TestGuids(seed),
        policy,
        PartReplayService::with_policy(policy).unwrap(),
        TransientBrepRegistry::new(),
        SilentFactory,
    )
}

pub(super) fn create_doc(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    doc_type: &str,
    name: &str,
) -> u64 {
    let created: DocumentInfo = wire_call(
        host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: doc_type.into(),
            name: name.into(),
            sub_type: String::new(),
        },
    )
    .expect("create document");
    created.id
}

pub(super) fn add_feature(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    kind: &str,
    args: serde_json::Value,
) {
    let encoded = serde_json::to_string(&args).unwrap();
    let _: serde_json::Value = wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: kind.into(),
            args: JsonValue::parse(&encoded).unwrap(),
        },
    )
    .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
}

pub(super) fn assert_healthy(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
) {
    let health: ModelHealthResult =
        wire_call(host, METHOD_ANALYSIS_MODEL_HEALTH, &ModelHealthArgs {}).unwrap();
    assert_eq!(health.overall, "ok", "unhealthy: {:?}", health.unhealthy);
    assert_eq!(health.sick_count, 0);
}

pub(super) fn hex_decode(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

pub(super) fn extrude_centered_box(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    width: &str,
    height: &str,
    depth: &str,
) {
    let sk: CreateSketchResult = wire_call(
        host,
        METHOD_SKETCH_CREATE,
        &CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    )
    .expect("create sketch");
    let _: SketchRectangleResult = wire_call(
        host,
        METHOD_SKETCH_RECTANGLE,
        &SketchRectangleArgs {
            sketch_index: sk.sketch_index,
            width: width.into(),
            height: height.into(),
        },
    )
    .expect("add rectangle");
    add_feature(
        host,
        featureargs::KIND_EXTRUDE,
        json!({
            "sketchIndex": sk.sketch_index,
            "distance": depth,
            "operation": "new"
        }),
    );
}

pub(super) fn identity_matrix() -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

pub(super) fn translated_matrix(x: f64, y: f64, z: f64) -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, z, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

pub(super) fn thicken_inputs(
    target_body: Vec<u8>,
    faces: Vec<Vec<u8>>,
    output: ThickenOutputMode,
    distance: f64,
) -> ThickenOffsetInputs {
    ThickenOffsetInputs {
        target_body,
        faces,
        output,
        distance,
        direction: ThickenDirection::Positive,
        boolean: ThickenBoolean::NewSolid,
        automatic_face_chain: false,
        automatic_blending: false,
        allow_approximation: false,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Optimized,
        approximation_percent: None,
    }
}

#[test]
fn probe_p5_trim_nurbs_surface_with_sketch_curve() {
    let (mut files, mut guids, _policy, mut replay, mut registry, mut factory) = new_harness(500);
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut registry);
    let _doc_id = create_doc(&host, "part", "probe-p5-trim-sketch");

    add_feature(
        &host,
        "surfacePrimitive",
        json!({
            "primitive": "plane",
            "origin": [0.0, 0.0, 0.0],
            "uAxis": [1.0, 0.0, 0.0],
            "vAxis": [0.0, 1.0, 0.0],
            "width": 10.0,
            "height": 4.0,
        }),
    );
    let client = Client::new(host);
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![40.0, 0.0]), Some(vec![40.0, 40.0])]),
            ..Default::default()
        })
        .expect("add sketch trim line");

    let listed = client
        .sketch()
        .entities(&SketchArgs {
            sketch_index: sk.sketch_index,
        })
        .expect("sketch entities");
    let line = listed
        .entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.kind == "line")
        .expect("sketch line");
    let pts = line.points.unwrap();
    let p0 = pts[0].as_ref().unwrap();
    let p1 = pts[1].as_ref().unwrap();
    let curve_3d = NurbsCurve3D::line([p0[0], p0[1], 2.0], [p1[0], p1[1], 2.0]);
    let patch = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0).unwrap();
    let trimmed_body = trim_surface_by_3d_curve(
        &patch,
        &curve_3d,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepInside,
    )
    .expect("trim surface by 3D sketch curve");

    let mut reg = TransientBrepRegistry::new();
    let built = reg
        .create_from_model_definition(&trimmed_body)
        .expect("build trimmed body");
    assert!(built.issues.is_none(), "issues: {:?}", built.issues);
    reg.certify_handle(built.handle).expect("certify trimmed");
    let metrics = reg.surfacing_metrics(built.handle).expect("metrics");
    approx(metrics.surface_area, 16.0, 1e-2);
    approx(metrics.bbox_min[0], 0.0, 1e-3);
    approx(metrics.bbox_max[0], 4.0, 1e-3);
}

#[test]
fn probe_p6_thicken_surfacing_body_to_closed_solid() {
    let (mut files, mut guids, _policy, mut replay, mut registry, mut factory) = new_harness(600);

    let (doc_id, body_key, face_key) = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_transient_brep(&mut registry);
        let doc_id = create_doc(&host, "part", "probe-p6-thicken");

        add_feature(
            &host,
            "surfacePrimitive",
            json!({
                "primitive": "plane",
                "origin": [0.0, 0.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 10.0,
                "height": 4.0,
            }),
        );
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let body_key = hex_decode(&bodies.bodies.as_ref().unwrap()[0].key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let face_key = hex_decode(&refs.bodies.as_ref().unwrap()[0].faces.as_ref().unwrap()[0].key);
        (doc_id, body_key, face_key)
    };

    let inputs = thicken_inputs(body_key, vec![face_key], ThickenOutputMode::Solid, 0.5);
    let prepared = prepare_thicken_offset_definition(
        files.workspace().session(doc_id).unwrap().snapshot(),
        &inputs,
    )
    .expect("prepare thicken");
    files
        .commands(doc_id)
        .unwrap()
        .run("Thicken Surface", |snap, ids| prepared.create(snap, ids))
        .expect("commit thicken");

    replay.ensure_part(&mut files, doc_id).unwrap();
    let eval = replay.current_part(&files, doc_id).unwrap();
    let session = files.workspace().session(doc_id).unwrap();
    let guid = files.workspace().identity(doc_id).unwrap().internal_name;
    let solids: Vec<_> = eval
        .ordered_body_outputs()
        .filter(|(_, b)| !b.is_surface())
        .collect();
    assert_eq!(solids.len(), 1, "expected 1 thickened solid body");
    let solid_key = solids[0]
        .1
        .body_reference_key(session.history(), guid)
        .unwrap();
    let props = solids[0]
        .1
        .physical_properties(session.history(), guid, solid_key)
        .expect("physical properties");
    approx(props.geometry.volume, 20.0, 1e-2);
}

#[test]
fn probe_p7_cut_extruded_solid_with_nurbs_surface_body() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(700);
    let extrude = TestExtrudeAccess(policy);

    let (doc_id, solid_key, surf_key) = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        let doc_id = create_doc(&host, "part", "probe-p7-sculpt-cut");

        extrude_centered_box(&host, "100 mm", "100 mm", "40 mm");
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([-1.0, -1.0, 1.5], [11.0, -1.0, 1.5]),
                    NurbsCurve3D::line([-1.0, 11.0, 1.5], [11.0, 11.0, 1.5]),
                ]
            }),
        );
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let list = bodies.bodies.as_ref().unwrap();
        assert_eq!(list.len(), 2, "expected 1 solid + 1 surfacing body");
        (doc_id, hex_decode(&list[0].key), hex_decode(&list[1].key))
    };

    let inputs = SculptFeatureInputs {
        operation: SculptOperation::Remove,
        surfaces: vec![SculptSurfaceSelection {
            body: surf_key,
            side: SculptSurfaceSide::Direction1,
        }],
        target_solid: Some(solid_key),
    };
    let prepared = prepare_sculpt_definition(
        files.workspace().session(doc_id).unwrap().snapshot(),
        &inputs,
    )
    .expect("prepare sculpt");
    files
        .commands(doc_id)
        .unwrap()
        .run("Sculpt Cut", |snap, ids| prepared.create(snap, ids))
        .expect("commit sculpt");

    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        assert_healthy(&host);
    }

    let eval = replay.current_part(&files, doc_id).unwrap();
    let session = files.workspace().session(doc_id).unwrap();
    let guid = files.workspace().identity(doc_id).unwrap().internal_name;
    let solid = eval
        .ordered_body_outputs()
        .find(|(_, b)| !b.is_surface())
        .expect("sculpted solid")
        .1;
    let key = solid.body_reference_key(session.history(), guid).unwrap();
    let props = solid
        .physical_properties(session.history(), guid, key)
        .expect("physical properties");
    approx(props.geometry.volume, 150.0, 1e-1);
}
