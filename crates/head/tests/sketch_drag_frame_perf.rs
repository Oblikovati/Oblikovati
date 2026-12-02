// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D sketch drag frame-time benchmark (#4170).
#![cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "owner/files.rs"]
mod files;
use files::OwnerThreadGuids;
use oblikovati_api::{
    client::Client,
    wire::{AddSketchEntityArgs, CreateDocumentArgs, CreateSketchArgs},
};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_head::{
    DesktopCommandNotice, DesktopDispatchOptions, DesktopObservations, DesktopOwner,
    HeadDatumPlaneUpdate, HeadGuiUpdate, HeadOptions, HeadPresentation, HeadSketchEdit,
    HeadSketchSceneUpdate, HeadWindow, HeadWork, NativeHeadWindow, SketchPlacementTool,
    run_window_with_owner,
};
use oblikovati_model::sketch::SketchPlane;
use oblikovati_persistence::file_access::NativeDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportSketchFeedback,
    ViewportSketchPreview,
};
use std::time::{Duration, Instant};

const WARMUP_FRAMES: usize = 4;
const ANCHOR_FRAMES: usize = 2;
const DRAG_FRAMES: usize = 50;

#[derive(Clone)]
struct NoopWake;
impl DispatchWakeup for NoopWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Default)]
struct SeriesMetrics {
    gui_calls: usize,
    gui_ms: f64,
    present_ms: f64,
    preview_calls: usize,
    preview_ms: f64,
    frame_times_ms: Vec<f64>,
}

impl SeriesMetrics {
    fn report(&self, label: &str, events_per_frame: usize) -> (f64, f64, f64, f64) {
        let mut sorted = self.frame_times_ms.clone();
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len().max(1) as f64;
        let mean = sorted.iter().sum::<f64>() / n;
        let p50 = percentile(&sorted, 0.50);
        let p95 = percentile(&sorted, 0.95);
        let max = sorted.last().copied().unwrap_or(0.0);
        let gui = self.gui_ms / n;
        let present = self.present_ms / n;
        let preview = self.preview_ms / n;
        let other = (mean - gui - present - preview).max(0.0);
        let gui_calls = self.gui_calls as f64 / n;
        eprintln!(
            "[{label}] frames={} ev/f={events_per_frame} | p50={p50:.2}ms p95={p95:.2}ms max={max:.2}ms mean={mean:.2}ms | gui={gui:.2}ms ({gui_calls:.1} calls/f) present={present:.2}ms preview={preview:.2}ms owner+proj={other:.2}ms",
            sorted.len()
        );
        (p50, p95, max, mean)
    }
}

struct DragBenchWindow {
    native: NativeHeadWindow,
    frame_index: usize,
    start_px: Option<[i32; 2]>,
    frame_start: Option<Instant>,
    single: SeriesMetrics,
    batched: SeriesMetrics,
}

impl DragBenchWindow {
    fn new(native: NativeHeadWindow) -> Self {
        Self {
            native,
            frame_index: 0,
            start_px: None,
            frame_start: None,
            single: SeriesMetrics::default(),
            batched: SeriesMetrics::default(),
        }
    }

    fn active_metrics(&mut self) -> Option<&mut SeriesMetrics> {
        let single_start = WARMUP_FRAMES + ANCHOR_FRAMES;
        let batch_start = single_start + DRAG_FRAMES;
        let batch_end = batch_start + DRAG_FRAMES;
        if (single_start..batch_start).contains(&self.frame_index) {
            Some(&mut self.single)
        } else if (batch_start..batch_end).contains(&self.frame_index) {
            Some(&mut self.batched)
        } else {
            None
        }
    }
}

