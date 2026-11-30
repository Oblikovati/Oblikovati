// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Perpendicular canonical BDD scenarios (`sketch3d/perpendicular`).
use super::super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

// FreeLines coordinates in cm (10 mm = 1 cm).
pub(super) const FREE_LINE_ONE_START: [f64; 3] = [-5.0, -2.0, 8.0];
pub(super) const FREE_LINE_ONE_END: [f64; 3] = [-2.0, -2.0, 8.0];
pub(super) const FREE_LINE_TWO_START: [f64; 3] = [2.0, -2.0, 8.0];
pub(super) const FREE_LINE_TWO_END: [f64; 3] = [4.0, 1.0, 9.0];

// PerpendicularPair coordinates in cm (10 mm = 1 cm).
pub(super) const PAIR_CORNER: [f64; 3] = [8.0, 4.0, 8.0];
pub(super) const PAIR_LINE_ONE_END: [f64; 3] = [11.0, 4.0, 8.0];
pub(super) const PAIR_LINE_TWO_END: [f64; 3] = [8.0, 7.0, 8.0];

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

pub(super) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn unit_dir(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    assert!(len > 1e-9, "expected non-degenerate line segment");
    [d[0] / len, d[1] / len, d[2] / len]
}

pub(super) type Segment3D = ([f64; 3], [f64; 3]);

pub(super) fn two_line_endpoints(sketch: &SpatialSketch) -> (Segment3D, Segment3D) {
    assert!(
        sketch.lines().len() >= 2,
        "expected at least 2 straight 3D segments"
    );
    let first = sketch
        .line_endpoints(&sketch.lines()[0])
        .expect("first line endpoints");
    let second = sketch
        .line_endpoints(&sketch.lines()[1])
        .expect("second line endpoints");
    (first, second)
}

pub(super) fn has_blue_segment(
    overlay: &crate::HeadDatumPlaneUpdate,
    a: [f64; 3],
    b: [f64; 3],
) -> bool {
    overlay.axes.iter().any(|axis| {
        axis.selected
            && axis.color.b > 0.8
            && axis.color.r < 0.35
            && ((dist3(axis.endpoints[0], a) < 1e-4 && dist3(axis.endpoints[1], b) < 1e-4)
                || (dist3(axis.endpoints[0], b) < 1e-4 && dist3(axis.endpoints[1], a) < 1e-4))
    })
}

pub(super) fn has_green_segment(
    overlay: &crate::HeadDatumPlaneUpdate,
    a: [f64; 3],
    b: [f64; 3],
) -> bool {
    overlay.axes.iter().any(|axis| {
        axis.selected
            && axis.color.g > 0.75
            && axis.color.r < 0.35
            && axis.color.b < 0.40
            && ((dist3(axis.endpoints[0], a) < 1e-4 && dist3(axis.endpoints[1], b) < 1e-4)
                || (dist3(axis.endpoints[0], b) < 1e-4 && dist3(axis.endpoints[1], a) < 1e-4))
    })
}
