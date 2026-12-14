// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end `features.add` (`kind: "mirror"`, `mode: "features"`) regression
//! tests for mirroring bosses + cuts, multiple cuts, and symmetric cuts (#4220).
use super::*;
use oblikovati_automation::{ExtrudeRegionAccess, PartReplayService};
use oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy, SketchRegionBoundary,
    certified_sketch_regions_with_datums, certified_sketch_regions_with_policy,
};
use oblikovati_model::{
    feature::{
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        work_geometry::WorkGeometryEvaluation,
    },
    history::SnapshotReplay,
    identity::DocumentGuid,
};
use serde_json::json;

fn resolution_policy() -> PrismResolutionPolicy {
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

fn replay_service() -> PartReplayService {
    PartReplayService::with_policy(resolution_policy()).unwrap()
}

struct TestExtrudeAccess(PrismResolutionPolicy);

impl ExtrudeRegionAccess for TestExtrudeAccess {
    fn region(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        index: usize,
    ) -> Result<SketchPrismSelection, String> {
        let regions = certified_sketch_regions_with_policy(snapshot, sketch, self.0)
            .map_err(|cause| cause.to_string())?;
        region_selection(&regions, index)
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
        region_selection(&regions, index)
    }

    fn regions(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        indices: &[usize],
        datums: Option<&WorkGeometryEvaluation>,
    ) -> Result<Vec<SketchPrismSelection>, String> {
        let regions = match datums {
            Some(datums) => certified_sketch_regions_with_datums(snapshot, sketch, self.0, datums),
            None => certified_sketch_regions_with_policy(snapshot, sketch, self.0),
        }
        .map_err(|cause| cause.to_string())?;
        indices
            .iter()
            .map(|&index| region_selection(&regions, index))
            .collect()
    }

    fn validate(
        &self,
        candidate: &DocumentSnapshot,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<usize, String> {
        let history = SnapshotReplay::new(candidate).map_err(|cause| cause.to_string())?;
        let mut backend =
            CertifiedNamedSolidEvaluator::with_policy(history.history(), document, self.0);
        let replay = backend
            .evaluate_private_candidate(candidate)
            .map_err(|cause| cause.to_string())?;
        if replay.body(feature).is_none() {
            return Err(format!("extrusion {feature:?}: expected a certified body"));
        }
        Ok(replay.ordered_bodies().count())
    }

    fn replay_policy(&self) -> Option<PrismResolutionPolicy> {
        Some(self.0)
    }
}

fn region_selection(
    regions: &[SketchRegionBoundary],
    index: usize,
) -> Result<SketchPrismSelection, String> {
    let region = regions
        .get(index)
        .ok_or_else(|| format!("profile {index}: expected one of {} regions", regions.len()))?;
    let convert = |uses: &[oblikovati_martensite::SketchRegionCurveUse]| {
        uses.iter()
            .map(|item| SketchDirectedCurve {
                curve: item.curve,
                reversed: item.reversed,
            })
            .collect()
    };
    Ok(SketchPrismSelection {
        outer: convert(&region.outer),
        holes: region.holes.iter().map(|hole| convert(hole)).collect(),
    })
}

fn add_rect_sketch(
    files: &mut DiscoveryWorkspace,
    guids: &mut QueryGuids,
    replay: &mut PartReplayService,
    plane: &str,
    rect: [f64; 4],
) -> i64 {
    let client = Client::new(FileHost::new(files, guids, "test").with_part_update(replay));
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("create sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![
                Some(vec![rect[0], rect[2]]),
                Some(vec![rect[1], rect[3]]),
            ]),
            ..Default::default()
        })
        .expect("add rectangle");
    sk.sketch_index
}

fn add_extrude(
    files: &mut DiscoveryWorkspace,
    guids: &mut QueryGuids,
    replay: &mut PartReplayService,
    sketch_index: i64,
    distance: &str,
    operation: &str,
) -> String {
    let extrusion = TestExtrudeAccess(resolution_policy());
    let client = Client::new(
        FileHost::new(files, guids, "test")
            .with_part_update(replay)
            .with_extrusion(&extrusion),
    );
    let res = client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: serde_json::from_value(json!({
                "sketchIndex": sketch_index,
                "profileIndex": 0,
                "distance": distance,
                "operation": operation,
            }))
            .unwrap(),
        })
        .expect("add extrude");
    res.0
        .as_ref()
        .and_then(|v| v.get("name"))
        .and_then(|v| v.as_str())
        .expect("feature name in reply")
        .to_string()
}

