// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, UI, policy, and geometry helpers for `features/sketch/move` BDD scenarios.
use super::{ApplicationWorld, diagnostics, move_precise};
use crate::work_sketch::HeadSketchWork;
use oblikovati_gui::{
    GuiSketchMoveAction, GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage,
};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use std::cell::RefCell;
use std::path::PathBuf;

#[derive(Default)]
pub(super) struct MoveTestMemory {
    pub saved_path: Option<PathBuf>,
    pub points_before: Vec<(SketchEntityId, [f64; 2])>,
    pub lines_before: Vec<(SketchEntityId, [[f64; 2]; 2])>,
    pub circles_before: Vec<(SketchEntityId, [f64; 2], f64)>,
    pub spline_points_before: Vec<[f64; 2]>,
    pub rect_edge_id: Option<SketchEntityId>,
    pub rect_lower_pt_id: Option<SketchEntityId>,
    pub rect_circle_id: Option<SketchEntityId>,
    pub target_1_id: Option<SketchEntityId>,
    pub target_2_id: Option<SketchEntityId>,
}

thread_local! {
    pub(super) static MOVE_MEM: RefCell<MoveTestMemory> = RefCell::new(MoveTestMemory::default());
}

pub(super) fn saved_path() -> Option<PathBuf> {
    MOVE_MEM.with(|m| m.borrow().saved_path.clone())
}

pub(super) fn open_move_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    MOVE_MEM.with(|slot| {
        *slot.borrow_mut() = MoveTestMemory {
            saved_path: Some(dest.clone()),
            ..MoveTestMemory::default()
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
    zoom_all(world);
    world.remember_edited_sketch(Vec::new());
    snapshot_baseline(world);
}

pub(super) fn zoom_all(world: &mut ApplicationWorld) {
    use oblikovati_automation::PartViewDisplayAccess;
    let sketch = current_sketch(world);
    let mut max_coord = 4.0_f64;
    for pt in sketch.points() {
        max_coord = max_coord
            .max(pt.position[0].abs())
            .max(pt.position[1].abs());
    }
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(mut camera) = display.camera() {
        camera.scale = (max_coord * 3.0).max(10.0);
        let _ = display.apply(&camera);
    }
    world.pump(Vec::new());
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
        .expect("active session")
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("edited sketch")
        .geometry()
        .clone()
}

pub(super) fn line_endpoints(sketch: &Sketch2D, id: SketchEntityId) -> [[f64; 2]; 2] {
    let line = sketch.line(id).expect("line");
    [
        sketch.point(line.endpoints[0]).expect("p0").position,
        sketch.point(line.endpoints[1]).expect("p1").position,
    ]
}

pub(super) fn snapshot_baseline(world: &mut ApplicationWorld) {
    let sketch = current_sketch(world);
    let points = sketch.points().iter().map(|p| (p.id, p.position)).collect();
    let lines = sketch
        .lines()
        .iter()
        .map(|l| (l.id, line_endpoints(&sketch, l.id)))
        .collect();
    let circles = sketch
        .circles()
        .iter()
        .map(|c| {
            (
                c.id,
                sketch.point(c.center).expect("center").position,
                c.radius,
            )
        })
        .collect();
    let spline_points = sketch
        .splines()
        .first()
        .map(|sp| {
            sp.points()
                .iter()
                .filter_map(|id| sketch.point(*id).ok().map(|p| p.position))
                .collect()
        })
        .unwrap_or_default();
    MOVE_MEM.with(|slot| {
        let mut mem = slot.borrow_mut();
        mem.points_before = points;
        mem.lines_before = lines;
        mem.circles_before = circles;
        mem.spline_points_before = spline_points;
    });
}

pub(super) fn open_move_clean(world: &mut ApplicationWorld) {
    if world.state().sketch_move.is_none() {
        move_precise::open_move(world);
    }
    assert!(world.state().sketch_move.is_some(), "Move did not open");
}

pub(super) fn set_move_checkbox(world: &mut ApplicationWorld, run_label: &str, desired: bool) {
    let run = world.run_in_window("Move", run_label);
    if world.checked_run(run) != desired {
        world.click(diagnostics::pointer_pixels(run.center()));
        world.pump(Vec::new());
    }
    let updated = world.run_in_window("Move", run_label);
    assert_eq!(
        world.checked_run(updated),
        desired,
        "Move checkbox {run_label} did not become {desired}"
    );
}

pub(super) fn ensure_move_options(
    world: &mut ApplicationWorld,
    copy: bool,
    precise: bool,
    optimize: bool,
) {
    open_move_clean(world);
    set_move_checkbox(world, "Copy", copy);
    set_move_checkbox(world, "PreciseInput", precise);
    set_move_checkbox(world, "OptimizeforSingleSelection", optimize);
}

pub(super) fn expand_move_policies(world: &mut ApplicationWorld) {
    open_move_clean(world);
    if !world.window_text("Move").contains("RelaxDimensions") {
        let header = world.run_in_window("Move", "ConstraintPolicies").center();
        world.click(diagnostics::pointer_pixels(header));
        world.pump(Vec::new());
    }
    assert!(
        world.window_text("Move").contains("RelaxDimensions"),
        "Constraint Policies did not expand: {:?}",
        world.window_text("Move")
    );
}

pub(super) fn set_move_policies(
    world: &mut ApplicationWorld,
    dim: GuiSketchMoveDimPolicy,
    geom: GuiSketchMoveGeomPolicy,
) {
    open_move_clean(world);
    world
        .app()
        .owner
        .sketch_move_from_gui(GuiSketchMoveAction::SetDimPolicy(dim))
        .expect("set Move dim policy");
    world
        .app()
        .owner
        .sketch_move_from_gui(GuiSketchMoveAction::SetGeomPolicy(geom))
        .expect("set Move geom policy");
    world.pump(Vec::new());
    let status = world.state().sketch_move.expect("Move");
    assert_eq!(status.dim_policy, dim);
    assert_eq!(status.geom_policy, geom);
}

pub(super) fn click_move_done(world: &mut ApplicationWorld) {
    let done = world.run_in_window("Move", "Done").center();
    world.click(diagnostics::pointer_pixels(done));
    world.pump(Vec::new());
    assert!(world.state().sketch_move.is_none(), "Move did not close");
}

pub(super) fn restore_move_prompt_and_done(world: &mut ApplicationWorld) {
    set_move_policies(
        world,
        GuiSketchMoveDimPolicy::Prompt,
        GuiSketchMoveGeomPolicy::Prompt,
    );
    click_move_done(world);
}

pub(super) fn click_move_base_button(world: &mut ApplicationWorld) {
    let base = world.run_in_window("Move", "BasePoint").center();
    world.click(diagnostics::pointer_pixels(base));
    world.pump(Vec::new());
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Base
    );
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        return;
    }
    if world.frame.runs.iter().any(|run| run.text == "Measure") {
        world.click_text("Measure");
    } else {
        world.click_text("Inspect");
        world.click_text("Measure");
    }
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "Measure panel did not open"
    );
}

pub(super) fn close_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        let done = world.run_in_window("Measure", "Done").center();
        world.click(diagnostics::pointer_pixels(done));
        world.pump(Vec::new());
    }
    assert!(
        diagnostics::window_geometry("Measure").is_none(),
        "Measure panel did not close"
    );
}
