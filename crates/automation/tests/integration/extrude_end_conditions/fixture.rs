// SPDX-License-Identifier: GPL-2.0-only
//! Shared in-memory automation test fixture for Extrude end-condition tests (#4228).
use oblikovati_api::{
    client::Client,
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, CreateDocumentArgs, CreateSketchArgs,
        CreateWorkPlaneArgs, TransactionEventPayload,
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
        FeatureId, sketch_prism::SketchPrismSelection, work_geometry::WorkGeometryEvaluation,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{
        DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError, RecipeIdAllocator,
    },
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde_json::Value;
use std::path::Path;

pub(crate) struct NoopObserver;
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

pub(crate) struct SeqGuids(u64);
impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        let text = format!("00000000-0000-4000-8000-{:012x}", self.0);
        Ok(text.parse().expect("valid uuid"))
    }
}

pub(crate) struct TestBackend(PrismResolutionPolicy);
impl TestBackend {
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
impl ExtrudeRegionAccess for TestBackend {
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
            return Err(format!(
                "extrusion {feature:?}: expected a certified body (health: {:?})",
                replay.health()
            ));
        }
        Ok(replay.ordered_bodies().count())
    }
    fn replay_policy(&self) -> Option<PrismResolutionPolicy> {
        Some(self.0)
    }
}

pub(crate) struct Fixture {
    pub(crate) files: FileWorkspace<NoopObserver, NoopObserver, MemoryDocumentFiles>,
    pub(crate) guids: SeqGuids,
    pub(crate) doc: u64,
    pub(crate) replay: PartReplayService,
    pub(crate) backend: TestBackend,
}

impl Fixture {
    pub(crate) fn new() -> Self {
        let policy = PrismResolutionPolicy::Fixed(PrismResolution {
            version: 1,
            weld: 1e-6,
            sew: 1e-5,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        });
        let mut guids = SeqGuids(0x4228_0000);
        let mut files = FileWorkspace::new(NoopObserver, MemoryDocumentFiles::default());
        let package = creation_package(&CreateDocumentArgs {
            type_: "part".into(),
            name: "ExtrudeEndConditions".into(),
            ..Default::default()
        })
        .expect("part package");
        let doc = files
            .create(
                Path::new("/fixtures/extrude_end_conditions.obk"),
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
            backend: TestBackend(policy),
        }
    }

    pub(crate) fn client(
        &mut self,
    ) -> Client<FileHost<'_, NoopObserver, NoopObserver, MemoryDocumentFiles>> {
        Client::new(
            FileHost::new(&mut self.files, &mut self.guids, "test")
                .with_extrusion(&self.backend)
                .with_part_update(&mut self.replay),
        )
    }

    pub(crate) fn offset_plane(&mut self, offset_mm: &str) -> i64 {
        self.client()
            .work_planes()
            .create(&CreateWorkPlaneArgs {
                kind: "plane-offset".into(),
                refs: Some(vec!["origin/plane/xy".into()]),
                offset: offset_mm.into(),
                ..Default::default()
            })
            .expect("offset plane")
            .index
    }

    pub(crate) fn rect_sketch(&mut self, wp: Option<i64>, rects: &[([f64; 2], [f64; 2])]) -> i64 {
        let client = self.client();
        let args = match wp {
            Some(idx) => CreateSketchArgs {
                work_plane_index: Some(Box::new(idx)),
                ..Default::default()
            },
            None => CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            },
        };
        let sk = client.sketch().create(&args).expect("create sketch");
        for &(p0, p1) in rects {
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: sk.sketch_index,
                    kind: "rectangle".into(),
                    points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
                    ..Default::default()
                })
                .expect("add rectangle");
        }
        sk.sketch_index
    }

    pub(crate) fn circle_sketch(
        &mut self,
        plane: &str,
        wp: Option<i64>,
        center: [f64; 2],
        r_mm: &str,
    ) -> i64 {
        let client = self.client();
        let args = match wp {
            Some(idx) => CreateSketchArgs {
                work_plane_index: Some(Box::new(idx)),
                ..Default::default()
            },
            None => CreateSketchArgs {
                plane: plane.into(),
                ..Default::default()
            },
        };
        let sk = client.sketch().create(&args).expect("create circle sketch");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(center.to_vec())]),
                radius: r_mm.into(),
                ..Default::default()
            })
            .expect("add circle");
        sk.sketch_index
    }

    pub(crate) fn extrude(&mut self, args: Value) -> Result<Value, String> {
        self.client()
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: serde_json::from_value(args).expect("json value"),
            })
            .map(|res| res.0.unwrap_or(Value::Null))
            .map_err(|e| e.to_string())
    }

    pub(crate) fn volume_cm3(&mut self, feature_id: u64) -> f64 {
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
        body.volume(session.history(), guid).expect("volume")
    }

    pub(crate) fn cap_axis_span_cm(&mut self, feature_id: u64, axis: usize) -> [f64; 2] {
        self.replay.ensure_part(&mut self.files, self.doc).unwrap();
        let session = self.files.workspace().session(self.doc).unwrap();
        let guid = self
            .files
            .workspace()
            .identity(self.doc)
            .unwrap()
            .internal_name;
        let current = self.replay.current_part(&self.files, self.doc).unwrap();
        let body = current.body(FeatureId(feature_id)).expect("feature body");
        let mut values: Vec<f64> = body
            .face_reference_keys(session.history(), guid)
            .unwrap()
            .iter()
            .filter_map(|key| body.face_plane(session.history(), guid, key).ok())
            .filter(|plane| plane.normal()[axis].abs() > 0.99)
            .map(|plane| plane.recipe().origin[axis])
            .collect();
        values.sort_by(f64::total_cmp);
        [*values.first().unwrap(), *values.last().unwrap()]
    }

    pub(crate) fn solid_body_keys_hex(&mut self) -> Vec<String> {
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
        current
            .ordered_bodies()
            .filter(|b| !b.is_surface())
            .map(|b| {
                let bytes = b
                    .body_reference_key(session.history(), guid)
                    .expect("body key");
                bytes.iter().map(|byte| format!("{byte:02x}")).collect()
            })
            .collect()
    }
}
