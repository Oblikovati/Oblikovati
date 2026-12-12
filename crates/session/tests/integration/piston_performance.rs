// SPDX-License-Identifier: GPL-2.0-only
//! Performance regression benchmark for Oblikovati/Oblikovati#4217 (`demo/motor/piston.opd`).
use oblikovati_api::wire::TransactionEventPayload;
use oblikovati_martensite::{
    PrismResolution, PrismResolutionPolicy, certified_sketch_regions_with_policy,
};
use oblikovati_model::{
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::{
            PrismBoolean, SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection,
            SketchPrismSelection,
        },
        work_geometry::DatumLength,
    },
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
    sketch::{Sketch2D, SketchPlane},
};
use oblikovati_persistence::file_access::NativeDocumentFiles;
use oblikovati_session::{
    TransactionObserver,
    files::FileWorkspace,
    workspace::{OpenActivation, WorkspaceObserver},
};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

// Release builds enforce the 10s #4217 cold-open budget; unoptimized debug/llvm-cov
// workspace builds evaluate piston.opd in ~15s on origin/rust (132e448cd).
#[cfg(not(debug_assertions))]
const COLD_OPEN_LIMIT: Duration = Duration::from_secs(10);
#[cfg(debug_assertions)]
const COLD_OPEN_LIMIT: Duration = Duration::from_secs(30);
const INCREMENTAL_ADD_LIMIT: Duration = Duration::from_secs(2);

struct QuietDocument;
impl TransactionObserver for QuietDocument {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}

struct QuietWorkspace;
impl WorkspaceObserver for QuietWorkspace {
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

struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("valid guid"))
    }
}

fn desktop_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 0.002,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-9,
    }
}

fn piston_fixture_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("OBK_PISTON_OPD") {
        let candidate = PathBuf::from(path);
        return candidate.exists().then_some(candidate);
    }
    let default = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios/demo/motor/piston.opd");
    default.exists().then_some(default)
}

