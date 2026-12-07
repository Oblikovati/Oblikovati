// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for geometric face selectors (`toFaceGeom` / `fromFaceGeom`) on Extrude (#4219).
use oblikovati_api::{
    client::Client,
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, CreateDocumentArgs, CreateSketchArgs,
        ParameterSetArgs, TransactionEventPayload,
    },
};
use oblikovati_automation::{
    ExtrudeRegionAccess, FileHost, PartReplayService, PartUpdateAccess, creation_package,
};
use oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy, SketchRegionBoundary,
    certified_sketch_regions_with_datums, certified_sketch_regions_with_policy,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        sketch_prism::{SketchPrismExtent, SketchPrismSelection},
        work_geometry::WorkGeometryEvaluation,
        work_plane::WorkPlaneReference,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{
        DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError, RecipeIdAllocator,
    },
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde_json::{Value, json};
use std::path::Path;

struct NoopObserver;
impl TransactionObserver for NoopObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for NoopObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn saved(&mut self, _: u64) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn closed(&mut self, _: u64, _: Option<u64>) {}
}

struct SeqGuids(u64);
impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        let text = format!("00000000-0000-4000-8000-{:012x}", self.0);
        Ok(text.parse().expect("valid uuid"))
    }
}

struct TestExtrudeBackend(PrismResolutionPolicy);
impl TestExtrudeBackend {
    fn select(
        regions: &[SketchRegionBoundary],
        index: usize,
    ) -> Result<SketchPrismSelection, String> {
        regions
            .get(index)
            .map(|r| r.selection().clone())
            .ok_or_else(|| format!("profile index {index}: expected 0..{}", regions.len()))
    }
}
impl ExtrudeRegionAccess for TestExtrudeBackend {
    fn region(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        index: usize,
    ) -> Result<SketchPrismSelection, String> {
        let regions = certified_sketch_regions_with_policy(snapshot, sketch, self.0)
            .map_err(|e| e.to_string())?;
        Self::select(&regions, index)
    }
    fn region_with_datums(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        index: usize,
        datums: &WorkGeometryEvaluation,
    ) -> Result<SketchPrismSelection, String> {
        let regions = certified_sketch_regions_with_datums(snapshot, sketch, self.0, datums)
            .map_err(|e| e.to_string())?;
        Self::select(&regions, index)
    }
    fn validate(
        &self,
        candidate: &DocumentSnapshot,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<usize, String> {
        let ids = RecipeIdAllocator::restore(None, candidate.parameters.ids())
            .map_err(|e| e.to_string())?;
        let history =
            DocumentEditHistory::new(candidate.clone(), ids).map_err(|e| e.to_string())?;
        let mut eval = CertifiedNamedSolidEvaluator::with_policy(&history, document, self.0);
        let replay = eval
            .evaluate_private_candidate(candidate)
            .map_err(|e| e.to_string())?;
        if replay.body(feature).is_none() {
            return Err(format!("extrusion {feature:?}: expected a certified body"));
        }
        Ok(replay.ordered_bodies().count())
    }
    fn replay_policy(&self) -> Option<PrismResolutionPolicy> {
        Some(self.0)
    }
}

struct TestFixture {
    files: FileWorkspace<NoopObserver, NoopObserver, MemoryDocumentFiles>,
    guids: SeqGuids,
    doc: u64,
    replay: PartReplayService,
    backend: TestExtrudeBackend,
}

impl TestFixture {
    fn new() -> Self {
        let policy = PrismResolutionPolicy::Fixed(PrismResolution {
            version: 1,
            weld: 1e-6,
            sew: 1e-7,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-5,
        });
        let mut guids = SeqGuids(0x4219_0000);
        let mut files = FileWorkspace::new(NoopObserver, MemoryDocumentFiles::default());
        let package = creation_package(&CreateDocumentArgs {
            type_: "part".into(),
            name: "ExtrudeFaceGeom".into(),
            ..Default::default()
        })
        .expect("part package");
        let doc = files
            .create(
                Path::new("/fixtures/extrude_face_geom.obk"),
                package,
                NoopObserver,
                "test",
                &mut guids,
            )
            .expect("create part")
            .session_id;
        Self {
            files,
            guids,
            doc,
            replay: PartReplayService::with_policy(policy).expect("replay service"),
            backend: TestExtrudeBackend(policy),
        }
    }

