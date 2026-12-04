// SPDX-License-Identifier: GPL-2.0-only
//! Shared Oblikovati automation/session/kernel harness helpers for `advanced-surfacing` BDD steps.

use oblikovati_api::{
    client::Caller,
    json::{EmptyObject, JsonValue},
    types::Matrix,
    wire::*,
};
use oblikovati_automation::{
    DocumentObserverFactory, ExtrudeRegionAccess, FileHost, PartReplayService, PartUpdateAccess,
    ThickenOffsetInputs, decode_wire_arguments, encode_wire_reply,
    prepare_thicken_offset_definition,
};
use oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy, TransientBrepRegistry,
    analyze_stitch_surfaces, certified_sketch_regions_with_datums,
    certified_sketch_regions_with_policy,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        sketch_prism::SketchPrismSelection,
        thicken_offset::{
            ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean,
            ThickenDirection, ThickenOutputMode,
        },
        work_geometry::WorkGeometryEvaluation,
    },
    history::{DocumentSnapshot, SnapshotReplay},
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;
use std::path::Path;

#[derive(Default)]
pub(super) struct SilentObserver;

impl TransactionObserver for SilentObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}

impl WorkspaceObserver for SilentObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn closed(&mut self, _: u64, _: Option<u64>) {}
    fn saved(&mut self, _: u64) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct SilentFactory;

impl DocumentObserverFactory for SilentFactory {
    type Observer = SilentObserver;
    fn create(&mut self) -> Result<Self::Observer, String> {
        Ok(SilentObserver)
    }
}

pub(super) struct TestGuids(pub u64);

impl GuidSource for TestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

#[derive(Clone, Copy)]
pub(super) struct TestExtrudeAccess(pub PrismResolutionPolicy);

impl ExtrudeRegionAccess for TestExtrudeAccess {
    fn region(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        index: usize,
    ) -> Result<SketchPrismSelection, String> {
        let regions = certified_sketch_regions_with_policy(snapshot, sketch, self.0)
            .map_err(|cause| cause.to_string())?;
        Ok(regions
            .get(index)
            .ok_or_else(|| format!("profile {index} out of range"))?
            .selection())
    }

    fn region_with_datums(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        index: usize,
        datums: &WorkGeometryEvaluation,
    ) -> Result<SketchPrismSelection, String> {
        let regions = certified_sketch_regions_with_datums(snapshot, sketch, self.0, datums)
            .map_err(|cause| cause.to_string())?;
        Ok(regions
            .get(index)
            .ok_or_else(|| format!("profile {index} out of range"))?
            .selection())
    }

