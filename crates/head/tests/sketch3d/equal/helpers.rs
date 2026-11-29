// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Equal canonical BDD scenarios (`sketch3d/equal`).
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const SEP_LONG_A: [f64; 3] = [-5.0, -3.0, 0.0];
pub(super) const SEP_LONG_B: [f64; 3] = [-1.0, -3.0, 0.0];
pub(super) const SEP_SHORT_A: [f64; 3] = [1.0, -3.0, 0.0];
pub(super) const SEP_SHORT_B: [f64; 3] = [2.5, -3.0, 0.0];

pub(super) const CONN_DIAG_A: [f64; 3] = [-3.0, -2.0, 0.0];
pub(super) const CONN_SHARED: [f64; 3] = [0.0, 0.0, 0.0];
pub(super) const CONN_HORIZ_B: [f64; 3] = [2.0, 0.0, 0.0];

pub(super) const ARC_LARGE_START: [f64; 3] = [2.0, -1.0, 0.0];
pub(super) const ARC_LARGE_THROUGH: [f64; 3] = [3.0, 1.0, 0.0];
pub(super) const ARC_LARGE_END: [f64; 3] = [4.0, -1.0, 0.0];

pub(super) const ARC_SMALL_START: [f64; 3] = [5.0, -1.0, 0.0];
pub(super) const ARC_SMALL_THROUGH: [f64; 3] = [5.5, 0.0, 0.0];
pub(super) const ARC_SMALL_END: [f64; 3] = [6.0, -1.0, 0.0];

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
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

pub(super) fn frame_front_view(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.5, -1.0, 0.0];
    cam.eye = [0.5, -1.0, 20.0];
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

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    click_pixel(world, pixel);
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

pub(super) fn line_len(sketch: &SpatialSketch, index: usize) -> f64 {
    let (a, b) = sketch
        .line_endpoints(&sketch.lines()[index])
        .expect("line endpoints");
    dist3(a, b)
}

pub(super) fn click_command_search_and_type(world: &mut ApplicationWorld, text: &str) {
    let (pos, size) = diagnostics::window_geometry("##application-ribbon")
        .expect("expected ##application-ribbon geometry");
    let title_y = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Oblikovati"))
        .map(|run| run.center()[1])
        .unwrap_or(pos[1] + 14.0);
    let button = diagnostics::pointer_pixels([pos[0] + size[0] - 168.0, title_y]);
    click_pixel(world, button);
    let events: Vec<_> = text
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

pub(super) fn open_equal_from_search(world: &mut ApplicationWorld) {
    click_command_search_and_type(world, "Equal");
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Equal"))
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Equal in {:?}",
                world.frame.runs
            )
        })
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

pub(super) fn expect_equal_prompt(world: &mut ApplicationWorld, expected: &str) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some(expected));
    world.expect_text(expected);
}
