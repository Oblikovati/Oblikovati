// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Tangent canonical BDD scenarios (`sketch3d/tangent`).
use super::super::super::*;
use oblikovati_gui::GuiSpatialLineState;
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

// Control Vertex Spline and connected line coordinates in cm (10 mm = 1 cm).
pub(super) const SPLINE_CVS: [[f64; 3]; 3] = [[-5.0, 0.0, 0.0], [-4.0, 1.5, 0.5], [-3.0, 0.0, 0.0]];
pub(super) const LINE_FREE_END: [f64; 3] = [-1.0, -1.0, 0.5];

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

pub(super) fn frame_view(world: &mut ApplicationWorld, target: [f64; 3], eye: [f64; 3]) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = target;
    cam.eye = eye;
    cam.up = [0.0, 1.0, 0.0];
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

pub(super) fn click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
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

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    click_pixel(world, pixel);
}

pub(super) fn press_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    let modifiers = ViewportModifiers::default();
    let down = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: true,
        command: None,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: false,
        command: None,
        modifiers,
    });
    world.pump(vec![down, up]);
    world.pump(Vec::new());
}

pub(super) fn midpoint(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

pub(super) fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

pub(super) fn spline_midpoint(sketch: &SpatialSketch) -> [f64; 3] {
    let spline = &sketch.splines()[0];
    let positions = sketch
        .spline_control_positions(spline)
        .expect("spline positions");
    let pts = spline.sample_points(&positions, 32);
    pts[pts.len() / 2]
}

pub(super) fn spline_has_color(
    overlay: &crate::HeadDatumPlaneUpdate,
    sketch: &SpatialSketch,
    pred: impl Fn(&oblikovati_model::theme::Rgba) -> bool,
) -> bool {
    let spline = &sketch.splines()[0];
    let positions = sketch
        .spline_control_positions(spline)
        .expect("spline positions");
    let pts = spline.sample_points(&positions, 32);
    let sample_mid = pts[pts.len() / 2];
    overlay.axes.iter().any(|ax| {
        pred(&ax.color)
            && (dist3(ax.endpoints[0], sample_mid) < 0.25
                || dist3(ax.endpoints[1], sample_mid) < 0.25)
    })
}
