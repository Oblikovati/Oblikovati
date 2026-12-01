// SPDX-License-Identifier: GPL-2.0-only
//! Per-frame CPU budget benchmark with `demo/motor/piston.opd` loaded (#4217).
#![cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "owner/files.rs"]
mod files;
use files::OwnerThreadGuids;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_head::{
    DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadSketchWork, HeadWork,
};
use oblikovati_persistence::file_access::NativeDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use std::{path::PathBuf, time::Instant};

#[derive(Clone)]
struct NoopWake;
impl DispatchWakeup for NoopWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

fn piston_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("OBK_PISTON_OPD") {
        let candidate = PathBuf::from(path);
        return candidate.exists().then_some(candidate);
    }
    let default = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios/demo/motor/piston.opd");
    default.exists().then_some(default)
}

#[test]
fn piston_per_frame_owner_work_stays_well_under_10ms_for_100_fps() {
    let Some(path) = piston_path() else {
        eprintln!("skipping piston frame perf test: fixture not present");
        return;
    };
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), NativeDocumentFiles);
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "perf-fps".into(),
        NoopWake,
        DesktopDispatchOptions::default(),
    )
    .with_extrusion_policy(oblikovati_drawing::modelling_policy())
    .expect("policy");
    let t0 = Instant::now();
    owner
        .open_document_from_gui(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .expect("open piston.opd");
    let open_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let loading = owner
        .gui_command_state()
        .expect("loading command state")
        .document_loading
        .expect("expected Loading piston.opd modal state after open");
    assert_eq!(loading.title(), "Loading piston.opd");
    assert!((0.0..=1.0).contains(&loading.progress));
    assert!(
        owner.defer_scene_for_loading(),
        "first frame must defer scene evaluation so the loading modal renders"
    );
    assert!(
        !owner.defer_scene_for_loading(),
        "second frame must proceed with scene evaluation"
    );

    let t_scene = Instant::now();
    let scene = owner
        .take_scene()
        .expect("initial take_scene")
        .expect("expected initial scene");
    owner.clear_document_loading();
    assert!(
        owner
            .gui_command_state()
            .expect("post-load command state")
            .document_loading
            .is_none(),
        "loading modal must disappear once loading completes"
    );
    let initial_scene_ms = t_scene.elapsed().as_secs_f64() * 1000.0;
    let total_tris: usize = scene.scene.triangles.len();
    eprintln!(
        "piston open_ms={open_ms:.1} initial_scene_ms={initial_scene_ms:.1} triangles={total_tris}"
    );

    // Warm up one frame
    let _ = owner.gui_command_state().expect("warmup gui_command_state");
    let _ = owner.datum_planes().expect("warmup datum_planes");
    let _ = owner.take_scene().expect("warmup take_scene");

    const FRAMES: usize = 50;
    let mut cmd_ms = 0.0;
    let mut datum_ms = 0.0;
    let mut scene_ms = 0.0;
    let mut sketch_ms = 0.0;
    for _ in 0..FRAMES {
        let t = Instant::now();
        let _ = owner.gui_command_state().expect("gui_command_state");
        cmd_ms += t.elapsed().as_secs_f64() * 1000.0;

        let t = Instant::now();
        let _ = owner.datum_planes().expect("datum_planes");
        datum_ms += t.elapsed().as_secs_f64() * 1000.0;

        let t = Instant::now();
        let _ = owner.take_scene().expect("take_scene");
        scene_ms += t.elapsed().as_secs_f64() * 1000.0;

        let t = Instant::now();
        let _ = owner.take_sketch_scene().expect("take_sketch_scene");
        sketch_ms += t.elapsed().as_secs_f64() * 1000.0;
    }
    let f = FRAMES as f64;
    let total_per_frame = (cmd_ms + datum_ms + scene_ms + sketch_ms) / f;
    let implied_fps = 1000.0 / total_per_frame.max(0.001);
    eprintln!(
        "piston per-frame ({FRAMES} frames): gui_cmd={:.3}ms datum={:.3}ms scene={:.3}ms sketch={:.3}ms TOTAL={:.3}ms (~{:.0} CPU FPS)",
        cmd_ms / f,
        datum_ms / f,
        scene_ms / f,
        sketch_ms / f,
        total_per_frame,
        implied_fps
    );
    assert!(
        total_per_frame < 9.0,
        "owner per-frame work took {total_per_frame:.2}ms/frame (> 9ms debug budget for >100 FPS)"
    );
}
