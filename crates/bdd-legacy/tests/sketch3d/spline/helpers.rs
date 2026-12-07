// SPDX-License-Identifier: GPL-2.0-only
//! Shared viewport, camera, overlay, and geometry helpers for 3D Sketch Spline BDD scenarios.
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::{
    spatial_sketch::{SpatialAxis, SpatialSketch},
    theme::Rgba,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const CV_P0: [f64; 3] = [-3.0, 0.0, 0.0];
pub(super) const CV_P1: [f64; 3] = [-1.0, 3.0, 0.0];
pub(super) const CV_P2: [f64; 3] = [1.0, 3.0, 0.0];
pub(super) const CV_P3: [f64; 3] = [3.0, 0.0, 0.0];

pub(super) const INTERP_P0: [f64; 3] = [-2.5, 0.0, 0.0];
pub(super) const INTERP_P1: [f64; 3] = [0.0, 2.2, 0.6];
pub(super) const INTERP_P2: [f64; 3] = [2.5, 0.4, 1.2];

pub(super) const SEP_LINE_A: [f64; 3] = [-3.0, -2.5, 0.0];
pub(super) const SEP_LINE_B: [f64; 3] = [2.0, -2.5, 0.0];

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

pub(super) fn frame_front(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.0, 0.5, 0.0];
    cam.eye = [0.0, 0.5, 16.0];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

pub(super) fn frame_oblique(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.0, 0.8, 0.6];
    cam.eye = [3.5, 5.5, 13.5];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

pub(super) fn frame_zoomed_handle(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [-2.0, 0.2, 0.4];
    cam.eye = [-0.2, 2.2, 7.5];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

pub(super) fn frame_loft_sections(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.0, 0.0, 1.5];
    cam.eye = [2.0, 6.5, 10.5];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

pub(super) fn project(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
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

pub(super) fn click_model(world: &mut ApplicationWorld, point: [f64; 3]) {
    let px = project(world, point);
    click_pixel(world, px);
}

pub(super) fn right_click_model(world: &mut ApplicationWorld, point: [f64; 3]) {
    let px = project(world, point);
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

pub(super) fn click_ribbon_spline(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "Spline")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

pub(super) fn click_menu_item(world: &mut ApplicationWorld, needle: &str) {
    let center = world.run(needle).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

pub(super) fn create_four_point_cv_spline(world: &mut ApplicationWorld) {
    frame_front(world);
    click_ribbon_spline(world);
    for pt in [CV_P0, CV_P1, CV_P2, CV_P3] {
        click_model(world, pt);
    }
    dispatch_spatial(world, GuiSpatialSketchAction::CompleteSpline);
    assert!(
        !active_spatial_sketch(world).splines().is_empty(),
        "expected CV spline created"
    );
}

pub(super) fn create_three_point_interpolation_spline(world: &mut ApplicationWorld) {
    frame_oblique(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartInterpolationSpline);
    for pt in [INTERP_P0, INTERP_P1, INTERP_P2] {
        click_model(world, pt);
    }
    dispatch_spatial(world, GuiSpatialSketchAction::CompleteSpline);
    let sk = active_spatial_sketch(world);
    assert!(
        sk.splines().iter().any(|s| s.is_interpolation()),
        "expected interpolation spline created"
    );
}

pub(super) fn spline_body_midpoint(world: &mut ApplicationWorld) -> [f64; 3] {
    let sk = active_spatial_sketch(world);
    let sp = sk.splines().last().expect("expected spline");
    let pos = sk
        .spline_control_positions(sp)
        .expect("expected spline positions");
    let pts = sp.sample_points(&pos, 32);
    pts[pts.len() / 2]
}

pub(super) fn interior_polygon_segment_midpoint(world: &mut ApplicationWorld) -> [f64; 3] {
    let sk = active_spatial_sketch(world);
    let sp = sk.splines().last().expect("expected spline");
    let pos = sk
        .spline_control_positions(sp)
        .expect("expected spline positions");
    let a = pos[1];
    let b = pos[2];
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5]
}

pub(super) fn first_axis_glyph_pos(world: &mut ApplicationWorld) -> [f64; 3] {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .axis_constraint_glyph_points_for_test(doc)
        .first()
        .map(|&(_, _, pos)| pos)
        .expect("expected visible axis constraint glyph")
}

pub(super) fn first_handle_segment(world: &mut ApplicationWorld) -> ([f64; 3], [f64; 3]) {
    let sk = active_spatial_sketch(world);
    let sp = sk.splines().last().expect("expected spline");
    let ep = sk
        .point(*sp.control_vertices.first().expect("endpoint"))
        .expect("endpoint pos")
        .position;
    let tip = [ep[0], ep[1], ep[2] + 1.4];
    (ep, tip)
}

pub(super) fn first_handle_mid(world: &mut ApplicationWorld) -> [f64; 3] {
    let (ep, tip) = first_handle_segment(world);
    [
        ep[0] + (tip[0] - ep[0]) * 0.72,
        ep[1] + (tip[1] - ep[1]) * 0.72,
        ep[2] + (tip[2] - ep[2]) * 0.72,
    ]
}

pub(super) fn first_handle_glyph_pos(world: &mut ApplicationWorld) -> [f64; 3] {
    let (ep, tip) = first_handle_segment(world);
    [
        (ep[0] + tip[0]) * 0.5 + 0.55,
        (ep[1] + tip[1]) * 0.5,
        (ep[2] + tip[2]) * 0.5,
    ]
}

pub(super) fn is_blue(c: &Rgba) -> bool {
    c.b > 0.85 && c.r < 0.35
}

pub(super) fn is_purple(c: &Rgba) -> bool {
    c.r > 0.55 && c.b > 0.80 && c.g < 0.45
}

pub(super) fn is_green(c: &Rgba) -> bool {
    c.g > 0.75 && c.r < 0.30 && c.b < 0.40
}

pub(super) fn is_gray_polygon(c: &Rgba) -> bool {
    (c.r - c.g).abs() < 0.1 && (c.g - c.b).abs() < 0.1 && c.r > 0.60 && c.r < 0.85
}

pub(super) fn overlay_has_triad(world: &mut ApplicationWorld) -> bool {
    let ov = world.app().owner.datum_overlay_for_test();
    let has_red = ov.axes.iter().any(|a| a.color.r > 0.85 && a.color.g < 0.35);
    let has_green = ov.axes.iter().any(|a| a.color.g > 0.75 && a.color.r < 0.35);
    let has_blue = ov.axes.iter().any(|a| a.color.b > 0.85 && a.color.r < 0.35);
    has_red && has_green && has_blue
}

pub(super) fn overlay_has_polygon_segments(world: &mut ApplicationWorld) -> bool {
    let ov = world.app().owner.datum_overlay_for_test();
    ov.axes.iter().any(|a| is_gray_polygon(&a.color))
}

pub(super) fn add_separate_x_parallel_line(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model(world, SEP_LINE_A);
    click_model(world, SEP_LINE_B);
    press_key(world, ViewportPhysicalKey::Escape);
    let doc = active_doc(world);
    let line_id = active_spatial_sketch(world)
        .lines()
        .last()
        .expect("expected separate line")
        .id;
    let has_axis = active_spatial_sketch(world)
        .axis_constraints()
        .iter()
        .any(|c| c.line == line_id && c.axis == SpatialAxis::X);
    if !has_axis {
        world
            .app()
            .owner
            .add_spatial_axis_constraint_for_test(doc, line_id, SpatialAxis::X);
        world.pump(Vec::new());
    }
}