    fn add_rect_sketch(&mut self, p0: [f64; 2], p1: [f64; 2]) -> i64 {
        let host = FileHost::new(&mut self.files, &mut self.guids, "test")
            .with_extrusion(&self.backend)
            .with_part_update(&mut self.replay);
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
                kind: "rectangle".into(),
                points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
                ..Default::default()
            })
            .expect("add rectangle");
        sk.sketch_index
    }

    fn add_extrude(&mut self, args: Value) -> Result<Value, String> {
        let host = FileHost::new(&mut self.files, &mut self.guids, "test")
            .with_extrusion(&self.backend)
            .with_part_update(&mut self.replay);
        let client = Client::new(host);
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: serde_json::from_value(args).expect("json value"),
            })
            .map(|res| res.0.unwrap_or(Value::Null))
            .map_err(|e| e.to_string())
    }

    fn edit_distance(&mut self, feature_id: u64, distance: &str) {
        let param_name = {
            let session = self.files.workspace().session(self.doc).expect("session");
            let feature = session
                .snapshot()
                .work_geometry
                .get(FeatureId(feature_id))
                .expect("feature");
            let param_id = feature.owned_scalars()[0].parameter;
            session
                .snapshot()
                .parameters
                .get(param_id)
                .expect("parameter")
                .name
                .clone()
        };
        let host = FileHost::new(&mut self.files, &mut self.guids, "test")
            .with_extrusion(&self.backend)
            .with_part_update(&mut self.replay);
        Client::new(host)
            .parameters()
            .set(&ParameterSetArgs {
                name: param_name,
                expression: distance.into(),
                ..Default::default()
            })
            .expect("set distance parameter");
    }

    fn feature_volume_cm3(&mut self, feature_id: u64) -> f64 {
        self.replay
            .ensure_part(&mut self.files, self.doc)
            .expect("ensure part");
        let session = self.files.workspace().session(self.doc).expect("session");
        let guid = self
            .files
            .workspace()
            .identity(self.doc)
            .expect("identity")
            .internal_name;
        let current = self
            .replay
            .current_part(&self.files, self.doc)
            .expect("current part");
        let body = current
            .body(FeatureId(feature_id))
            .expect("body for feature");
        let key = body
            .body_reference_key(session.history(), guid)
            .expect("body key");
        body.physical_properties(session.history(), guid, key)
            .expect("physical properties")
            .geometry
            .volume
    }
}

