// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Project to Surface canonical BDD scenarios (`sketch3d/project-to-surface`).
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) const DIALOG_TITLE: &str = "Project Curve to Surface";
pub(super) const SOURCE_START_CM: [f64; 3] = [-3.0, -1.8, 3.0];
pub(super) const SOURCE_END_CM: [f64; 3] = [-1.0, -0.8, 3.0];
pub(super) const SOURCE_MID_CM: [f64; 3] = [-2.0, -1.3, 3.0];
pub(super) const TOP_FACE_PICK_CM: [f64; 3] = [-2.0, -1.25, 2.0];

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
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
    let away = [pixel[0] + 24, pixel[1] + 24];
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: away,
        modifiers,
    })]);
    world.double_click(pixel);
    world.pump(Vec::new());
}

pub(super) fn frame_top_face_and_source_line(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [-2.0, -1.25, 2.2];
    cam.eye = [4.0, -7.25, 7.8];
    cam.up = [0.0, 0.0, 1.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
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

pub(super) fn click_dialog_control(world: &mut ApplicationWorld, label: &str) {
    world.pump(Vec::new());
    let run = world.run_in_window(DIALOG_TITLE, label).clone();
    wayland_click(world, diagnostics::pointer_pixels(run.center()));
}

pub(super) fn click_ribbon_project_to_surface(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let run = world
        .run_in_window("##application-ribbon", "ProjecttoSurface")
        .clone();
    wayland_click(world, diagnostics::pointer_pixels(run.center()));
}

pub(super) fn click_z_axis_in_browser(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    if !world.shows("Z Axis") {
        world.press_disclosure("Origin");
        world.pump(Vec::new());
    }
    let center = world.run_in_window("Model", "ZAxis").center();
    wayland_click(world, diagnostics::pointer_pixels(center));
}
