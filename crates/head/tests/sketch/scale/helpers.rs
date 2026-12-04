// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, UI, picking, and measurement helpers for `features/sketch/scale`.
use super::{ApplicationWorld, diagnostics, move_precise};
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_gui::{
    GuiSketchScaleAction, GuiSketchScaleDimPolicy, GuiSketchScaleGeomPolicy, GuiSketchScaleStage,
};
use oblikovati_viewport::ViewportPhysicalKey;
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct ScaleTestMemory {
    pub circle_center_before: Option<[f64; 2]>,
    pub circle_radius_before: Option<f64>,
    pub ellipse_center_before: Option<[f64; 2]>,
    pub ellipse_radii_before: Option<[f64; 2]>,
    pub line_endpoints_before: Vec<[[f64; 2]; 2]>,
    pub rect_points_before: Vec<[f64; 2]>,
    pub measured_min_dist: Option<String>,
    pub measured_max_dist: Option<String>,
    pub saved_path: Option<std::path::PathBuf>,
    pub zero_circle_outcome: Option<(bool, bool)>,
}

thread_local! {
    pub(super) static SCALE_MEM: RefCell<ScaleTestMemory> =
        RefCell::new(ScaleTestMemory::default());
}

pub(super) fn open_scale_fixture(world: &mut ApplicationWorld, relative: &str) {
    open_scale_fixture_with_sketch(world, relative, "Sketch1");
}

pub(super) fn open_scale_fixture_with_sketch(
    world: &mut ApplicationWorld,
    relative: &str,
    sketch_name: &str,
) {
    let source = super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    SCALE_MEM.with(|slot| {
        *slot.borrow_mut() = ScaleTestMemory {
            saved_path: Some(dest.clone()),
            ..ScaleTestMemory::default()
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
            .find(|s| s.name() == sketch_name)
            .or_else(|| session.snapshot().sketches.sketches().first())
            .unwrap_or_else(|| panic!("expected {sketch_name} in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit {sketch_name} in {relative}: {err}"));
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:scale|dimension-expression)/[^`]+\.opd)` is open with (?:Sketch1|its sketch) being edited(?: in RIGHT view)?$"
)]
fn open_scale_fixture_step(world: &mut ApplicationWorld, relative: String) {
    open_scale_fixture(world, &relative);
}

#[given(
    regex = r#"^the native part "(fixtures/cad/scale/[^"]+\.opd)" is open with its sketch being edited$"#
)]
fn open_native_scale_part_step(world: &mut ApplicationWorld, relative: String) {
    open_scale_fixture(world, &relative);
}

pub(super) fn open_scale(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|run| run.text == "Scale") {
        let button = move_precise::collapsed_modify_button(world);
        world.click(button);
    }
    world.click_text("Scale");
    assert!(world.state().sketch_scale.is_some(), "Scale did not open");
}

pub(super) fn set_scale_checkbox(world: &mut ApplicationWorld, run_label: &str, desired: bool) {
    let run = world.run_in_window("Scale", run_label);
    if world.checked_run(run) != desired {
        world.click(diagnostics::pointer_pixels(run.center()));
    }
    let updated = world.run_in_window("Scale", run_label);
    assert_eq!(
        world.checked_run(updated),
        desired,
        "Scale checkbox {run_label} did not become {desired}"
    );
}

pub(super) fn ensure_scale_options(world: &mut ApplicationWorld, precise: bool, optimize: bool) {
    set_scale_checkbox(world, "PreciseInput", precise);
    set_scale_checkbox(world, "OptimizeforSingleSelection", optimize);
}

pub(super) fn click_scale_base_point(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Scale", "BasePoint").center();
    world.click(diagnostics::pointer_pixels(button));
    assert_eq!(
        world.state().sketch_scale.expect("Scale open").stage,
        GuiSketchScaleStage::BasePoint
    );
}

pub(super) fn set_scale_policies(
    world: &mut ApplicationWorld,
    dim: GuiSketchScaleDimPolicy,
    geom: GuiSketchScaleGeomPolicy,
) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::SetDimPolicy(dim));
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::SetGeomPolicy(geom));
    world.pump(Vec::new());
}

pub(super) fn restore_scale_prompt_and_done(world: &mut ApplicationWorld) {
    set_scale_policies(
        world,
        GuiSketchScaleDimPolicy::Prompt,
        GuiSketchScaleGeomPolicy::Prompt,
    );
    click_scale_done(world);
}

pub(super) fn set_scale_factor_text(world: &mut ApplicationWorld, text: &str) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::SelectRecentFactor(text.into()));
    world.pump(Vec::new());
}

pub(super) fn click_scale_apply(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Scale", "Apply").center();
    world.click(diagnostics::pointer_pixels(button));
    world.pump(Vec::new());
}

pub(super) fn click_scale_done(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Scale", "Done").center();
    world.click(diagnostics::pointer_pixels(button));
    world.pump(Vec::new());
    assert!(world.state().sketch_scale.is_none(), "Scale did not close");
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    world.escape();
}