#[test]
fn to_face_geom_extrudes_to_matched_face_and_follows_later_edits() {
    let mut fx = TestFixture::new();
    // Base block: 20 mm x 10 mm x 12 mm (2 cm x 1 cm x 1.2 cm = 2.4 cm^3), top face at z = 1.2 cm.
    let sk0 = fx.add_rect_sketch([0.0, 0.0], [20.0, 10.0]);
    let block = fx
        .add_extrude(json!({
            "sketchIndex": sk0,
            "profileIndex": 0,
            "distance": "12 mm",
            "operation": "new",
        }))
        .expect("base block");
    let block_id = block["id"].as_u64().expect("block id");
    assert!((fx.feature_volume_cm3(block_id) - 2.4).abs() < 1e-6);

    // Second profile: 10 mm x 10 mm on XY, extruded up to the block's top face via toFaceGeom.
    let sk1 = fx.add_rect_sketch([30.0, 0.0], [40.0, 10.0]);
    let to_face = fx
        .add_extrude(json!({
            "sketchIndex": sk1,
            "profileIndex": 0,
            "operation": "new",
            "extent": "to-face",
            "toFaceGeom": {
                "point": [1.0, 0.5, 1.2],
                "normal": [0.0, 0.0, 1.0],
            },
        }))
        .expect("toFaceGeom extrude");
    let to_face_id = to_face["id"].as_u64().expect("to_face id");

    // Verify a persistent FaceReference was recorded on the extrusion feature.
    let feature = fx
        .files
        .workspace()
        .session(fx.doc)
        .expect("session")
        .snapshot()
        .work_geometry
        .get(FeatureId(to_face_id))
        .expect("feature");
    match feature.definition() {
        PartFeatureDefinition::SketchPrism(prism) => assert!(matches!(
            prism.extent(),
            Some(SketchPrismExtent::ToFace {
                to: WorkPlaneReference::Face(_)
            })
        )),
        other => panic!("expected SketchPrism, got {other:?}"),
    }

    // Resulting volume: 1 cm x 1 cm x 1.2 cm = 1.2 cm^3.
    assert!((fx.feature_volume_cm3(to_face_id) - 1.2).abs() < 1e-6);

    // Edit base block height to 20 mm (2.0 cm) and verify the to-face extrusion follows.
    fx.edit_distance(block_id, "20 mm");
    assert!((fx.feature_volume_cm3(block_id) - 4.0).abs() < 1e-6);
    assert!((fx.feature_volume_cm3(to_face_id) - 2.0).abs() < 1e-6);
}

#[test]
fn from_face_geom_supports_from_to_and_distance_from_face_extents() {
    let mut fx = TestFixture::new();
    // Lower block: 10 mm x 10 mm x 5 mm, top face at z = 0.5 cm.
    let sk_low = fx.add_rect_sketch([0.0, 0.0], [10.0, 10.0]);
    let low = fx
        .add_extrude(json!({
            "sketchIndex": sk_low,
            "profileIndex": 0,
            "distance": "5 mm",
            "operation": "new",
        }))
        .expect("low block");
    let low_id = low["id"].as_u64().expect("low id");

    // Tall block: 10 mm x 10 mm x 15 mm, top face at z = 1.5 cm.
    let sk_high = fx.add_rect_sketch([20.0, 0.0], [30.0, 10.0]);
    fx.add_extrude(json!({
        "sketchIndex": sk_high,
        "profileIndex": 0,
        "distance": "15 mm",
        "operation": "new",
    }))
    .expect("high block");

    // From-to extrusion using both fromFaceGeom (z = 0.5) and toFaceGeom (z = 1.5, flipped normal).
    let sk_mid = fx.add_rect_sketch([40.0, 0.0], [50.0, 10.0]);
    let from_to = fx
        .add_extrude(json!({
            "sketchIndex": sk_mid,
            "profileIndex": 0,
            "operation": "new",
            "extent": "from-to",
            "fromFaceGeom": { "point": [0.5, 0.5, 0.5], "normal": [0.0, 0.0, 1.0] },
            "toFaceGeom": { "centroid": [2.5, 0.5, 1.5], "normal": [0.0, 0.0, -1.0] },
        }))
        .expect("from-to extrude");
    let from_to_id = from_to["id"].as_u64().expect("from_to id");
    // Span: 1.5 - 0.5 = 1.0 cm -> volume 1.0 cm^3.
    assert!((fx.feature_volume_cm3(from_to_id) - 1.0).abs() < 1e-6);

    // Distance-from-face using fromFaceGeom (z = 0.5) + distance 4 mm -> volume 0.4 cm^3.
    let sk_dff = fx.add_rect_sketch([60.0, 0.0], [70.0, 10.0]);
    let dff = fx
        .add_extrude(json!({
            "sketchIndex": sk_dff,
            "profileIndex": 0,
            "operation": "new",
            "extent": "distance-from-face",
            "distance": "4 mm",
            "fromFaceGeom": { "point": [0.5, 0.5, 0.5], "normal": [0.0, 0.0, 1.0] },
        }))
        .expect("distance-from-face extrude");
    let dff_id = dff["id"].as_u64().expect("dff id");
    assert!((fx.feature_volume_cm3(dff_id) - 0.4).abs() < 1e-6);

    // Editing the lower block to 8 mm shrinks from-to span from 1.0 cm to 0.7 cm.
    fx.edit_distance(low_id, "8 mm");
    assert!((fx.feature_volume_cm3(from_to_id) - 0.7).abs() < 1e-6);
}

