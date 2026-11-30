// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, UI, picking, and measurement helpers for `features/sketch/rotate`.
use super::{ApplicationWorld, diagnostics, move_precise};
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_gui::{
    GuiShellAction, GuiSketchRotateAction, GuiSketchRotateDimPolicy, GuiSketchRotateGeomPolicy,
    GuiSketchRotateStage,
};
use oblikovati_viewport::ViewportPhysicalKey;
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct RotateTestMemory {
    pub circle_center_before: Option<[f64; 2]>,
    pub circle_center_after: Option<[f64; 2]>,
    pub line_points_before: Vec<[[f64; 2]; 2]>,
    pub line_points_after: Vec<[[f64; 2]; 2]>,
    pub ellipse_center_before: Option<[f64; 2]>,
    pub preview_before_reverse: Option<[[f64; 2]; 2]>,
    pub measured_rows: Vec<String>,
}

thread_local! {
    pub(super) static ROTATE_MEM: RefCell<RotateTestMemory> = RefCell::new(RotateTestMemory::default());
}

pub(super) fn open_rotate_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    ROTATE_MEM.with(|slot| *slot.borrow_mut() = RotateTestMemory::default());
    super::copy_helpers::LAST_SAVED_PATH.with(|slot| *slot.borrow_mut() = Some(dest.clone()));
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
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:rotate|stretch|rectangle-two-point)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_rotate_fixture_step(world: &mut ApplicationWorld, relative: String) {
    open_rotate_fixture(world, &relative);
}

pub(super) fn open_rotate(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|run| run.text == "Rotate") {
        let button = move_precise::collapsed_modify_button(world);
        world.click(button);
    }
    world.click_text("Rotate");
    assert!(world.state().sketch_rotate.is_some(), "Rotate did not open");
}

pub(super) fn set_rotate_checkbox(world: &mut ApplicationWorld, run_label: &str, desired: bool) {
    let run = world.run_in_window("Rotate", run_label);
    if world.checked_run(run) != desired {
        world.click(diagnostics::pointer_pixels(run.center()));
    }
    let updated = world.run_in_window("Rotate", run_label);
    assert_eq!(
        world.checked_run(updated),
        desired,
        "Rotate checkbox {run_label} did not become {desired}"
    );
}

pub(super) fn ensure_rotate_options(
    world: &mut ApplicationWorld,
    copy: bool,
    precise: bool,
    optimize: bool,
) {
    set_rotate_checkbox(world, "Copy", copy);
    set_rotate_checkbox(world, "PreciseInput", precise);
    set_rotate_checkbox(world, "OptimizeforSingleSelection", optimize);
}

pub(super) fn click_rotate_center_point(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Rotate", "CenterPoint").center();
    world.click(diagnostics::pointer_pixels(button));
    assert_eq!(
        world.state().sketch_rotate.expect("Rotate open").stage,
        GuiSketchRotateStage::Center
    );
}

pub(super) fn click_rotate_apply(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Rotate", "Apply").center();
    world.click(diagnostics::pointer_pixels(button));
}

pub(super) fn click_rotate_done(world: &mut ApplicationWorld) {
    let done = world.run_in_window("Rotate", "Done").center();
    world.click(diagnostics::pointer_pixels(done));
    assert!(
        world.state().sketch_rotate.is_none(),
        "Rotate did not close"
    );
}

pub(super) fn dispatch_rotate(world: &mut ApplicationWorld, action: GuiSketchRotateAction) {
    let _ = world.app().owner.sketch_rotate_from_gui(action.clone());
    let _ = GuiShellAction::SketchRotate(action);
    world.pump(Vec::new());
}

pub(super) fn set_rotate_policies(
    world: &mut ApplicationWorld,
    dim: GuiSketchRotateDimPolicy,
    geom: GuiSketchRotateGeomPolicy,
) {
    dispatch_rotate(world, GuiSketchRotateAction::SetDimPolicy(dim));
    dispatch_rotate(world, GuiSketchRotateAction::SetGeomPolicy(geom));
}

pub(super) fn enter_angle_digits(world: &mut ApplicationWorld, keys: &[&str]) {
    for &key in keys {
        world.type_text(key);
    }
}

pub(super) fn replace_angle_field(world: &mut ApplicationWorld, value: &str) {
    let label = world.run_in_window("Rotate", "Angle");
    let field = [label.maximum[0] + 30.0, label.center()[1]];
    world.click(diagnostics::pointer_pixels(field));
    world.key(ViewportPhysicalKey::A, true);
    world.type_text(value);
}

