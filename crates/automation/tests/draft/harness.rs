// SPDX-License-Identifier: GPL-2.0-only
//! Shared certified-replay test harness for `features.add` `"draft"` integration tests (#4218).
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    types::DOCUMENT_PART,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_automation::{ExtrudeRegionAccess, FileHost, PartReplayService, PartUpdateAccess};
use oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
    certified_sketch_regions_with_datums, certified_sketch_regions_with_policy,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId, sketch_prism::SketchPrismSelection, work_geometry::WorkGeometryEvaluation,
    },
    history::{DocumentSnapshot, SnapshotReplay},
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
    quantity::Dimension,
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde_json::json;
use std::path::Path;

#[derive(Default)]
pub(super) struct SilentObserver;
impl TransactionObserver for SilentObserver {
    fn before(
        &mut self,
        _: &oblikovati_api::wire::TransactionEventPayload,
        _: &DocumentSnapshot,
    ) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &oblikovati_api::wire::TransactionEventPayload, _: &DocumentSnapshot) {}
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

pub(super) struct TestGuids(u64);
impl GuidSource for TestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

pub(super) struct TestExtrudeAccess(PrismResolutionPolicy);
impl ExtrudeRegionAccess for TestExtrudeAccess {
    fn region(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        index: usize,
    ) -> Result<SketchPrismSelection, String> {
        let regions = certified_sketch_regions_with_policy(snapshot, sketch, self.0)
            .map_err(|cause| cause.to_string())?;
        let region = regions
            .get(index)
            .ok_or_else(|| format!("profile {index}: expected 0..{}", regions.len()))?;
        Ok(region.selection())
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
        let region = regions
            .get(index)
            .ok_or_else(|| format!("profile {index}: expected 0..{}", regions.len()))?;
        Ok(region.selection())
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
            return Err(format!("extrusion {feature:?}: expected a certified body"));
        }
        Ok(result.ordered_bodies().count())
    }
    fn replay_policy(&self) -> Option<PrismResolutionPolicy> {
        Some(self.0)
    }
}

pub(super) type TestFiles = FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>;

pub(super) fn part_workspace_mm() -> (
    TestFiles,
    u64,
    TestGuids,
    PartReplayService,
    TestExtrudeAccess,
) {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(0);
    let contents = format!(
        "schemaVersion: 2\ndocumentType: {}\nmodel:\n  parameters: [{{name: draft_a, kind: user, expression: '4 deg'}}]\n",
        DOCUMENT_PART.0
    );
    let package = DocumentPackage::decode(contents.as_bytes()).unwrap();
    let doc = files
        .create(
            Path::new("/fixtures/draft_test.obk"),
            package,
            SilentObserver,
            "test",
            &mut guids,
        )
        .unwrap()
        .session_id;
    let units = files
        .workspace()
        .session(doc)
        .unwrap()
        .snapshot()
        .parameters
        .units();
    assert_eq!(units.preferred_name(Dimension::Length), "mm");
    assert_eq!(units.preferred_name(Dimension::Angle), "deg");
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
    let replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    (files, doc, guids, replay, extrude)
}

pub(super) fn add_extruded_block_40x20x30_mm(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
) {
    let host = FileHost::new(files, guids, "test")
        .with_extrusion(extrude)
        .with_part_update(replay);
    let client = Client::new(host);
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create XY sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![40.0, 20.0])]),
            ..Default::default()
        })
        .expect("add 40x20 mm rectangle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": "30 mm",
                "operation": "new",
            }))),
        })
        .expect("extrude 30 mm block");
}

pub(super) fn current_volume_and_normals(
    files: &mut TestFiles,
    doc: u64,
    replay: &mut PartReplayService,
) -> (f64, Vec<[f64; 3]>) {
    replay.ensure_part(files, doc).unwrap();
    let guid = files.workspace().identity(doc).unwrap().internal_name;
    let session = files.workspace().session(doc).unwrap();
    let eval = replay.current_part(files, doc).unwrap();
    let bodies: Vec<_> = eval.ordered_bodies().collect();
    assert_eq!(bodies.len(), 1, "expected 1 solid body");
    let body = bodies[0];
    let volume = body.volume(session.history(), guid).unwrap();
    let mut normals = Vec::new();
    for key in body.face_reference_keys(session.history(), guid).unwrap() {
        if let Ok(plane) = body.face_plane(session.history(), guid, &key) {
            normals.push(plane.normal());
        }
    }
    (volume, normals)
}