#[test]
fn unmatched_or_malformed_face_geom_is_refused_with_point_and_normal() {
    let mut fx = TestFixture::new();
    let sk0 = fx.add_rect_sketch([0.0, 0.0], [2.0, 1.0]);
    fx.add_extrude(json!({
        "sketchIndex": sk0,
        "profileIndex": 0,
        "distance": "12 mm",
        "operation": "new",
    }))
    .expect("base block");
    let sk1 = fx.add_rect_sketch([3.0, 0.0], [4.0, 1.0]);
    let gen_before = fx
        .files
        .workspace()
        .session(fx.doc)
        .expect("session")
        .generation();

    let err = fx
        .add_extrude(json!({
            "sketchIndex": sk1,
            "profileIndex": 0,
            "operation": "new",
            "extent": "to-face",
            "toFaceGeom": {
                "point": [1.0, 0.5, 9.9],
                "normal": [0.0, 0.0, 1.0],
            },
        }))
        .expect_err("unmatched face must fail");
    assert!(
        err.contains("9.9") && err.contains("[1.0, 0.5, 9.9]") && err.contains("[0.0, 0.0, 1.0]"),
        "unmatched face error should include point and normal: {err}"
    );

    // Malformed selectors must also fail without mutating document generation.
    for bad in [
        json!({ "point": [1.0, 0.5, 1.2], "normal": [0.0, 0.0, 0.0] }),
        json!({ "point": [1.0, 0.5], "normal": [0.0, 0.0, 1.0] }),
        json!({ "point": [1.0, 0.5, 1.2], "centroid": [1.0, 0.5, 1.2], "normal": [0.0, 0.0, 1.0] }),
        json!({ "point": [1.0, 0.5, 1.2], "normal": [0.0, 0.0, 1.0], "bogus": true }),
    ] {
        assert!(
            fx.add_extrude(json!({
                "sketchIndex": sk1,
                "profileIndex": 0,
                "operation": "new",
                "extent": "to-face",
                "toFaceGeom": bad,
            }))
            .is_err()
        );
    }

    assert_eq!(
        fx.files
            .workspace()
            .session(fx.doc)
            .expect("session")
            .generation(),
        gen_before
    );
}

#[test]
fn feature_list_schema_documents_face_geom_selector_shape() {
    let mut fx = TestFixture::new();
    let host = FileHost::new(&mut fx.files, &mut fx.guids, "test");
    let listed = Client::new(host)
        .features()
        .list()
        .expect("features.list")
        .kinds
        .expect("kinds");
    let extrude = listed
        .iter()
        .find(|info| info.kind == "extrude")
        .expect("extrude schema");
    let props = extrude
        .schema
        .0
        .as_ref()
        .expect("schema")
        .get("properties")
        .expect("properties");
    for field in ["toFaceGeom", "fromFaceGeom"] {
        let sel = &props[field];
        assert_eq!(sel["type"], "object");
        assert_eq!(sel["properties"]["point"]["type"], "array");
        assert_eq!(sel["properties"]["point"]["minItems"], 3);
        assert_eq!(sel["properties"]["normal"]["type"], "array");
        assert_eq!(sel["properties"]["normal"]["minItems"], 3);
    }
}
