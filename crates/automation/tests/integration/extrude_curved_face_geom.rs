// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for `toFaceGeom` / `fromFaceGeom` against cylindrical and conical faces (#4224).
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

struct CurvedFixture {
    files: FileWorkspace<NoopObserver, NoopObserver, MemoryDocumentFiles>,
    guids: SeqGuids,
    doc: u64,
    replay: PartReplayService,
    backend: TestExtrudeBackend,
}

impl CurvedFixture {
    fn new() -> Self {
        let policy = PrismResolutionPolicy::Fixed(PrismResolution {
            version: 1,
            weld: 1e-6,
            sew: 1e-5,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        });
        let mut guids = SeqGuids(0x4224_0000);
        let mut files = FileWorkspace::new(NoopObserver, MemoryDocumentFiles::default());
        let package = creation_package(&CreateDocumentArgs {
            type_: "part".into(),
            name: "ExtrudeCurvedFaceGeom".into(),
            ..Default::default()
        })
        .expect("part package");
        let doc = files
            .create(
                Path::new("/fixtures/extrude_curved_face_geom.obk"),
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

    fn client(&mut self) -> Client<FileHost<'_, NoopObserver, NoopObserver, MemoryDocumentFiles>> {
        Client::new(
            FileHost::new(&mut self.files, &mut self.guids, "test")
                .with_extrusion(&self.backend)
                .with_part_update(&mut self.replay),
        )
    }

    fn add_circle_sketch(&mut self, plane: &str, radius_mm: &str) -> i64 {
        let client = self.client();
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: plane.into(),
                ..Default::default()
            })
            .expect("create circle sketch");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(vec![0.0, 0.0])]),
                radius: radius_mm.into(),
                ..Default::default()
            })
            .expect("add circle");
        sk.sketch_index
    }

    fn add_rect_sketch(
        &mut self,
        plane: &str,
        work_plane_index: Option<i64>,
        p0: [f64; 2],
        p1: [f64; 2],
    ) -> i64 {
        let client = self.client();
        let args = if let Some(idx) = work_plane_index {
            CreateSketchArgs {
                work_plane_index: Some(Box::new(idx)),
                ..Default::default()
            }
        } else {
            CreateSketchArgs {
                plane: plane.into(),
                ..Default::default()
            }
        };
        let sk = client.sketch().create(&args).expect("create rect sketch");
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

    fn add_feature(&mut self, kind: &str, args: Value) -> Result<Value, String> {
        self.client()
            .features()
            .add(&AddFeatureArgs {
                kind: kind.into(),
                args: serde_json::from_value(args).expect("json value"),
            })
            .map(|res| res.0.unwrap_or(Value::Null))
            .map_err(|e| e.to_string())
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
        body.volume(session.history(), guid).expect("volume")
    }
}

/// Exact volume of `x in [-1, 1], y in [1, 3], 0 <= z <= sqrt(2^2 - x^2)` (in cm^3).
fn half_cylinder_strip_volume_cm3() -> f64 {
    let r = 2.0_f64;
    let x = 1.0_f64;
    let y_len = 2.0_f64;
    y_len * (x * (r * r - x * x).sqrt() + r * r * (x / r).asin())
}

#[test]
fn extrude_to_cylindrical_face_and_from_to_both_directions_match_analytic_volume() {
    let mut fx = CurvedFixture::new();
    // Horizontal cylinder along +Y: XZ sketch circle R = 20 mm (2 cm), extruded 40 mm (4 cm).
    let sk_cyl = fx.add_circle_sketch("XZ", "20 mm");
    let cyl = fx
        .add_feature(
            "extrude",
            json!({
                "sketchIndex": sk_cyl,
                "profileIndex": 0,
                "distance": "40 mm",
                "operation": "new",
            }),
        )
        .expect("base cylinder");
    let cyl_id = cyl["id"].as_u64().expect("cyl id");
    let cyl_vol = std::f64::consts::PI * 2.0_f64.powi(2) * 4.0;
    assert!((fx.feature_volume_cm3(cyl_id) - cyl_vol).abs() < 1e-4);

    // 1. Extrude a 20x20 mm profile on XY up to the +Z cylindrical wall via toFaceGeom (in mm).
    // Note: XZ plane normal is -Y, so extruding +40 mm spans y in [-40, 0].
    let sk_to = fx.add_rect_sketch("XY", None, [-10.0, -30.0], [10.0, -10.0]);
    let to_res = fx
        .add_feature(
            "extrude",
            json!({
                "sketchIndex": sk_to,
                "profileIndex": 0,
                "operation": "new",
                "extent": "to-face",
                "toFaceGeom": { "point": [0.0, -20.0, 20.0], "normal": [0.0, 0.0, 1.0] },
            }),
        )
        .expect("to-face cylindrical extrude should succeed");
    let to_id = to_res["id"].as_u64().expect("to_id");
    let expected_half = half_cylinder_strip_volume_cm3();
    let got_half = fx.feature_volume_cm3(to_id);
    assert!(
        (got_half - expected_half).abs() < 1e-3,
        "to-face cylindrical volume: got {got_half}, expected {expected_half}"
    );

    // 2. Extrude from-to in BOTH directions between -Z and +Z sides of the cylinder.
    let sk_ft = fx.add_rect_sketch("XY", None, [-10.0, -30.0], [10.0, -10.0]);
    let ft_res = fx
        .add_feature(
            "extrude",
            json!({
                "sketchIndex": sk_ft,
                "profileIndex": 0,
                "operation": "new",
                "extent": "from-to",
                "fromFaceGeom": { "point": [0.0, -20.0, -20.0], "normal": [0.0, 0.0, -1.0] },
                "toFaceGeom": { "point": [0.0, -20.0, 20.0], "normal": [0.0, 0.0, 1.0] },
            }),
        )
        .expect("from-to cylindrical extrude should succeed");
    let ft_id = ft_res["id"].as_u64().expect("ft_id");
    let got_full = fx.feature_volume_cm3(ft_id);
    assert!(
        (got_full - 2.0 * expected_half).abs() < 1e-3,
        "from-to cylindrical volume: got {got_full}, expected {}",
        2.0 * expected_half
    );
}

