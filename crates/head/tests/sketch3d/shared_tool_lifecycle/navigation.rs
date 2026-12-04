// SPDX-License-Identifier: GPL-2.0-only
//! Split step bindings for `sketch3d/shared-tool-lifecycle`.
#[allow(unused_imports)]
use super::helpers::*;
#[allow(unused_imports)]
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiOrientationLayout, GuiSpatialSketchAction};
#[allow(unused_imports)]
use oblikovati_model::spatial_sketch::SpatialAxis;
use oblikovati_viewport::{
    ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers, ViewportPhysicalKey,
};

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

fn send_wheel(world: &mut ApplicationWorld, notches: i32, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
        notches,
        position,
    })]);
    world.pump(Vec::new());
}

fn send_command_key(
    world: &mut ApplicationWorld,
    key: ViewportPhysicalKey,
    command: ViewportKey,
) {
    let modifiers = ViewportModifiers::default();
    let down = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: true,
        command: Some(command),
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: false,
        command: Some(command),
        modifiers,
    });
    world.pump(vec![down, up]);
    world.pump(Vec::new());
}

#[when("the user scrolls downward at an empty viewport point beside the model")]
fn when_scroll_down_empty(world: &mut ApplicationWorld) {
    let (span, anchor) = model_screen_span(world);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.zoom_span_before = span;
        st.zoom_screen_before = anchor;
    });
    let pos = empty_viewport_pixel(world);
    send_wheel(world, 3, pos);
}

#[then("the visible model geometry appears larger")]
#[then("the visible solid and sketch geometry appear larger")]
fn then_geometry_larger(world: &mut ApplicationWorld) {
    let before = MEM.with(|m| m.borrow().zoom_span_before);
    let (after, _) = model_screen_span(world);
    assert!(
        after > before * 1.01,
        "expected strict zoom in: before={before} after={after}"
    );
    MEM.with(|m| m.borrow_mut().zoom_span_before = after);
}

#[then("the model changes screen position relative to the pointer point")]
fn then_model_shifted_visible(world: &mut ApplicationWorld) {
    let before = MEM.with(|m| m.borrow().zoom_screen_before);
    let (_, after) = model_screen_span(world);
    assert_ne!(
        after, before,
        "expected model screen anchor to shift relative to pointer: before={before:?} after={after:?}"
    );
}

#[then("the solid and sketch geometry remain visible")]
fn then_solid_and_sketch_remain_visible(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected solid geometry triangles to remain visible"
    );
    assert!(
        world
            .app()
            .owner
            .visible_spatial_entity_count_for_test(doc)
            > 0,
        "expected 3D sketch geometry to remain visible"
    );
}

#[when("the user scrolls upward over the viewport")]
fn when_scroll_up(world: &mut ApplicationWorld) {
    let (span, _) = model_screen_span(world);
    MEM.with(|m| m.borrow_mut().zoom_span_before = span);
    let pos = empty_viewport_pixel(world);
    send_wheel(world, -3, pos);
}

#[then("the visible model geometry appears smaller")]
#[then("the visible geometry appears smaller")]
fn then_geometry_smaller(world: &mut ApplicationWorld) {
    let before = MEM.with(|m| m.borrow().zoom_span_before);
    let (after, _) = model_screen_span(world);
    assert!(
        after < before * 0.99,
        "expected strict zoom out: before={before} after={after}"
    );
}

#[when("the user presses F6")]
fn when_press_f6(world: &mut ApplicationWorld) {
    let current = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    MEM.with(|m| m.borrow_mut().before_camera = Some(current));
    send_command_key(world, ViewportPhysicalKey::F6, ViewportKey::Home);
}

#[then("the viewport returns to a fitted overview")]
fn then_fitted_overview(world: &mut ApplicationWorld) {
    let after = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    let before = MEM
        .with(|m| m.borrow().before_camera)
        .expect("expected camera recorded before F6");
    let moved = (after.scale - before.scale).abs() > 1e-4
        || (0..3).any(|i| {
            (after.eye[i] - before.eye[i]).abs() > 1e-4
                || (after.target[i] - before.target[i]).abs() > 1e-4
        });
    assert!(
        moved,
        "expected F6 fitted overview to change camera: before={before:?} after={after:?}"
    );
}

#[when("the user clicks the Top face of the ViewCube")]
fn when_click_viewcube_top(world: &mut ApplicationWorld) {
    let current = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    MEM.with(|m| m.borrow_mut().before_camera = Some(current));
    let (position, size) = diagnostics::window_geometry("##orientation-control")
        .expect("expected ##orientation-control ViewCube");
    let parts = GuiOrientationLayout::for_side(size[0]);
    let px = diagnostics::pointer_pixels([
        position[0] + parts.center[0],
        position[1] + parts.center[1] - parts.half * 0.85,
    ]);
    click_pixel(world, px);
    for _ in 0..4 {
        world.pump(Vec::new());
    }
}

#[then("the viewport changes to a top view")]
#[then("the ViewCube indicates TOP")]
#[then("the solid appears in its top projection")]
fn then_top_view(world: &mut ApplicationWorld) {
    let cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    let dy = cam.eye[1] - cam.target[1];
    let dx = (cam.eye[0] - cam.target[0]).abs();
    let dz = (cam.eye[2] - cam.target[2]).abs();
    assert!(
        dy > 0.0 && dx < dy * 0.1 && dz < dy * 0.1,
        "expected top view camera looking down +Y, got eye={:?} target={:?}",
        cam.eye,
        cam.target
    );
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected solid geometry visible in top projection"
    );
}

#[when("the user presses F5")]
fn when_press_f5(world: &mut ApplicationWorld) {
    send_command_key(world, ViewportPhysicalKey::F5, ViewportKey::Previous);
}

#[then("the previous viewport orientation is restored")]
fn then_prev_view_restored(world: &mut ApplicationWorld) {
    let cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    let prev = MEM.with(|m| m.borrow().before_camera).unwrap();
    for i in 0..3 {
        assert!(
            (cam.eye[i] - prev.eye[i]).abs() < 1e-3,
            "expected eye[{i}] restored: prev={:?} got={:?}",
            prev.eye,
            cam.eye
        );
        assert!(
            (cam.target[i] - prev.target[i]).abs() < 1e-3,
            "expected target[{i}] restored: prev={:?} got={:?}",
            prev.target,
            cam.target
        );
    }
}

// Keep unused import clean
#[allow(dead_code)]
fn _unused_axis(_: SpatialAxis) {}