    fn validate(
        &self,
        candidate: &DocumentSnapshot,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<usize, String> {
        let replay = SnapshotReplay::new(candidate).map_err(|cause| cause.to_string())?;
        let mut backend =
            CertifiedNamedSolidEvaluator::with_policy(replay.history(), document, self.0);
        let result = backend
            .evaluate_private_candidate(candidate)
            .map_err(|cause| cause.to_string())?;
        if result.body(feature).is_none() {
            return Err("expected certified body".into());
        }
        Ok(result.ordered_bodies().count())
    }

    fn replay_policy(&self) -> Option<PrismResolutionPolicy> {
        Some(self.0)
    }
}

pub(super) type TestFiles = FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>;
pub(super) type TestHost<'a> = FileHost<'a, SilentObserver, SilentObserver, MemoryDocumentFiles>;

pub(super) fn default_policy() -> PrismResolutionPolicy {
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

pub(super) fn wire_call<A: Serialize, R: DeserializeOwned + Default>(
    host: &TestHost<'_>,
    method: &str,
    args: &A,
) -> Result<R, oblikovati_api::Error> {
    let encoded = encode_wire_reply(args).map_err(|err| oblikovati_api::Error(err.to_string()))?;
    let reply = host.call(method, &encoded)?;
    decode_wire_arguments(method, &reply)
}

pub(super) fn create_doc(host: &TestHost<'_>, doc_type: &str, name: &str) -> u64 {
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

pub(super) fn add_feature(host: &TestHost<'_>, kind: &str, args: serde_json::Value) {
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

pub(super) fn assert_healthy(host: &TestHost<'_>) {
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

pub(super) fn approx(actual: f64, expected: f64, tol: f64) {
    assert!(
        (actual - expected).abs() <= tol,
        "expected {expected} ± {tol}, got {actual}"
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

pub(super) fn extrude_centered_box(host: &TestHost<'_>, width: &str, height: &str, depth: &str) {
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

pub(super) fn create_zero_offset_top_surface(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
    registry: &mut TransientBrepRegistry,
    factory: &mut SilentFactory,
    doc_id: u64,
) {
    let (solid_key, z2_face_key) = {
        let host = FileHost::new(files, guids, "test")
            .with_observer_factory(factory)
            .with_part_topology(replay)
            .with_extrusion(extrude)
            .with_transient_brep(registry);
        extrude_centered_box(&host, "100 mm", "100 mm", "20 mm");
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let solid_key = hex_decode(&bodies.bodies.as_ref().unwrap()[0].key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let z2_face_key = hex_decode(
            &refs.bodies.as_ref().unwrap()[0]
                .faces
                .as_ref()
                .unwrap()
                .iter()
                .find(|f| (f.point.as_ref().unwrap()[2] - 2.0).abs() < 1e-4)
                .expect("z=2 face")
                .key,
        );
        (solid_key, z2_face_key)
    };
    let inputs = thicken_inputs(
        solid_key,
        vec![z2_face_key],
        ThickenOutputMode::Surface,
        0.0,
    );
    let prepared = prepare_thicken_offset_definition(
        files.workspace().session(doc_id).unwrap().snapshot(),
        &inputs,
    )
    .expect("prepare OffsetSrf1");
    files
        .commands(doc_id)
        .unwrap()
        .run("Offset Surface", |snap, ids| prepared.create(snap, ids))
        .expect("commit OffsetSrf1");
}

pub(super) fn nurbs_patch_def(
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

pub(super) fn add_nurbs_base_surface(host: &TestHost<'_>, name: &str, def: serde_json::Value) {
    add_feature(
        host,
        "nonParametricBaseFeature",
        json!({ "name": name, "definition": def, "outputType": "surface" }),
    );
}

pub(super) fn assert_stitched_shell_no_shared_free_edge(
    files: &mut TestFiles,
    replay: &mut PartReplayService,
    doc_id: u64,
    shared_mid: [f64; 3],
) {
    replay.ensure_part(files, doc_id).unwrap();
    let eval = replay.current_part(files, doc_id).unwrap();
    let session = files.workspace().session(doc_id).unwrap();
    let guid = files.workspace().identity(doc_id).unwrap().internal_name;
    let surfaces: Vec<_> = eval
        .ordered_body_outputs()
        .filter(|(_, b)| b.is_surface())
        .collect();
    assert!(
        surfaces.len() >= 3,
        "expected >= 3 surface bodies (2 inputs + 1 stitched), got {}",
        surfaces.len()
    );
    let n = surfaces.len();
    let analysis = analyze_stitch_surfaces(
        &[surfaces[n - 3].1, surfaces[n - 2].1],
        session.history(),
        guid,
        0.001,
    )
    .expect("analyze stitch");
    assert_eq!(analysis.stitched_edge_count, 1, "expected 1 stitched edge");
    assert!(
        analysis.free_edges.iter().all(|e| {
            let mid = e.polyline[e.polyline.len() / 2];
            let dx = mid[0] - shared_mid[0];
            let dy = mid[1] - shared_mid[1];
            let dz = mid[2] - shared_mid[2];
            (dx * dx + dy * dy + dz * dz).sqrt() > 1e-2
        }),
        "expected 0 free edges along shared boundary {shared_mid:?}, got {:?}",
        analysis.free_edges
    );
    let stitched = surfaces[n - 1].1;
    let key = stitched
        .body_reference_key(session.history(), guid)
        .unwrap();
    let summary = stitched
        .topology_summary(session.history(), guid, key)
        .unwrap();
    assert_eq!(summary.shells, 1, "expected 1 stitched shell");
    assert_eq!(summary.faces, 2, "expected 2 faces in stitched shell");
}