impl HeadWindow for DragBenchWindow {
    fn events(&mut self, _limit: usize) -> Result<Vec<ViewportEvent>, String> {
        let idx = self.frame_index;
        self.frame_index += 1;
        if self.active_metrics().is_some() {
            self.frame_start = Some(Instant::now());
        }
        if idx < WARMUP_FRAMES {
            return Ok(Vec::new());
        }
        if idx == WARMUP_FRAMES {
            let start = self.native.sketch_pixel(SketchPlane::xy(), [0.5, 0.5])?;
            self.start_px = Some(start);
            return Ok(vec![
                ViewportEvent::Input(ViewportInput::Motion {
                    position: start,
                    modifiers: ViewportModifiers::default(),
                }),
                ViewportEvent::Input(ViewportInput::Button {
                    button: ViewportButton::Left,
                    pressed: true,
                    position: start,
                    modifiers: ViewportModifiers::default(),
                }),
                ViewportEvent::Input(ViewportInput::Button {
                    button: ViewportButton::Left,
                    pressed: false,
                    position: start,
                    modifiers: ViewportModifiers::default(),
                }),
            ]);
        }
        let start = self.start_px.unwrap_or([640, 400]);
        let single_start = WARMUP_FRAMES + ANCHOR_FRAMES;
        let batch_start = single_start + DRAG_FRAMES;
        if idx < single_start {
            return Ok(Vec::new());
        }
        if idx < batch_start {
            let step = (idx - single_start + 1) as i32;
            return Ok(vec![ViewportEvent::Input(ViewportInput::Motion {
                position: [start[0] + step * 3, start[1] + (step % 9) - 4],
                modifiers: ViewportModifiers::default(),
            })]);
        }
        let f = (idx - batch_start) as i32;
        Ok((0..4)
            .map(|sub| {
                let step = f * 4 + sub + 1;
                ViewportEvent::Input(ViewportInput::Motion {
                    position: [start[0] + step, start[1] - (step % 9) + 4],
                    modifiers: ViewportModifiers::default(),
                })
            })
            .collect())
    }

    fn gui_frame(
        &mut self,
        event: Option<&ViewportEvent>,
        commands: &oblikovati_gui::GuiCommandState,
    ) -> Result<HeadGuiUpdate, String> {
        let t = Instant::now();
        let out = self.native.gui_frame(event, commands)?;
        let elapsed = t.elapsed().as_secs_f64() * 1000.0;
        if let Some(m) = self.active_metrics() {
            m.gui_calls += 1;
            m.gui_ms += elapsed;
        }
        Ok(out)
    }

    fn set_sketch_preview(
        &mut self,
        preview: Option<&ViewportSketchPreview>,
    ) -> Result<bool, String> {
        let t = Instant::now();
        let out = self.native.set_sketch_preview(preview)?;
        let elapsed = t.elapsed().as_secs_f64() * 1000.0;
        if let Some(m) = self.active_metrics() {
            m.preview_calls += 1;
            m.preview_ms += elapsed;
        }
        Ok(out)
    }

    fn present(&mut self) -> Result<HeadPresentation, String> {
        let t = Instant::now();
        let out = self.native.present()?;
        let elapsed = t.elapsed().as_secs_f64() * 1000.0;
        if let Some(start) = self.frame_start.take() {
            let total = start.elapsed().as_secs_f64() * 1000.0;
            if let Some(m) = self.active_metrics() {
                m.present_ms += elapsed;
                m.frame_times_ms.push(total);
            }
        }
        Ok(out)
    }

    fn wait(&mut self, _timeout: Option<Duration>) -> Result<bool, String> {
        Ok(true)
    }

    fn finish(&mut self) -> Result<(), String> {
        self.native.finish()
    }

    fn set_sketch_edit(&mut self, edit: Option<HeadSketchEdit>) -> Result<bool, String> {
        self.native.set_sketch_edit(edit)
    }

    fn submit_sketch_scene(&mut self, update: HeadSketchSceneUpdate) -> Result<(), String> {
        self.native.submit_sketch_scene(update)
    }

    fn submit_scene(&mut self, update: oblikovati_head::HeadSceneUpdate) -> Result<(), String> {
        self.native.submit_scene(update)
    }

    fn set_tool_feedback(
        &mut self,
        feedback: Option<&ViewportSketchFeedback>,
    ) -> Result<bool, String> {
        self.native.set_tool_feedback(feedback)
    }

    fn sketch_point(
        &self,
        pixel: [i32; 2],
        plane: SketchPlane,
    ) -> Result<Option<[f64; 2]>, String> {
        self.native.sketch_point(pixel, plane)
    }

    fn sketch_pixel(&self, plane: SketchPlane, point: [f64; 2]) -> Result<[i32; 2], String> {
        self.native.sketch_pixel(plane, point)
    }