pub(super) fn home_then_minus_angle(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Home, false);
    world.type_text("-");
}

pub(super) fn sketch_pixel(world: &mut ApplicationWorld, point: [f64; 2]) -> [i32; 2] {
    world.sketch_pixel_of(point)
}

pub(super) fn origin_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    sketch_pixel(world, [0.0, 0.0])
}

pub(super) fn circle_edge_pixel(world: &mut ApplicationWorld, index: usize) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let circle = &geometry.circles()[index];
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    sketch_pixel(world, [center[0] + circle.radius, center[1]])
}

pub(super) fn ellipse_edge_pixel(world: &mut ApplicationWorld, index: usize) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let ellipse = &geometry.ellipses()[index];
    let center = geometry
        .point(ellipse.center())
        .expect("ellipse center")
        .position;
    let [major, _] = ellipse.radii();
    let axis = ellipse.major_axis();
    sketch_pixel(
        world,
        [center[0] + axis[0] * major, center[1] + axis[1] * major],
    )
}

pub(super) fn line_midpoint_pixel(world: &mut ApplicationWorld, index: usize) -> [i32; 2] {
    let [a, b] = line_endpoints(world, index);
    sketch_pixel(world, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
}

pub(super) fn line_endpoints(world: &mut ApplicationWorld, index: usize) -> [[f64; 2]; 2] {
    let geometry = world.edited_geometry();
    let line = &geometry.lines()[index];
    [
        geometry.point(line.endpoints[0]).expect("p0").position,
        geometry.point(line.endpoints[1]).expect("p1").position,
    ]
}

pub(super) fn all_line_endpoints(world: &mut ApplicationWorld) -> Vec<[[f64; 2]; 2]> {
    let geometry = world.edited_geometry();
    geometry
        .lines()
        .iter()
        .map(|line| {
            [
                geometry.point(line.endpoints[0]).expect("p0").position,
                geometry.point(line.endpoints[1]).expect("p1").position,
            ]
        })
        .collect()
}

pub(super) fn preview_line_endpoints(
    world: &mut ApplicationWorld,
    index: usize,
) -> Option<[[f64; 2]; 2]> {
    let preview = world.app().owner.sketch_preview()?;
    let oblikovati_viewport::ViewportSketchPreview::Resolved { geometry, .. } = preview else {
        return None;
    };
    let line = geometry.lines().get(index)?;
    Some([
        geometry.point(line.endpoints[0]).ok()?.position,
        geometry.point(line.endpoints[1]).ok()?.position,
    ])
}

pub(super) fn set_reference_mode(world: &mut ApplicationWorld, mode: &str) {
    let text = world.window_text("Precise Input");
    let current = if text.contains("Rel") { "Rel" } else { "Abs" };
    let button = world.run_in_window("Precise Input", current).center();
    world.click(diagnostics::pointer_pixels(button));
    world.click_text(mode);
}

pub(super) fn choose_precise_mode(world: &mut ApplicationWorld, mode: &str) {
    let button = world.run_in_window("Precise Input", "Mode").center();
    world.click(diagnostics::pointer_pixels(button));
    world.click_text(mode);
}

pub(super) fn enter_precise_xy(world: &mut ApplicationWorld, x: &str, y: &str) {
    world.click_precise_field("X");
    world.key(ViewportPhysicalKey::A, true);
    world.type_text(x);
    world.key(ViewportPhysicalKey::Tab, false);
    world.type_text(y);
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

pub(super) fn measure_two_lines(
    world: &mut ApplicationWorld,
    first: usize,
    second: usize,
) -> Vec<String> {
    world.click_text("Inspect");
    world.click_text("Measure");
    let [a0, b0] = line_endpoints(world, first);
    let [a1, b1] = line_endpoints(world, second);
    let p0 = sketch_pixel(
        world,
        [
            a0[0] + (b0[0] - a0[0]) * 0.25,
            a0[1] + (b0[1] - a0[1]) * 0.25,
        ],
    );
    let p1 = sketch_pixel(
        world,
        [
            a1[0] + (b1[0] - a1[0]) * 0.25,
            a1[1] + (b1[1] - a1[1]) * 0.25,
        ],
    );
    world.sketch_click(p0);
    world.sketch_click(p1);
    let rows = world.state().measure.expect("Measure open").rows;
    world.click_text("Sketch");
    rows
}

pub(super) fn send_escape(world: &mut ApplicationWorld) {
    world.escape();
}