fn add_mirror_features(
    files: &mut DiscoveryWorkspace,
    guids: &mut QueryGuids,
    replay: &mut PartReplayService,
    sources: &[&str],
    origin: [f64; 3],
    normal: [f64; 3],
) -> String {
    let client = Client::new(FileHost::new(files, guids, "test").with_part_update(replay));
    let res = client
        .features()
        .add(&AddFeatureArgs {
            kind: "mirror".into(),
            args: serde_json::from_value(json!({
                "mode": "features",
                "sourceFeatures": sources,
                "origin": origin,
                "normal": normal,
            }))
            .unwrap(),
        })
        .expect("add mirror");
    res.0
        .as_ref()
        .and_then(|v| v.get("name"))
        .and_then(|v| v.as_str())
        .expect("mirror name in reply")
        .to_string()
}

fn current_volume(files: &DiscoveryWorkspace, doc: u64, replay: &PartReplayService) -> f64 {
    let guid = files.workspace().identity(doc).unwrap().internal_name;
    let session = files.workspace().session(doc).unwrap();
    let last_id = session
        .snapshot()
        .work_geometry
        .features()
        .last()
        .expect("last feature")
        .id();
    let slot = replay.slot(files, doc).expect("replayed part slot");
    let latest = slot.latest().expect("latest evaluation");
    assert!(
        latest
            .evaluation
            .health()
            .iter()
            .all(|h| h.status == oblikovati_model::feature::FeatureEvaluationStatus::Healthy),
        "expected all features healthy, got {:?}",
        latest.evaluation.health()
    );
    let solid = latest
        .evaluation
        .body(last_id)
        .expect("body for last feature");
    solid.volume(session.history(), guid).unwrap()
}

#[test]
fn features_add_mirror_boss_and_cut_matches_hand_mirrored_volume() {
    let (mut files, doc, mut guids) = configured_files(DOCUMENT_PART, Default::default());
    let mut replay = replay_service();

    // Base block: X in [-5, 5], Y in [-3, 3], Z in [0, 2] => volume = 120 cm^3.
    let s1 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [-5.0, 5.0, -3.0, 3.0],
    );
    add_extrude(&mut files, &mut guids, &mut replay, s1, "2 cm", "new");

    // Boss (Join): X in [2, 4], Y in [-1, 1], Z in [0, 4] => adds 2*2*2 = +8 cm^3 above base.
    let s2 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [2.0, 4.0, -1.0, 1.0],
    );
    let boss = add_extrude(&mut files, &mut guids, &mut replay, s2, "4 cm", "join");

    // Cut: X in [2.5, 3.5], Y in [-0.5, 0.5], Z in [0, 4] => removes 1*1*4 = -4 cm^3.
    let s3 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [2.5, 3.5, -0.5, 0.5],
    );
    let cut = add_extrude(&mut files, &mut guids, &mut replay, s3, "4 cm", "cut");

    add_mirror_features(
        &mut files,
        &mut guids,
        &mut replay,
        &[&boss, &cut],
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );

    let vol = current_volume(&files, doc, &replay);
    // Sketch points are in mm (0.1 cm), so 10x6 mm * 2 cm = 1.20 cm^3;
    // expected: 1.20 + 2*0.08 - 2*0.04 = 1.28 cm^3.
    assert!((vol - 1.28).abs() < 1e-6, "expected 1.28, got {vol}");
}

#[test]
fn features_add_mirror_multiple_cuts_succeeds() {
    let (mut files, doc, mut guids) = configured_files(DOCUMENT_PART, Default::default());
    let mut replay = replay_service();

    // Base block: X in [-5, 5] mm, Y in [-4, 4] mm, Z in [0, 2] cm => volume = 1.60 cm^3.
    let s1 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [-5.0, 5.0, -4.0, 4.0],
    );
    add_extrude(&mut files, &mut guids, &mut replay, s1, "2 cm", "new");

    // Two touching/coplanar asymmetric cuts on X > 0 (sharing Y = 1 mm).
    let s2 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [1.0, 3.0, -2.0, 1.0],
    );
    let cut1 = add_extrude(&mut files, &mut guids, &mut replay, s2, "2 cm", "cut");
    let s3 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [2.0, 4.0, 1.0, 3.0],
    );
    let cut2 = add_extrude(&mut files, &mut guids, &mut replay, s3, "2 cm", "cut");

    add_mirror_features(
        &mut files,
        &mut guids,
        &mut replay,
        &[&cut1, &cut2],
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );

    let vol = current_volume(&files, doc, &replay);
    // Expected: 1.60 - 2*(0.12 + 0.08) = 1.20 cm^3.
    assert!((vol - 1.20).abs() < 1e-6, "expected 1.20, got {vol}");
}

