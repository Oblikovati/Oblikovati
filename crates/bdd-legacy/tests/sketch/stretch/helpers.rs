// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, UI, picking, and inspection helpers for `features/sketch/stretch`.
use super::{ApplicationWorld, diagnostics, move_precise};
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_gui::{
    GuiSketchStretchAction, GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy,
    GuiSketchStretchStage,
};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct StretchTestMemory {
    pub saved_path: Option<std::path::PathBuf>,
    pub points_before: Vec<[f64; 2]>,
    pub points_after: Vec<[f64; 2]>,
    pub undone_points: Option<Vec<[f64; 2]>>,
    pub lines_before: Vec<(SketchEntityId, [[f64; 2]; 2])>,
    pub remembered_settings_px: Option<[i32; 2]>,
    pub bar_pos_before: Option<[f32; 2]>,
    pub bar_pos_after: Option<[f32; 2]>,
    pub triad_before: Option<[f64; 2]>,
}

thread_local! {
    pub(super) static STRETCH_MEM: RefCell<StretchTestMemory> =
        RefCell::new(StretchTestMemory::default());
}

pub(super) fn open_stretch_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    STRETCH_MEM.with(|slot| {
        *slot.borrow_mut() = StretchTestMemory {
            saved_path: Some(dest.clone()),
            ..StretchTestMemory::default()
        };
    });
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened fixture session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .or_else(|| session.snapshot().sketches.sketches().first())
            .unwrap_or_else(|| panic!("expected Sketch1 in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit Sketch1 in {relative}: {err}"));
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    snapshot_baseline(world);
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/stretch/[^`]+\.opd)` (?:is open|has been opened) with Sketch1 being edited in RIGHT view$"
)]
fn open_stretch_fixture_right_view(world: &mut ApplicationWorld, relative: String) {
    open_stretch_fixture(world, &relative);
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/auto-dimension/free-line\.opd)` is open with Sketch1 being edited$"
)]
fn open_free_line_fixture(world: &mut ApplicationWorld, relative: String) {
    open_stretch_fixture(world, &relative);
}

pub(super) fn snapshot_baseline(world: &mut ApplicationWorld) {
    zoom_all(world);
    let sketch = current_sketch(world);
    let points: Vec<[f64; 2]> = sketch.points().iter().map(|p| p.position).collect();
    let lines: Vec<_> = sketch
        .lines()
        .iter()
        .map(|l| (l.id, line_endpoints(&sketch, l.id)))
        .collect();
    STRETCH_MEM.with(|slot| {
        let mut mem = slot.borrow_mut();
        mem.points_before = points;
        mem.lines_before = lines;
    });
}

pub(super) fn current_sketch(world: &mut ApplicationWorld) -> Sketch2D {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("sketch")
        .geometry()
        .clone()
}

pub(super) fn open_stretch(world: &mut ApplicationWorld) {
    if world.state().sketch_stretch.is_some() {
        return;
    }
    if !world.frame.runs.iter().any(|run| run.text == "Stretch") {
        let button = move_precise::collapsed_modify_button(world);
        world.click(button);
    }
    world.click_text("Stretch");
    assert!(
        world.state().sketch_stretch.is_some(),
        "Stretch did not open"
    );
}

pub(super) fn set_stretch_checkbox(world: &mut ApplicationWorld, run_label: &str, desired: bool) {
    let run = world.run_in_window("Stretch", run_label);
    if world.checked_run(run) != desired {
        world.click(diagnostics::pointer_pixels(run.center()));
    }
    let updated = world.run_in_window("Stretch", run_label);
    assert_eq!(
        world.checked_run(updated),
        desired,
        "Stretch checkbox {run_label} did not become {desired}"
    );
}

pub(super) fn ensure_stretch_options(world: &mut ApplicationWorld, precise: bool, optimize: bool) {
    set_stretch_checkbox(world, "PreciseInput", precise);
    set_stretch_checkbox(world, "OptimizeforSingleSelection", optimize);
}

pub(super) fn set_stretch_policies(
    world: &mut ApplicationWorld,
    dim: GuiSketchStretchDimPolicy,
    geom: GuiSketchStretchGeomPolicy,
) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetDimPolicy(dim));
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetGeomPolicy(geom));
    world.pump(Vec::new());
}

pub(super) fn click_stretch_base_point(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Stretch", "BasePoint").center();
    world.click(diagnostics::pointer_pixels(button));
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch open").stage,
        GuiSketchStretchStage::BasePoint
    );
}

pub(super) fn respond_dim_relax(world: &mut ApplicationWorld, relax: bool) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::RespondDimRelax(relax));
    world.pump(Vec::new());
}

pub(super) fn respond_geom_remove(world: &mut ApplicationWorld, remove: bool) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::RespondGeomRemove(remove));
    world.pump(Vec::new());
}

pub(super) fn line_endpoints(sketch: &Sketch2D, id: SketchEntityId) -> [[f64; 2]; 2] {
    let line = sketch.line(id).expect("line");
    [
        sketch.point(line.endpoints[0]).expect("p0").position,
        sketch.point(line.endpoints[1]).expect("p1").position,
    ]
}

pub(super) fn line_length(pts: [[f64; 2]; 2]) -> f64 {
    (pts[1][0] - pts[0][0]).hypot(pts[1][1] - pts[0][1])
}

pub(super) fn line_midpoint(pts: [[f64; 2]; 2]) -> [f64; 2] {
    [(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5]
}

pub(super) fn click_sketch_point(world: &mut ApplicationWorld, point: [f64; 2]) {
    let pixel = world.sketch_pixel_of(point);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

pub(super) fn click_sketch_line(world: &mut ApplicationWorld, id: SketchEntityId) {
    let sketch = current_sketch(world);
    let pts = line_endpoints(&sketch, id);
    let pick = [
        pts[0][0] + (pts[1][0] - pts[0][0]) * 0.35,
        pts[0][1] + (pts[1][1] - pts[0][1]) * 0.35,
    ];
    click_sketch_point(world, pick);
}

pub(super) use super::stretch_geometry_helpers::*;
