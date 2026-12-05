// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for `body.*` queries and `brep.*` transient operations (#4217).
use oblikovati_api::{
    client::{Caller, Client},
    json::JsonValue,
    types::DOCUMENT_PART,
    wire::*,
};
use oblikovati_automation::{
    ExtrudeRegionAccess, FileHost, PartReplayService, decode_wire_arguments, encode_wire_reply,
};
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
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;
use std::path::Path;

#[path = "body_brep/body_eval_cache.rs"]
mod body_eval_cache;
#[path = "body_brep/body_queries.rs"]
mod body_queries;
#[path = "body_brep/brep_advanced.rs"]
mod brep_advanced;
#[path = "body_brep/brep_ops.rs"]
mod brep_ops;
#[path = "body_brep/car_c2_uvloop_reports.rs"]
mod car_c2_uvloop_reports;
#[path = "body_brep/car_c3_stitch_mirror_fillet.rs"]
mod car_c3_stitch_mirror_fillet;
#[path = "body_brep/car_d3_blend_flange_reports.rs"]
mod car_d3_blend_flange_reports;
#[path = "body_brep/car_w1_mirror_trim_range.rs"]
mod car_w1_mirror_trim_range;
#[path = "body_brep/nurbs_base_feature.rs"]
mod nurbs_base_feature;
#[path = "body_brep/surface_continuity_world2uv.rs"]
mod surface_continuity_world2uv;
#[path = "body_brep/surface_probes_p1_p4.rs"]
mod surface_probes_p1_p4;
#[path = "body_brep/surface_probes_p5_p12.rs"]
mod surface_probes_p5_p12;
#[path = "body_brep/surface_silhouette.rs"]
mod surface_silhouette;
#[path = "body_brep/surfacing_add_subd_perf.rs"]
mod surfacing_add_subd_perf;
#[path = "body_brep/surfacing_car05_car06.rs"]
mod surfacing_car05_car06;
#[path = "body_brep/surfacing_features.rs"]
mod surfacing_features;
#[path = "body_brep/surfacing_perf.rs"]
mod surfacing_perf;
#[path = "body_brep/surfacing_s1_s28.rs"]
mod surfacing_s1_s28;
#[path = "body_brep/surfacing_step7b.rs"]
mod surfacing_step7b;
#[path = "body_brep/unified_w1_interop.rs"]
mod unified_w1_interop;
#[path = "body_brep/unified_w2a_api.rs"]
mod unified_w2a_api;
#[path = "body_brep/unified_w2a_curves.rs"]
mod unified_w2a_curves;
#[path = "body_brep/unified_w4a_api.rs"]
mod unified_w4a_api;

#[derive(Default)]
pub(crate) struct SilentObserver;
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

pub(crate) struct TestGuids(u64);
impl GuidSource for TestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

pub(crate) struct TestExtrudeAccess(PrismResolutionPolicy);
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

pub(crate) type TestFiles = FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>;

pub(crate) fn part_with_4x2x3_cm_block()
-> (TestFiles, TestGuids, PartReplayService, TestExtrudeAccess) {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(0);
    let contents = format!("schemaVersion: 2\ndocumentType: {}\n", DOCUMENT_PART.0);
    let package = DocumentPackage::decode(contents.as_bytes()).unwrap();
    let _ = files
        .create(
            Path::new("/fixtures/body_brep.obk"),
            package,
            SilentObserver,
            "test",
            &mut guids,
        )
        .unwrap();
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
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay);
        let client = Client::new(host);
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .unwrap();
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "rectangle".into(),
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![40.0, 20.0])]),
                ..Default::default()
            })
            .unwrap();
        let args_text = serde_json::to_string(&json!({
            "sketchIndex": sk.sketch_index,
            "profileIndex": 0,
            "distance": "30 mm",
            "operation": "newBody"
        }))
        .unwrap();
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: JsonValue::parse(&args_text).unwrap(),
            })
            .unwrap();
    }
    (files, guids, replay, extrude)
}

pub(crate) fn wire_call<A: Serialize, R: DeserializeOwned + Default>(
    host: &dyn Caller,
    method: &str,
    args: &A,
) -> Result<R, oblikovati_api::Error> {
    let encoded = encode_wire_reply(args)?;
    let reply = host.call(method, &encoded)?;
    decode_wire_arguments(method, &reply)
}

pub(crate) fn approx(a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol,
        "expected {a} ≈ {b} (diff {}, tol {tol})",
        (a - b).abs()
    );
}