    fn sketch_pixels(
        &self,
        plane: SketchPlane,
        points: &[[f64; 2]],
    ) -> Result<Vec<[i32; 2]>, String> {
        self.native.sketch_pixels(plane, points)
    }

    fn allows_ready_sketch_motion(&self, pixel: [i32; 2]) -> bool {
        self.native.allows_ready_sketch_motion(pixel)
    }

    fn has_gui_frame(&self) -> bool {
        self.native.has_gui_frame()
    }

    fn window_capture_extent(&mut self) -> Result<Option<[u32; 2]>, String> {
        self.native.window_capture_extent()
    }

    fn synchronize_projection_extent(&mut self) -> Result<bool, String> {
        self.native.synchronize_projection_extent()
    }

    fn view_camera(&self) -> Result<oblikovati_viewport::ViewportCamera, String> {
        self.native.view_camera()
    }

    fn set_datum_planes(&mut self, update: &HeadDatumPlaneUpdate) -> Result<bool, String> {
        self.native.set_datum_planes(update)
    }

    fn show_command_notice(&mut self, notice: DesktopCommandNotice) -> Result<(), String> {
        self.native.show_command_notice(notice)
    }
}

fn setup_active_sketch_owner() -> DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    NativeDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    NoopWake,
> {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), NativeDocumentFiles);
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "sketch-drag-perf".into(),
        NoopWake,
        DesktopDispatchOptions::default(),
    )
    .with_extrusion_policy(oblikovati_drawing::modelling_policy())
    .expect("policy");
    let client = Client::new(owner.document_host());
    let created = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "DragPerf.opd".into(),
            ..Default::default()
        })
        .expect("create part");
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create sketch");
    for (a, b) in [
        ([0.0, 0.0], [4.0, 0.0]),
        ([4.0, 0.0], [4.0, 3.0]),
        ([4.0, 3.0], [0.0, 3.0]),
        ([0.0, 3.0], [0.0, 0.0]),
        ([-2.0, -1.0], [1.0, -1.0]),
    ] {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                kind: "line".into(),
                points: Some(vec![Some(a.to_vec()), Some(b.to_vec())]),
                ..Default::default()
            })
            .expect("add line");
    }
    let sketch = owner
        .gui_command_state()
        .expect("initial state")
        .browser
        .expect("browser")
        .sketches[0]
        .id;
    owner
        .begin_sketch_edit(created.id, sketch)
        .expect("enter sketch edit");
    owner
        .start_sketch_placement(created.id, sketch, SketchPlacementTool::Line)
        .expect("start line placement");
    owner
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

#[test]
fn interactive_sketch_drag_frame_time_benchmark() {
    let native = NativeHeadWindow::open().expect("open native window");
    let mut window = DragBenchWindow::new(native);
    let mut owner = setup_active_sketch_owner();

    let total_frames = (WARMUP_FRAMES + ANCHOR_FRAMES + DRAG_FRAMES * 2) as u64;
    run_window_with_owner(
        &mut window,
        HeadOptions {
            frames: Some(total_frames),
        },
        &mut owner,
    )
    .expect("run drag benchmark");

    let (p50_single, _, _, _) = window.single.report("drag-1ev", 1);
    let (p50_batch, _, _, _) = window.batched.report("drag-4ev", 4);
    assert_eq!(window.single.frame_times_ms.len(), DRAG_FRAMES);
    assert_eq!(window.batched.frame_times_ms.len(), DRAG_FRAMES);
    assert_eq!(
        window.single.gui_calls, DRAG_FRAMES,
        "expected exactly 1 gui_frame call per single-event drag frame"
    );
    assert_eq!(
        window.batched.gui_calls, DRAG_FRAMES,
        "expected exactly 1 gui_frame call per batched-event drag frame"
    );
    let cpu_single = (window.single.frame_times_ms.iter().sum::<f64>() - window.single.present_ms)
        / DRAG_FRAMES as f64;
    let cpu_batch = (window.batched.frame_times_ms.iter().sum::<f64>() - window.batched.present_ms)
        / DRAG_FRAMES as f64;
    assert!(
        cpu_single < 16.67 && cpu_batch < 16.67,
        "drag CPU per frame exceeded 16.67ms budget: single={cpu_single:.2}ms batch={cpu_batch:.2}ms"
    );
    assert!(p50_single > 0.0 && p50_batch > 0.0);
}
