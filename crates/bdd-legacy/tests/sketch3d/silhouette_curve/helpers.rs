// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Silhouette Curve canonical BDD scenarios (`sketch3d/silhouette-curve`).
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) const DIALOG_TITLE: &str = "Create Silhouette Curve";
pub(super) const ERROR_TITLE: &str = "Silhouette Curve Update Error";
/// Point on the front (`-Y`) face of the 60x40x10 mm `solid-part1.opd` box (in cm).
pub(super) const FRONT_FACE_PT_CM: [f64; 3] = [0.0, -2.0, 0.5];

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

pub(super) fn hover_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    })]);
    world.pump(Vec::new());
}

pub(super) fn frame_solid_isometric(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.0, 0.0, 0.5];
    cam.eye = [5.0, -8.0, 5.5];
    cam.up = [0.0, 0.0, 1.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"));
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

pub(super) fn hover_ribbon_silhouette_curve(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let run = world
        .run_in_window("##application-ribbon", "SilhouetteCurve")
        .clone();
    hover_pixel(world, diagnostics::pointer_pixels(run.center()));
}

pub(super) fn click_ribbon_silhouette_curve(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let run = world
        .run_in_window("##application-ribbon", "SilhouetteCurve")
        .clone();
    wayland_click(world, diagnostics::pointer_pixels(run.center()));
}

pub(super) fn click_dialog_control(world: &mut ApplicationWorld, needle: &str) {
    world.pump(Vec::new());
    let run = world.run_in_window(DIALOG_TITLE, needle).clone();
    wayland_click(world, diagnostics::pointer_pixels(run.center()));
}

pub(super) fn click_origin_axis_in_browser(world: &mut ApplicationWorld, squeezed_row: &str) {
    let text = super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains(squeezed_row) {
        let center = world.run_in_window("Model", "Origin").center();
        wayland_click(world, diagnostics::pointer_pixels(center));
        let text = super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains(squeezed_row) {
            let center = world.run_in_window("Model", "Origin").center();
            world.double_click(diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let row = world.run_in_window("Model", squeezed_row).center();
    wayland_click(world, diagnostics::pointer_pixels(row));
}

pub(super) fn button_enabled(world: &mut ApplicationWorld, window: &str, label: &str) -> bool {
    world.run_in_window(window, label).alpha == u8::MAX
}
