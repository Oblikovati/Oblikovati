// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Point canonical BDD scenarios (`sketch3d/point`).
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::{
    spatial_sketch::{SpatialSketch, SpatialSketchPoint},
    theme::Rgba,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const POINT_A: [f64; 3] = [-2.5, 1.0, 0.0];
pub(super) const POINT_B: [f64; 3] = [2.5, 1.0, 0.0];
pub(super) const LINE_A: [f64; 3] = [-3.0, -1.5, 0.0];
pub(super) const LINE_B: [f64; 3] = [2.0, -1.5, 0.0];
pub(super) const UPPER_A: [f64; 3] = [-2.5, 1.5, 0.0];
pub(super) const UPPER_B: [f64; 3] = [2.5, 1.5, 0.0];
pub(super) const LOWER_A: [f64; 3] = [-2.5, -1.5, 0.0];
pub(super) const LOWER_B: [f64; 3] = [2.5, -1.5, 0.0];

pub(super) fn open_blank_metric_part(world: &mut ApplicationWorld) {
    let source = scenario_root().join("fixtures/cad/blank-metric-part.opd");
    let path = world.scratch_folder().join("blank-metric-part.opd");
    std::fs::create_dir_all(path.parent().expect("scratch parent")).unwrap();
    std::fs::copy(&source, &path)
        .unwrap_or_else(|cause| panic!("copy {}: {cause}", source.display()));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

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
    cam.target = [0.0, 0.0, 0.0];
    cam.eye = [0.0, 0.0, 18.0];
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

pub(super) fn hover_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![motion]);
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    click_pixel(world, pixel);
}

pub(super) fn right_click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    right_click_pixel(world, pixel);
}

pub(super) fn right_click_empty_viewport(world: &mut ApplicationWorld) {
    let px = project_model_pixel(world, [4.5, 3.0, 0.0]);
    right_click_pixel(world, px);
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

pub(super) fn type_digits(world: &mut ApplicationWorld, text: &str) {
    for ch in text.chars() {
        let key = match ch {
            '0' => ViewportPhysicalKey::Alpha0,
            '1' => ViewportPhysicalKey::Alpha1,
            '2' => ViewportPhysicalKey::Alpha2,
            '3' => ViewportPhysicalKey::Alpha3,
            '4' => ViewportPhysicalKey::Alpha4,
            '5' => ViewportPhysicalKey::Alpha5,
            '6' => ViewportPhysicalKey::Alpha6,
            '7' => ViewportPhysicalKey::Alpha7,
            '8' => ViewportPhysicalKey::Alpha8,
            '9' => ViewportPhysicalKey::Alpha9,
            '.' => ViewportPhysicalKey::Period,
            '-' => ViewportPhysicalKey::Minus,
            other => panic!("unexpected numeric character {other:?}"),
        };
        press_key(world, key);
    }
}

pub(super) fn click_ribbon_button(world: &mut ApplicationWorld, label: &str) {
    let center = world.run_in_window("##application-ribbon", label).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

pub(super) fn click_popup_item(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::world::squeezed(label);
    let center = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| super::super::world::squeezed(&run.text) == squeezed)
        .unwrap_or_else(|| panic!("expected popup item {label:?}, saw {}", world.text()))
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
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

pub(super) fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

pub(super) fn is_blue(c: &Rgba) -> bool {
    c.b > 0.85 && c.r < 0.35
}

pub(super) fn marker_axes_near(
    world: &mut ApplicationWorld,
    pos: [f64; 3],
) -> Vec<oblikovati_viewport::ViewportDatumAxis> {
    world
        .app()
        .owner
        .datum_overlay_for_test()
        .axes
        .iter()
        .filter(|ax| {
            let mid = [
                (ax.endpoints[0][0] + ax.endpoints[1][0]) * 0.5,
                (ax.endpoints[0][1] + ax.endpoints[1][1]) * 0.5,
                (ax.endpoints[0][2] + ax.endpoints[1][2]) * 0.5,
            ];
            let len = dist3(ax.endpoints[0], ax.endpoints[1]);
            dist3(mid, pos) < 0.20 && len < 0.50
        })
        .cloned()
        .collect()
}

pub(super) fn triad_visible(world: &mut ApplicationWorld) -> bool {
    let overlay = world.app().owner.datum_overlay_for_test();
    let axes = &overlay.axes;
    let has_red = axes
        .iter()
        .any(|a| a.color.r > 0.85 && a.color.g < 0.35 && a.color.b < 0.35);
    let has_green = axes
        .iter()
        .any(|a| a.color.g > 0.75 && a.color.r < 0.35 && a.color.b < 0.35);
    let has_blue = axes
        .iter()
        .any(|a| a.color.b > 0.85 && a.color.r < 0.35 && a.color.g < 0.55);
    has_red && has_green && has_blue
}