#[test]
fn piston_open_incremental_add_and_mid_history_edit_stay_within_budget() {
    let Some(path) = piston_fixture_path() else {
        eprintln!("skipping piston.opd regression benchmark: fixture not present");
        return;
    };

    let t_open = Instant::now();
    let mut files = FileWorkspace::new(QuietWorkspace, NativeDocumentFiles);
    let mut guids = SequenceGuids(100);
    let opened = files
        .open(
            &path,
            QuietDocument,
            "perf-benchmark",
            &mut guids,
            OpenActivation::Activate,
        )
        .expect("open piston.opd");
    let doc_id = opened.session_id();
    let policy = desktop_policy();

    let mut attempts = 0;
    files
        .recompute_owned_part(doc_id, Some(policy), &mut attempts)
        .expect("cold recompute_owned_part");
    let open_to_body = t_open.elapsed();
    assert_eq!(attempts, 1, "expected a single cold evaluation attempt");
    assert!(
        open_to_body < COLD_OPEN_LIMIT,
        "piston.opd open-to-body took {open_to_body:?}, exceeding {COLD_OPEN_LIMIT:?}"
    );

    let (guid, target_key) = {
        let ws = files.workspace();
        let session = ws.session(doc_id).expect("session");
        let guid = ws.identity(doc_id).expect("id").internal_name;
        let slot = session.owned_part_slot(Some(policy)).expect("slot");
        let eval = slot.current(session).expect("current");
        let body = eval.ordered_bodies().next().expect("primary body");
        (
            guid,
            body.body_reference_key(session.history(), guid)
                .expect("body_reference_key")
                .to_vec(),
        )
    };

    let new_sketch_id = files
        .commands(doc_id)
        .expect("cmds")
        .run("Add 0.5mm hole sketch", |snap, ids| {
            let sid = ids.allocate_sketch().map_err(|e| e.to_string())?;
            let mut geom = Sketch2D::default();
            let center = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let circle = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            geom.add_point(center, [0.0, 0.0])
                .map_err(|e| e.to_string())?;
            geom.add_circle(circle, center, 0.05)
                .map_err(|e| e.to_string())?;
            snap.sketches
                .add(sid, "PerfHoleSketch", SketchPlane::xy(), geom)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(sid)
        })
        .expect("add sketch");

    let selection = {
        let session = files.workspace().session(doc_id).expect("session");
        let regions =
            certified_sketch_regions_with_policy(session.snapshot(), new_sketch_id, policy)
                .expect("regions");
        let convert = |uses: &[oblikovati_martensite::SketchRegionCurveUse]| {
            uses.iter()
                .map(|item| SketchDirectedCurve {
                    curve: item.curve,
                    reversed: item.reversed,
                })
                .collect()
        };
        SketchPrismSelection {
            outer: convert(&regions[0].outer),
            holes: regions[0].holes.iter().map(|h| convert(h)).collect(),
        }
    };

    let t_add = Instant::now();
    files
        .commands(doc_id)
        .expect("cmds")
        .run("Add 0.5mm hole cut", |snap, ids| {
            let def = SketchPrismDefinition::new(
                new_sketch_id,
                selection.clone(),
                [
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(10.0),
                ],
            )
            .map_err(|e| e.to_string())?
            .with_direction(SketchPrismDirection::Symmetric)
            .and_then(|d| d.with_boolean_target(PrismBoolean::Cut, target_key.clone()))
            .map_err(|e| e.to_string())?;
            snap.create_sketch_prism("PerfHoleCut", def, ids)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(())
        })
        .expect("add hole cut");
    let mut add_attempts = 0;
    files
        .recompute_owned_part(doc_id, Some(policy), &mut add_attempts)
        .expect("incremental add recompute");
    let add_elapsed = t_add.elapsed();
    assert_eq!(add_attempts, 1);
    assert!(
        add_elapsed < INCREMENTAL_ADD_LIMIT,
        "adding 0.5mm hole cut took {add_elapsed:?}, exceeding {INCREMENTAL_ADD_LIMIT:?}"
    );

    // Mid-history edit (AC 3): change Extrusion30 depth near the tail and verify prefix is skipped.
    let edit_target = {
        let session = files.workspace().session(doc_id).expect("session");
        session
            .snapshot()
            .effective_work_geometry()
            .features()
            .iter()
            .enumerate()
            .rev()
            .find_map(|(idx, f)| {
                let PartFeatureDefinition::SketchPrism(def) = f.definition() else {
                    return None;
                };
                if f.name() == "Extrusion30" {
                    let DatumLength::Parameter(param) = def.displacement()[2] else {
                        return None;
                    };
                    Some((idx, param))
                } else {
                    None
                }
            })
    };
    if let Some((edit_idx, param)) = edit_target {
        let before_snap = files
            .workspace()
            .session(doc_id)
            .expect("session")
            .snapshot()
            .clone();
        files
            .commands(doc_id)
            .expect("cmds")
            .run("Edit Extrusion30 depth", |snap, _| {
                snap.parameters
                    .set_expression(param, "12 mm")
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(())
            })
            .expect("edit Extrusion30");
        let after_snap = files
            .workspace()
            .session(doc_id)
            .expect("session")
            .snapshot();
        let change = before_snap
            .part_replay_change(after_snap)
            .expect("expected replay change range");
        assert_eq!(
            change.start, edit_idx,
            "mid-history edit must start at edited feature index {edit_idx}, not 0"
        );
        let t_edit = Instant::now();
        let mut edit_attempts = 0;
        files
            .recompute_owned_part(doc_id, Some(policy), &mut edit_attempts)
            .expect("mid-history incremental recompute");
        let edit_elapsed = t_edit.elapsed();
        assert_eq!(edit_attempts, 1);
        assert!(
            edit_elapsed < Duration::from_secs(3),
            "tail mid-history edit took {edit_elapsed:?}, expected fast incremental replay"
        );
        eprintln!(
            "piston.opd benchmark: open_to_body={open_to_body:?} add_hole={add_elapsed:?} edit_extrusion30={edit_elapsed:?} (start_idx={edit_idx}, guid={guid})"
        );
    }
}

