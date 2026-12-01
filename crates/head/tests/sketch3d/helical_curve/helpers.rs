// SPDX-License-Identifier: GPL-2.0-only
//! Wayland-safe input, projection, overlay, and geometry helpers for 3D Sketch Helical Curve BDD.
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::{SpatialSketch, SpatialSketchHelix};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) const HELIX_WINDOW: &str = "Helical Curve";

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

pub(super) fn spatial_state(world: &mut ApplicationWorld) -> GuiSpatialLineState {
    world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch state")
}

pub(super) fn active_spatial_sketch(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

pub(super) fn dispatch_spatial(world: &mut ApplicationWorld, action: GuiSpatialSketchAction) {
    world.app().owner.dispatch_spatial_action_for_test(action);
    world.pump(Vec::new());
}

pub(super) fn first_helix(world: &mut ApplicationWorld) -> (SpatialSketch, SpatialSketchHelix) {
    let sketch = active_spatial_sketch(world);
    let helix = sketch
        .helices()
        .first()
        .copied()
        .expect("expected an accepted 3D Helical Curve");
    (sketch, helix)
}

pub(super) fn wayland_click(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

pub(super) fn wayland_double_click(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

pub(super) fn wayland_right_click(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

pub(super) fn project_model_pixel(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"))
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    wayland_click(world, pixel);
}

pub(super) fn right_click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    wayland_right_click(world, pixel);
}

pub(super) fn click_ribbon_helical_curve(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let btn = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("HelicalCurve") || run.text.contains("Helical Curve"))
        .map(|run| diagnostics::pointer_pixels(run.center()))
        .expect("expected Helical Curve button in 3D Sketch ribbon Draw panel");
    wayland_click(world, btn);
    world.pump(Vec::new());
}

pub(super) fn pick_default_axis_and_start(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    for pt in [[0.0, 0.0, 0.0], [0.0, 0.0, 2.0], [1.0, 0.0, 0.0]] {
        world.app().owner.pick_helical_curve_point_for_test(doc, pt);
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
}

pub(super) fn accept_active_helix(world: &mut ApplicationWorld) {
    let ok = diagnostics::pointer_pixels(world.run_in_window(HELIX_WINDOW, "OK").center());
    wayland_click(world, ok);
    world.pump(Vec::new());
}

pub(super) fn helix_interior_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (_, helix) = first_helix(world);
    helix
        .point_at(helix.revolutions * 0.25)
        .expect("expected helix interior point")
}

pub(super) fn helix_axis_interior_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (_, helix) = first_helix(world);
    [
        helix.axis_start[0] + (helix.axis_end[0] - helix.axis_start[0]) * 0.5,
        helix.axis_start[1] + (helix.axis_end[1] - helix.axis_start[1]) * 0.5,
        helix.axis_start[2] + (helix.axis_end[2] - helix.axis_start[2]) * 0.5,
    ]
}

pub(super) fn helix_start_endpoint(world: &mut ApplicationWorld) -> [f64; 3] {
    let (_, helix) = first_helix(world);
    helix.endpoint(false).expect("expected helix endpoint").0
}

pub(super) fn find_helix_axis_crossing_pixel(world: &mut ApplicationWorld) -> ([i32; 2], [f64; 3]) {
    let (_, helix) = first_helix(world);
    let mut best_dist = f64::INFINITY;
    let mut best_px = [0, 0];
    let mut best_pt = helix_axis_interior_point(world);
    for hi in 2..30 {
        let turn = helix.revolutions * (hi as f64 / 32.0);
        let Ok(hp) = helix.point_at(turn) else {
            continue;
        };
        let hpx = project_model_pixel(world, hp);
        for ai in 2..18 {
            let t = ai as f64 / 20.0;
            let ap = [
                helix.axis_start[0] + (helix.axis_end[0] - helix.axis_start[0]) * t,
                helix.axis_start[1] + (helix.axis_end[1] - helix.axis_start[1]) * t,
                helix.axis_start[2] + (helix.axis_end[2] - helix.axis_start[2]) * t,
            ];
            let apx = project_model_pixel(world, ap);
            let d = (((hpx[0] - apx[0]) as f64).powi(2) + ((hpx[1] - apx[1]) as f64).powi(2)).sqrt();
            if d < best_dist {
                best_dist = d;
                best_px = [(hpx[0] + apx[0]) / 2, (hpx[1] + apx[1]) / 2];
                best_pt = ap;
            }
        }
    }
    (best_px, best_pt)
}

pub(super) fn is_blue(color: &oblikovati_model::theme::Rgba) -> bool {
    color.b > 0.8 && color.r < 0.4
}

pub(super) fn is_purple(color: &oblikovati_model::theme::Rgba) -> bool {
    color.r > 0.55 && color.b > 0.8 && color.g < 0.6
}

pub(super) fn is_green(color: &oblikovati_model::theme::Rgba) -> bool {
    color.g > 0.7 && color.r < 0.35 && color.b < 0.45
}

pub(super) fn is_axis_gray(color: &oblikovati_model::theme::Rgba) -> bool {
    (color.r - 0.56).abs() < 0.1 && (color.g - 0.60).abs() < 0.1 && (color.b - 0.68).abs() < 0.1
}

pub(super) fn window_runs(world: &ApplicationWorld, title: &str) -> Vec<diagnostics::RenderedRun> {
    let Some((position, size)) = diagnostics::window_geometry(title) else {
        return Vec::new();
    };
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let center = run.center();
            (0..2).all(|axis| {
                center[axis] >= position[axis] && center[axis] <= position[axis] + size[axis]
            })
        })
        .cloned()
        .collect()
}

pub(super) fn compact(text: &str) -> String {
    text.replace(' ', "")
}

pub(super) fn find_run_in_window(
    world: &ApplicationWorld,
    title: &str,
    label: &str,
) -> diagnostics::RenderedRun {
    let needle = compact(label);
    let runs = window_runs(world, title);
    runs.into_iter()
        .find(|r| r.text == needle)
        .unwrap_or_else(|| {
            let shown: Vec<String> = window_runs(world, title)
                .into_iter()
                .map(|r| r.text)
                .collect();
            panic!("expected {label:?} ({needle:?}) in {title:?}, got {shown:?}")
        })
}

pub(super) fn input_value_next_to(world: &ApplicationWorld, label: &str) -> String {
    let needle = compact(label);
    let runs = window_runs(world, HELIX_WINDOW);
    let idx = runs
        .iter()
        .position(|r| r.text == needle)
        .unwrap_or_else(|| panic!("expected label {label:?} in {HELIX_WINDOW}, runs: {runs:?}"));
    runs.get(idx + 1)
        .map(|r| r.text.clone())
        .unwrap_or_default()
}

pub(super) fn input_enabled_next_to(world: &ApplicationWorld, label: &str) -> bool {
    let needle = compact(label);
    let runs = window_runs(world, HELIX_WINDOW);
    let idx = runs
        .iter()
        .position(|r| r.text == needle)
        .unwrap_or_else(|| panic!("expected label {label:?} in {HELIX_WINDOW}, runs: {runs:?}"));
    runs.get(idx + 1).is_some_and(|r| r.alpha == u8::MAX)
}