#[test]
fn extrude_join_boss_from_outside_plane_up_to_cylindrical_face_matches_volume() {
    let mut fx = CurvedFixture::new();
    let sk_cyl = fx.add_circle_sketch("XZ", "20 mm");
    fx.add_feature(
        "extrude",
        json!({
            "sketchIndex": sk_cyl,
            "profileIndex": 0,
            "distance": "40 mm",
            "operation": "new",
        }),
    )
    .expect("base cylinder");

    // Offset work plane at z = 30 mm (outside the R = 20 mm cylinder).
    let plane = fx
        .client()
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec!["origin/plane/xy".into()]),
            offset: "30 mm".into(),
            ..Default::default()
        })
        .expect("offset plane at z = 30 mm");

    let sk_boss = fx.add_rect_sketch("", Some(plane.index), [-10.0, -30.0], [10.0, -10.0]);
    let joined = fx
        .add_feature(
            "extrude",
            json!({
                "sketchIndex": sk_boss,
                "profileIndex": 0,
                "operation": "join",
                "extent": "to-face",
                "toFaceGeom": { "point": [0.0, -20.0, 20.0], "normal": [0.0, 0.0, 1.0] },
            }),
        )
        .expect("join boss up to cylindrical face should succeed");
    let joined_id = joined["id"].as_u64().expect("joined_id");

    let cyl_vol = std::f64::consts::PI * 2.0_f64.powi(2) * 4.0;
    let boss_vol = (2.0 * 2.0 * 3.0) - half_cylinder_strip_volume_cm3();
    let expected_total = cyl_vol + boss_vol;
    let got_total = fx.feature_volume_cm3(joined_id);
    assert!(
        (got_total - expected_total).abs() < 1e-3,
        "joined boss up to cylinder: got {got_total}, expected {expected_total}"
    );
}

#[test]
fn extrude_to_conical_face_and_unmatched_curved_selector_error() {
    let mut fx = CurvedFixture::new();
    // Vertical cylinder R = 20 mm, H = 30 mm along +Z, then drafted 10 deg into a cone.
    let sk_cyl = fx.add_circle_sketch("XY", "20 mm");
    fx.add_feature(
        "extrude",
        json!({
            "sketchIndex": sk_cyl,
            "profileIndex": 0,
            "distance": "30 mm",
            "operation": "new",
        }),
    )
    .expect("base cylinder");
    fx.add_feature(
        "draft",
        json!({
            "mode": "fixed-plane",
            "pullFaceGeom": { "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, -1.0] },
            "facesGeom": [{ "point": [20.0, 0.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "10 deg",
        }),
    )
    .expect("draft cylinder into cone");

    // Plane at x = 35 mm parallel to YZ, extruding a 10x10 mm boss onto the conical face.
    let plane = fx
        .client()
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec!["origin/plane/yz".into()]),
            offset: "35 mm".into(),
            ..Default::default()
        })
        .expect("offset plane at x = 35 mm");
    let sk_boss = fx.add_rect_sketch("", Some(plane.index), [-5.0, 10.0], [5.0, 20.0]);

    // At z = 15 mm, cone radius is R(15) = 20 - 15*tan(10°) (or 20 + 15*tan(10°)); test both signs
    // by matching the conical face at z = 0 mm where R = 20 mm and normal tilts by 10 deg.
    let sin10 = 10.0_f64.to_radians().sin();
    let cos10 = 10.0_f64.to_radians().cos();
    let res = fx
        .add_feature(
            "extrude",
            json!({
                "sketchIndex": sk_boss,
                "profileIndex": 0,
                "operation": "new",
                "extent": "to-face",
                "toFaceGeom": { "point": [20.0, 0.0, 0.5], "normal": [cos10, 0.0, sin10] },
            }),
        )
        .or_else(|_| {
            fx.add_feature(
                "extrude",
                json!({
                    "sketchIndex": sk_boss,
                    "profileIndex": 0,
                    "operation": "new",
                    "extent": "to-face",
                    "toFaceGeom": { "point": [20.0, 0.0, 0.5], "normal": [cos10, 0.0, -sin10] },
                }),
            )
        })
        .expect("extrude to conical face should succeed");
    let boss_id = res["id"].as_u64().expect("cone boss id");
    let boss_vol = fx.feature_volume_cm3(boss_id);
    assert!(
        boss_vol > 1.0 && boss_vol < 3.0,
        "conical-capped boss should have valid positive volume, got {boss_vol}"
    );

    // Unmatched curved selector must report both point and normal in the error.
    let err = fx
        .add_feature(
            "extrude",
            json!({
                "sketchIndex": sk_boss,
                "profileIndex": 0,
                "operation": "new",
                "extent": "to-face",
                "toFaceGeom": { "point": [99.0, 88.0, 77.0], "normal": [1.0, 0.0, 0.0] },
            }),
        )
        .expect_err("unmatched selector must fail");
    assert!(
        err.contains("[99.0, 88.0, 77.0]") && err.contains("[1.0, 0.0, 0.0]"),
        "error must name point and normal: {err}"
    );
}