#[test]
fn features_add_mirror_symmetric_cut_is_clean_noop() {
    let (mut files, doc, mut guids) = configured_files(DOCUMENT_PART, Default::default());
    let mut replay = replay_service();

    // Base block: X in [-5, 5] mm, Y in [-3, 3] mm, Z in [0, 2] cm => volume = 1.20 cm^3.
    let s1 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [-5.0, 5.0, -3.0, 3.0],
    );
    add_extrude(&mut files, &mut guids, &mut replay, s1, "2 cm", "new");

    // Symmetric cut centered on X = 0: X in [-1, 1] mm, Y in [-1, 1] mm, Z in [0, 2] cm => -0.08 cm^3.
    let s2 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [-1.0, 1.0, -1.0, 1.0],
    );
    let sym_cut = add_extrude(&mut files, &mut guids, &mut replay, s2, "2 cm", "cut");

    add_mirror_features(
        &mut files,
        &mut guids,
        &mut replay,
        &[&sym_cut],
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );

    let vol = current_volume(&files, doc, &replay);
    // Expected: 1.20 - 0.08 = 1.12 cm^3 (mirror of symmetric cut is a clean no-op).
    assert!((vol - 1.12).abs() < 1e-6, "expected 1.12, got {vol}");
}

#[test]
fn features_add_mirror_body_join_mirrors_all_active_solids() {
    let (mut files, doc, mut guids) = configured_files(DOCUMENT_PART, Default::default());
    let mut replay = replay_service();

    // Two disjoint blocks in Z >= 0: each 10x10 mm = 1x1 cm base, 0.5 cm tall => 0.5 cm^3 each.
    let s1 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [0.0, 10.0, 0.0, 10.0],
    );
    add_extrude(&mut files, &mut guids, &mut replay, s1, "5 mm", "new");

    let s2 = add_rect_sketch(
        &mut files,
        &mut guids,
        &mut replay,
        "XY",
        [20.0, 30.0, 0.0, 10.0],
    );
    add_extrude(&mut files, &mut guids, &mut replay, s2, "5 mm", "new");

    let client =
        Client::new(FileHost::new(&mut files, &mut guids, "test").with_part_update(&mut replay));
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "mirror".into(),
            args: serde_json::from_value(json!({
                "mode": "body",
                "operation": "join",
                "origin": [0.0, 0.0, 0.0],
                "normal": [0.0, 0.0, 1.0],
            }))
            .unwrap(),
        })
        .expect("add multibody mirror");

    let guid = files.workspace().identity(doc).unwrap().internal_name;
    let session = files.workspace().session(doc).unwrap();
    let slot = replay.slot(&files, doc).expect("replayed part slot");
    let latest = slot.latest().expect("latest evaluation");
    assert!(
        latest
            .evaluation
            .health()
            .iter()
            .all(|h| h.status == oblikovati_model::feature::FeatureEvaluationStatus::Healthy),
        "expected all features healthy, got {:?}",
        latest.evaluation.health()
    );
    let solids: Vec<_> = latest
        .evaluation
        .ordered_bodies()
        .filter(|body| !body.is_surface())
        .collect();
    assert_eq!(solids.len(), 2, "expected 2 joined mirrored solids");
    let total_vol: f64 = solids
        .iter()
        .map(|body| body.volume(session.history(), guid).unwrap())
        .sum();
    // 2 blocks * 0.5 cm^3 * 2 (mirrored across Z=0) = 2.0 cm^3.
    assert!(
        (total_vol - 2.0).abs() < 1e-4,
        "expected total volume 2.0 cm^3, got {total_vol:.6}"
    );
}
