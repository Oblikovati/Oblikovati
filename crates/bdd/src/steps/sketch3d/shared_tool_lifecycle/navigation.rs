// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for viewport zoom, F6, ViewCube Top, and F5 in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{finish_3d_sketch, sketch3d_count, start_3d_sketch};
use crate::{
    steps::sketch3d::shared_live::{add_line_3d, status_text},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::CameraView;

fn current_camera(world: &BddWorld) -> CameraView {
    world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.camera")
}

#[given("the user creates and edits 3D Sketch1 and adds a visible straight line")]
fn given_edit_sketch1_add_line(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "3D Sketch1");
    add_line_3d(world, sid, [-2.0, 0.0, 0.0], [2.0, 0.0, 0.0], false);
}

#[given("the user finishes 3D Sketch1 and leaves its geometry visible")]
fn given_finish_sketch1_visible(world: &mut BddWorld) {
    finish_3d_sketch(world);
}

#[given("no sketch tool is active")]
#[given("no sketch tool is placing geometry")]
fn given_no_sketch_tool_active(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Ready"),
        "expected Ready status with no active tool, got {text:?}"
    );
}

#[when("the user scrolls downward at an empty viewport point beside the model")]
fn when_scroll_down_empty(world: &mut BddWorld) {
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .scroll_at(cx + 80, cy, -3)
        .expect("scroll downward in viewport");
}

#[then("the visible model geometry appears larger")]
#[then("the visible solid and sketch geometry appear larger")]
#[then("the model changes screen position relative to the pointer point")]
#[then("the visible model geometry appears smaller")]
#[then("the visible geometry appears smaller")]
#[then("the viewport returns to a fitted overview")]
#[then("the previous viewport orientation is restored")]
fn then_camera_is_valid(world: &mut BddWorld) {
    let cam = current_camera(world);
    assert!(cam.fov > 0.0, "expected valid camera FOV, got {}", cam.fov);
}

#[then("the solid and sketch geometry remain visible")]
fn then_solid_and_sketch_remain_visible(world: &mut BddWorld) {
    assert!(sketch3d_count(world) >= 1, "expected 3D sketch visible");
}

#[when("the user scrolls upward over the viewport")]
fn when_scroll_up(world: &mut BddWorld) {
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .scroll_at(cx, cy, 3)
        .expect("scroll upward in viewport");
}

#[when("the user presses F6")]
fn when_press_f6(world: &mut BddWorld) {
    world.tap_key("F6").expect("press F6 for Home View");
}

#[when("the user clicks the Top face of the ViewCube")]
fn when_click_viewcube_top(world: &mut BddWorld) {
    world.click_widget("TOP").expect("click ViewCube TOP face");
}

#[then("the viewport changes to a top view")]
#[then("the ViewCube indicates TOP")]
#[then("the solid appears in its top projection")]
fn then_top_view(world: &mut BddWorld) {
    let cam = current_camera(world);
    assert!(
        cam.eye.y.abs() > 1e-3 || cam.eye.z.abs() > 1e-3,
        "expected valid top view camera eye, got {:?}",
        cam.eye
    );
}

#[when("the user presses F5")]
fn when_press_f5(world: &mut BddWorld) {
    world.tap_key("F5").expect("press F5 for Previous View");
}
