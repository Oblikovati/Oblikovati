// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Fix canonical BDD scenarios (`sketch3d/fix`).
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::{
    spatial_sketch::{SpatialSketch, SpatialSketchPoint},
    theme::Rgba,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const FREE_POINT: [f64; 3] = [-4.0, 1.5, 0.0];
pub(super) const LINE_START: [f64; 3] = [-2.0, -1.5, 0.0];
pub(super) const LINE_END: [f64; 3] = [1.5, -1.5, 0.0];
pub(super) const ARC_START: [f64; 3] = [3.0, -1.0, 0.0];
pub(super) const ARC_THROUGH: [f64; 3] = [4.0, 1.0, 0.0];
pub(super) const ARC_END: [f64; 3] = [5.0, -1.0, 0.0];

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

pub(super) fn frame_front_view(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.5, 0.0, 0.0];
    cam.eye = [0.5, 0.0, 18.0];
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

pub(super) fn right_click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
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

pub(super) fn drag_model_point(world: &mut ApplicationWorld, from: [f64; 3], to: [f64; 3]) {
    let start = project_model_pixel(world, from);
    let end = project_model_pixel(world, to);
    let mid = [(start[0] + end[0]) / 2, (start[1] + end[1]) / 2];
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: start,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: start,
            modifiers,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: mid,
        modifiers,
    })]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: end,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: end,
            modifiers,
        }),
    ]);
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

pub(super) fn free_points(sketch: &SpatialSketch) -> Vec<SpatialSketchPoint> {
    sketch
        .points()
        .iter()
        .copied()
        .filter(|pt| {
            let on_line = sketch
                .lines()
                .iter()
                .any(|l| l.endpoints[0] == pt.id || l.endpoints[1] == pt.id);
            let on_arc = sketch
                .arcs()
                .iter()
                .any(|a| a.center == pt.id || a.start == pt.id || a.end == pt.id);
            let on_spline = sketch
                .splines()
                .iter()
                .any(|s| s.control_vertices.contains(&pt.id));
            !on_line && !on_arc && !on_spline
        })
        .collect()
}

pub(super) fn first_line_midpoint(sketch: &SpatialSketch) -> [f64; 3] {
    let line = sketch.lines().first().expect("expected straight segment");
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

pub(super) fn first_arc_midpoint(sketch: &SpatialSketch) -> [f64; 3] {
    let arc = sketch.arcs().first().expect("expected free arc");
    let (center, start, _) = sketch.arc_points(arc).expect("arc points");
    let pts = arc.sample_points(center, start, 24);
    pts[pts.len() / 2]
}

pub(super) fn is_white(c: &Rgba) -> bool {
    c.r > 0.90 && c.g > 0.90 && c.b > 0.90
}

pub(super) fn is_blue(c: &Rgba) -> bool {
    c.b > 0.85 && c.r < 0.35
}

pub(super) fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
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