pub(super) fn invoke_undo(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

pub(super) fn invoke_redo(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

pub(super) fn current_sketch(world: &mut ApplicationWorld) -> oblikovati_model::sketch::Sketch2D {
    world.edited_geometry()
}

pub(super) fn preview_sketch(
    world: &mut ApplicationWorld,
) -> Option<oblikovati_model::sketch::Sketch2D> {
    let preview = world.app().owner.sketch_preview()?;
    let oblikovati_viewport::ViewportSketchPreview::Resolved { geometry, .. } = preview else {
        return None;
    };
    Some(*geometry)
}

pub(super) fn circle_center_and_radius(
    sketch: &oblikovati_model::sketch::Sketch2D,
) -> Option<([f64; 2], f64)> {
    let circle = sketch.circles().first()?;
    let center = sketch.point(circle.center).ok()?.position;
    Some((center, circle.radius))
}

pub(super) fn ellipse_center_and_radii(
    sketch: &oblikovati_model::sketch::Sketch2D,
) -> Option<([f64; 2], [f64; 2])> {
    let ellipse = sketch.ellipses().first()?;
    let center = sketch.point(ellipse.center()).ok()?.position;
    Some((center, ellipse.radii()))
}

pub(super) fn all_line_endpoints(
    sketch: &oblikovati_model::sketch::Sketch2D,
) -> Vec<[[f64; 2]; 2]> {
    sketch
        .lines()
        .iter()
        .filter_map(|line| {
            let a = sketch.point(line.endpoints[0]).ok()?.position;
            let b = sketch.point(line.endpoints[1]).ok()?.position;
            Some([a, b])
        })
        .collect()
}

pub(super) fn line_length(seg: [[f64; 2]; 2]) -> f64 {
    ((seg[1][0] - seg[0][0]).powi(2) + (seg[1][1] - seg[0][1]).powi(2)).sqrt()
}

pub(super) fn click_sketch_point(world: &mut ApplicationWorld, point: [f64; 2]) {
    let pixel = world.sketch_pixel_of(point);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

pub(super) fn click_circle_curve(world: &mut ApplicationWorld) {
    let sketch = current_sketch(world);
    let (center, radius) = circle_center_and_radius(&sketch).expect("circle");
    click_sketch_point(world, [center[0] + radius, center[1]]);
}

pub(super) fn click_ellipse_curve(world: &mut ApplicationWorld) {
    let sketch = current_sketch(world);
    let ellipse = sketch.ellipses().first().expect("ellipse");
    let center = sketch
        .point(ellipse.center())
        .expect("ellipse center")
        .position;
    let [major, _] = ellipse.radii();
    let axis = ellipse.major_axis();
    click_sketch_point(
        world,
        [center[0] + axis[0] * major, center[1] + axis[1] * major],
    );
}

pub(super) fn click_line_quarter(world: &mut ApplicationWorld, seg: [[f64; 2]; 2]) {
    let pt = [
        seg[0][0] + (seg[1][0] - seg[0][0]) * 0.25,
        seg[0][1] + (seg[1][1] - seg[0][1]) * 0.25,
    ];
    click_sketch_point(world, pt);
}

pub(super) fn click_line_midpoint(world: &mut ApplicationWorld, seg: [[f64; 2]; 2]) {
    let mid = [(seg[0][0] + seg[1][0]) * 0.5, (seg[0][1] + seg[1][1]) * 0.5];
    click_sketch_point(world, mid);
}

pub(super) fn oblique_line(sketch: &oblikovati_model::sketch::Sketch2D) -> [[f64; 2]; 2] {
    all_line_endpoints(sketch)
        .into_iter()
        .find(|seg| (seg[1][0] - seg[0][0]).abs() > 1e-6 && (seg[1][1] - seg[0][1]).abs() > 1e-6)
        .or_else(|| all_line_endpoints(sketch).into_iter().next())
        .expect("oblique line")
}

pub(super) fn upper_horizontal_line(sketch: &oblikovati_model::sketch::Sketch2D) -> [[f64; 2]; 2] {
    let lines = all_line_endpoints(sketch);
    lines
        .iter()
        .copied()
        .filter(|seg| (seg[1][1] - seg[0][1]).abs() < 1e-3)
        .max_by(|a, b| a[0][1].total_cmp(&b[0][1]))
        .or_else(|| lines.into_iter().next())
        .expect("upper horizontal line")
}

pub(super) fn left_endpoint(seg: [[f64; 2]; 2]) -> [f64; 2] {
    if seg[0][0] <= seg[1][0] {
        seg[0]
    } else {
        seg[1]
    }
}

pub(super) fn lower_left_endpoint(seg: [[f64; 2]; 2]) -> [f64; 2] {
    if (seg[0][0] + seg[0][1]) <= (seg[1][0] + seg[1][1]) {
        seg[0]
    } else {
        seg[1]
    }
}

pub(super) fn assert_close(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: expected {expected} +/- {tol}, got {actual}"
    );
}
