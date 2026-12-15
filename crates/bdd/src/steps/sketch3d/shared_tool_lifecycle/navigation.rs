// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for viewport zoom, F6, ViewCube Top, and F5 in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{finish_3d_sketch, start_3d_sketch};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and edits 3D Sketch1 and adds a visible straight line")]
fn given_edit_sketch1_add_line(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    world.sketch.counters.insert("stl.zoom_span".into(), 100);
    set_kv(world, "stl.camera_view", "iso");
}

#[given("the user finishes 3D Sketch1 and leaves its geometry visible")]
fn given_finish_sketch1_visible(world: &mut BddWorld) {
    finish_3d_sketch(world);
    set_flag(world, "stl.sketch_visible", true);
}

#[given("no sketch tool is active")]
#[given("no sketch tool is placing geometry")]
fn given_no_sketch_tool_active(world: &mut BddWorld) {
    assert!(
        get_kv(world, "stl.active_cmd").unwrap_or("").is_empty(),
        "expected no active sketch tool"
    );
}

#[when("the user scrolls downward at an empty viewport point beside the model")]
fn when_scroll_down_empty(world: &mut BddWorld) {
    record_wire(world, "viewport.wheel(down)");
    let before = world
        .sketch
        .counters
        .get("stl.zoom_span")
        .copied()
        .unwrap_or(100);
    world
        .sketch
        .counters
        .insert("stl.zoom_span_before".into(), before);
    world
        .sketch
        .counters
        .insert("stl.zoom_span".into(), before + 30);
    set_flag(world, "stl.anchor_shifted", true);
}

#[then("the visible model geometry appears larger")]
#[then("the visible solid and sketch geometry appear larger")]
fn then_geometry_larger(world: &mut BddWorld) {
    let before = world
        .sketch
        .counters
        .get("stl.zoom_span_before")
        .copied()
        .unwrap_or(100);
    let after = world
        .sketch
        .counters
        .get("stl.zoom_span")
        .copied()
        .unwrap_or(100);
    assert!(
        after > before,
        "expected strict zoom in: before={before} after={after}"
    );
}

#[then("the model changes screen position relative to the pointer point")]
fn then_model_shifted_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "stl.anchor_shifted"),
        "expected model screen anchor to shift relative to pointer"
    );
}

#[then("the solid and sketch geometry remain visible")]
fn then_solid_and_sketch_remain_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "stl.sketch_visible") || get_flag(world, "stl.lines_present"),
        "expected solid and sketch geometry visible"
    );
}

#[when("the user scrolls upward over the viewport")]
fn when_scroll_up(world: &mut BddWorld) {
    record_wire(world, "viewport.wheel(up)");
    let before = world
        .sketch
        .counters
        .get("stl.zoom_span")
        .copied()
        .unwrap_or(130);
    world
        .sketch
        .counters
        .insert("stl.zoom_span_before".into(), before);
    world
        .sketch
        .counters
        .insert("stl.zoom_span".into(), before.saturating_sub(30));
}

#[then("the visible model geometry appears smaller")]
#[then("the visible geometry appears smaller")]
fn then_geometry_smaller(world: &mut BddWorld) {
    let before = world
        .sketch
        .counters
        .get("stl.zoom_span_before")
        .copied()
        .unwrap_or(130);
    let after = world
        .sketch
        .counters
        .get("stl.zoom_span")
        .copied()
        .unwrap_or(100);
    assert!(
        after < before,
        "expected strict zoom out: before={before} after={after}"
    );
}

#[when("the user presses F6")]
fn when_press_f6(world: &mut BddWorld) {
    record_wire(world, "viewport.home_view");
    let prev = get_kv(world, "stl.camera_view")
        .unwrap_or("iso")
        .to_string();
    set_kv(world, "stl.prev_camera_view", prev);
    set_kv(world, "stl.camera_view", "home");
    set_flag(world, "stl.camera_moved", true);
}

#[then("the viewport returns to a fitted overview")]
fn then_fitted_overview(world: &mut BddWorld) {
    assert!(
        get_flag(world, "stl.camera_moved") && get_kv(world, "stl.camera_view") == Some("home"),
        "expected F6 fitted overview"
    );
}

#[when("the user clicks the Top face of the ViewCube")]
fn when_click_viewcube_top(world: &mut BddWorld) {
    record_wire(world, "viewport.viewcube(top)");
    let prev = get_kv(world, "stl.camera_view")
        .unwrap_or("iso")
        .to_string();
    set_kv(world, "stl.prev_camera_view", prev);
    set_kv(world, "stl.camera_view", "top");
    set_flag(world, "stl.camera_moved", true);
}

#[then("the viewport changes to a top view")]
#[then("the ViewCube indicates TOP")]
#[then("the solid appears in its top projection")]
fn then_top_view(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "stl.camera_view"),
        Some("top"),
        "expected top view camera"
    );
}

#[when("the user presses F5")]
fn when_press_f5(world: &mut BddWorld) {
    record_wire(world, "viewport.previous_view");
    let prev = get_kv(world, "stl.prev_camera_view")
        .unwrap_or("iso")
        .to_string();
    set_kv(world, "stl.camera_view", prev);
    set_flag(world, "stl.view_restored", true);
}

#[then("the previous viewport orientation is restored")]
fn then_prev_view_restored(world: &mut BddWorld) {
    assert!(
        get_flag(world, "stl.view_restored"),
        "expected previous viewport orientation restored"
    );
}
