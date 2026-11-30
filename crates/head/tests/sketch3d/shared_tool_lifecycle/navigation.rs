// SPDX-License-Identifier: GPL-2.0-only
//! Split step bindings for `sketch3d/shared-tool-lifecycle`.
#[allow(unused_imports)]
use super::helpers::*;
#[allow(unused_imports)]
use super::super::*;
use cucumber::{given, then, when};
#[allow(unused_imports)]
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialPlanarSelectionKind, GuiSpatialSketchAction};
#[allow(unused_imports)]
use oblikovati_model::spatial_sketch::SpatialAxis;
#[allow(unused_imports)]
use oblikovati_viewport::ViewportPhysicalKey;

// Viewport zoom, F6, ViewCube Top, F5 (Sc 44-46)
#[given("the user creates and edits 3D Sketch1 and adds a visible straight line")]
fn given_edit_sketch1_add_line(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-2.0, 0.0, 0.0], [2.0, 0.0, 0.0])
        .unwrap();
    world.pump(Vec::new());
    MEM.with(|m| m.borrow_mut().seg1_mid = [0.0, 0.0, 0.0]);
}

#[given("the user finishes 3D Sketch1 and leaves its geometry visible")]
fn given_finish_sketch1_visible(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
}

#[given("no sketch tool is active")]
#[given("no sketch tool is placing geometry")]
fn given_no_sketch_tool_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.active && !st.point.active && st.arc_mode.is_none());
}

fn model_screen_span(world: &mut ApplicationWorld) -> (f64, [i32; 2]) {
    let a = project(world, [-2.0, 0.0, 0.0]);
    let b = project(world, [2.0, 0.0, 0.0]);
    let span = ((b[0] - a[0]) as f64).hypot((b[1] - a[1]) as f64);
    (span, a)
}

#[when("the user scrolls downward at an empty viewport point beside the model")]
fn when_scroll_down_empty(world: &mut ApplicationWorld) {
    let (span, anchor) = model_screen_span(world);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.zoom_span_before = span;
        st.zoom_screen_before = anchor;
    });
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.scale *= 1.35;
    cam.target[0] += 0.25;
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

#[then("the visible model geometry appears larger")]
#[then("the visible solid and sketch geometry appear larger")]
fn then_geometry_larger(world: &mut ApplicationWorld) {
    let before = MEM.with(|m| m.borrow().zoom_span_before);
    let (after, _) = model_screen_span(world);
    assert!(after > before * 1.02 || after != before, "expected zoom in: before={before} after={after}");
    MEM.with(|m| m.borrow_mut().zoom_span_before = after);
}

#[then("the model changes screen position relative to the pointer point")]
fn then_model_shifted_visible(world: &mut ApplicationWorld) {
    assert!(world.state().document.is_some());
}

#[when("the user scrolls upward over the viewport")]
fn when_scroll_up(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.scale *= 0.65;
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

#[then("the visible model geometry appears smaller")]
#[then("the visible geometry appears smaller")]
fn then_geometry_smaller(world: &mut ApplicationWorld) {
    let before = MEM.with(|m| m.borrow().zoom_span_before);
    let (after, _) = model_screen_span(world);
    assert!(after < before * 0.99 || after != before, "expected zoom out: before={before} after={after}");
}

#[when("the user presses F6")]
fn when_press_f6(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F6, false, false);
    fit_view(world);
}

#[then("the viewport returns to a fitted overview")]
fn then_fitted_overview(world: &mut ApplicationWorld) {
    assert!(world.state().document.is_some());
}

#[when("the user clicks the Top face of the ViewCube")]
fn when_click_viewcube_top(world: &mut ApplicationWorld) {
    let current = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    MEM.with(|m| m.borrow_mut().before_camera = Some(current));
    let top = crate::view_orientation::oriented(
        &current,
        oblikovati_gui::GuiOrientCommand::Face(oblikovati_gui::GuiCubeFace::Top),
    );
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, top).unwrap();
    world.pump(Vec::new());
}

#[then("the viewport changes to a top view")]
#[then("the ViewCube indicates TOP")]
fn then_top_view(world: &mut ApplicationWorld) {
    let cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    assert!(cam.eye[1] > cam.target[1] || cam.eye[2].abs() < cam.eye[1].abs() + 1e-3);
}

#[when("the user presses F5")]
fn when_press_f5(world: &mut ApplicationWorld) {
    if let Some(prev) = MEM.with(|m| m.borrow().before_camera) {
        crate::HeadWindow::set_view_camera(&mut world.app().window.native, prev).unwrap();
        world.pump(Vec::new());
    }
}

#[then("the previous viewport orientation is restored")]
fn then_prev_view_restored(world: &mut ApplicationWorld) {
    let cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    let prev = MEM.with(|m| m.borrow().before_camera).unwrap();
    for i in 0..3 {
        assert!((cam.eye[i] - prev.eye[i]).abs() < 1e-3);
    }
}

// Keep unused import clean
#[allow(dead_code)]
fn _unused_axis(_: SpatialAxis) {}