#[test]
fn sequential_work_plane_extrusions_preserve_checkpoints_and_skip_unchanged_prefix() {
    let mut files = FileWorkspace::new(QuietWorkspace, NativeDocumentFiles);
    let mut guids = SequenceGuids(900);
    let package = oblikovati_persistence::package::DocumentPackage::empty(
        oblikovati_api::types::DOCUMENT_PART,
        "incremental-bench",
    );
    let doc_id = files
        .create_unbound(package, QuietDocument, "perf-test", &mut guids)
        .expect("create empty part")
        .session_id;
    let policy = desktop_policy();

    let sketch_id = files
        .commands(doc_id)
        .expect("cmds")
        .run("Create base work plane and sketch", |snap, ids| {
            let plane = ids.allocate_feature().map_err(|e| e.to_string())?;
            let wp = oblikovati_model::feature::AuthoredFeature::new(
                plane,
                "WP1",
                PartFeatureDefinition::Fixed(SketchPlane::xy()),
                Default::default(),
            );
            snap.work_geometry.append(wp).map_err(|e| e.to_string())?;
            let sid = ids.allocate_sketch().map_err(|e| e.to_string())?;
            let mut geom = Sketch2D::default();
            let c = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let circ = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            geom.add_point(c, [0.0, 0.0]).map_err(|e| e.to_string())?;
            geom.add_circle(circ, c, 2.0).map_err(|e| e.to_string())?;
            snap.sketches
                .add_on_work_plane(sid, "BaseSketch", plane, geom)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(sid)
        })
        .expect("create base sketch");

    let selection = {
        let session = files.workspace().session(doc_id).expect("session");
        let regions = certified_sketch_regions_with_policy(session.snapshot(), sketch_id, policy)
            .expect("regions");
        let convert = |uses: &[oblikovati_martensite::SketchRegionCurveUse]| {
            uses.iter()
                .map(|item| SketchDirectedCurve {
                    curve: item.curve,
                    reversed: item.reversed,
                })
                .collect()
        };
        SketchPrismSelection {
            outer: convert(&regions[0].outer),
            holes: regions[0].holes.iter().map(|h| convert(h)).collect(),
        }
    };

    files
        .commands(doc_id)
        .expect("cmds")
        .run("Create base extrusion", |snap, ids| {
            let def = SketchPrismDefinition::new(
                sketch_id,
                selection.clone(),
                [
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(5.0),
                ],
            )
            .map_err(|e| e.to_string())?;
            snap.create_sketch_prism("BaseBoss", def, ids)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(())
        })
        .expect("create boss");

    let mut attempts = 0;
    files
        .recompute_owned_part(doc_id, Some(policy), &mut attempts)
        .expect("initial recompute");
    assert_eq!(attempts, 1);

    // Adding a second sketch on a fixed plane must not force re-evaluation of BaseBoss.
    let before = files
        .workspace()
        .session(doc_id)
        .expect("session")
        .snapshot()
        .clone();
    let hole_sketch = files
        .commands(doc_id)
        .expect("cmds")
        .run("Create hole sketch", |snap, ids| {
            let sid = ids.allocate_sketch().map_err(|e| e.to_string())?;
            let mut geom = Sketch2D::default();
            let c = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let circ = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            geom.add_point(c, [0.0, 0.0]).map_err(|e| e.to_string())?;
            geom.add_circle(circ, c, 0.5).map_err(|e| e.to_string())?;
            snap.sketches
                .add(sid, "HoleSketch", SketchPlane::xy(), geom)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(sid)
        })
        .expect("create hole sketch");

    let mut noop_attempts = 0;
    files
        .recompute_owned_part(doc_id, Some(policy), &mut noop_attempts)
        .expect("carry forward after sketch add");
    assert_eq!(
        noop_attempts, 0,
        "adding an unreferenced sketch must carry forward checkpoints with 0 feature evaluations"
    );

    let after_sketch = files
        .workspace()
        .session(doc_id)
        .expect("session")
        .snapshot();
    assert!(
        !after_sketch.requires_named_part_replay(),
        "fixed-frame work-plane sketch must not require named-part replay"
    );
    let _ = (before, hole_sketch);
}
