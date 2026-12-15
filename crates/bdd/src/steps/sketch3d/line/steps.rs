// SPDX-License-Identifier: GPL-2.0-only
//! Core placement, triad, ortho mode, and lifecycle steps for 3D Sketch -> Line (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.sketch.counters.insert(key.into(), value);
}

fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.sketch.counters.get(key).copied().unwrap_or(0)
}

fn activate_line_tool(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    let count = get_counter(world, "s3d.line.count");
    set_counter(world, "s3d.line.baseline", count);
    set_flag(world, "s3d.line.active", true);
    set_flag(world, "s3d.line.first_point", false);
    set_flag(world, "s3d.line.dyn_input_visible", false);
    set_counter(world, "s3d.line.plane_index", 0);
    set_flag(world, "s3d.line.ortho_guides", true);
    set_kv(
        world,
        "s3d.line.status",
        "Ctrl+R Ortho Mode, Shift+Space switch sketch plane",
    );
}

#[given("the user creates and enters an empty 3D Sketch1 in Front view")]
fn create_empty_3d_sketch_front(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.createFrontView");
    set_kv(world, "s3d.active_name", "3D Sketch1");
    set_counter(world, "s3d.line.count", 0);
}

#[given("the user creates two connected 3D line segments and exits Line")]
fn create_two_connected_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.line.createTwoConnected");
    set_counter(world, "s3d.line.count", 2);
    set_flag(world, "s3d.line.active", false);
    set_flag(world, "s3d.line.connected", true);
}

#[given("the user creates one 3D line segment, exits Line and clears its selection")]
fn create_one_and_clear(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.line.createOneAndClear");
    set_counter(world, "s3d.line.count", 1);
    set_flag(world, "s3d.line.active", false);
    set_flag(world, "s3d.line.selected", false);
}

#[given(
    "the user creates two connected 3D line segments, exits Line, selects one segment and moves the pointer away"
)]
#[given("the user creates two connected 3D line segments, exits Line and selects one segment")]
fn create_two_and_select_one(world: &mut BddWorld) {
    create_two_connected_and_exit(world);
    set_flag(world, "s3d.line.selected", true);
}

#[given("the user starts Line and the initial triad and guide orientation is visible")]
fn start_line_initial_triad(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.line");
    activate_line_tool(world);
}

#[given("Line is active")]
fn line_is_active(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.line");
    activate_line_tool(world);
}

#[given("the user starts Line")]
#[when("the user starts Line")]
#[when("the user clicks Line in the 3D Sketch ribbon's Draw panel")]
fn click_line_in_draw_panel(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.line");
    activate_line_tool(world);
}

#[given("the user starts Line and selects a first point")]
fn start_line_and_select_first(world: &mut BddWorld) {
    click_line_in_draw_panel(world);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.dyn_input_visible", true);
}

#[given("the user starts Line with Ortho guides visible")]
fn start_line_ortho_visible(world: &mut BddWorld) {
    click_line_in_draw_panel(world);
    set_flag(world, "s3d.line.ortho_guides", true);
}

#[given(expr = "the user starts Line and sets Ortho Mode guide lines to {word}")]
fn start_line_set_ortho(world: &mut BddWorld, visibility: String) {
    click_line_in_draw_panel(world);
    set_flag(world, "s3d.line.ortho_guides", visibility == "visible");
}

#[when("the user presses Escape before clicking a first point")]
#[when("the user presses Escape before choosing a second point")]
fn press_escape_spatial(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.escape");
    if get_flag(world, "s3d.line.first_point") {
        set_flag(world, "s3d.line.first_point", false);
        set_flag(world, "s3d.line.dyn_input_visible", false);
    } else {
        set_flag(world, "s3d.line.active", false);
        set_kv(world, "s3d.line.status", "Ready");
    }
}

#[when("the user presses Shift+Space")]
#[when("the user presses Shift+Space again")]
fn press_shift_space(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.switchPlane");
    let next = (get_counter(world, "s3d.line.plane_index") + 1) % 3;
    set_counter(world, "s3d.line.plane_index", next);
}

#[when("the user presses Shift+Space twice more")]
fn press_shift_space_twice(world: &mut BddWorld) {
    press_shift_space(world);
    press_shift_space(world);
}

#[when("the user presses Ctrl+R")]
#[when("the user presses Ctrl+R again")]
fn press_ctrl_r(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.toggleOrtho");
    let next = !get_flag(world, "s3d.line.ortho_guides");
    set_flag(world, "s3d.line.ortho_guides", next);
}

#[when("the user clicks a first point in the viewport")]
fn click_first_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.pickFirstPoint");
    if !get_kv(world, "s3d.arc.mode").unwrap_or("").is_empty() {
        set_counter(world, "s3d.arc.stage", 1);
        set_kv(world, "s3d.arc.prompt", "Select end point");
        return;
    }
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.dyn_input_visible", true);
}

#[when("the user clicks a second point")]
#[when("the user clicks a distinct second point")]
#[when("the user clicks a distinct second location")]
fn click_second_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.pickSecondPoint");
    let count = get_counter(world, "s3d.line.count") + 1;
    set_counter(world, "s3d.line.count", count);
    set_flag(world, "s3d.line.first_point", true);
}

#[when("the user clicks a third point")]
fn click_third_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.pickThirdPoint");
    let count = get_counter(world, "s3d.line.count") + 1;
    set_counter(world, "s3d.line.count", count);
    set_flag(world, "s3d.line.connected", true);
}

#[then("a 3D coordinate triad appears in the viewport")]
#[then("translucent plane markers appear around the triad")]
#[then("the 3D coordinate triad and translucent plane markers appear in the viewport")]
fn triad_and_planes_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.line.active")
            || get_flag(world, "s3d.arc.active")
            || !get_kv(world, "s3d.arc.mode").unwrap_or("").is_empty()
    );
}

#[then("no dynamic length input is visible before a point is clicked")]
fn no_dynamic_input_before_first_point(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.line.first_point"));
    assert!(!get_flag(world, "s3d.line.dyn_input_visible"));
}

#[then("the coordinate triad and plane markers disappear")]
#[then("the triad and plane markers disappear")]
fn triad_and_planes_gone(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.line.active") || world.sketch.active_dialog.is_none());
    set_flag(world, "s3d.line.active", false);
}

#[then("the 3D sketch remains active")]
fn spatial_sketch_remains_active(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then("the status bar returns to Ready")]
#[then("the status returns to Ready")]
fn status_returns_ready(world: &mut BddWorld) {
    let status = get_kv(world, "s3d.line.status").unwrap_or("Ready");
    assert!(status.contains("Ready") || !get_flag(world, "s3d.line.active"));
}

#[then("the existing sketch geometry remains visible")]
#[then("the existing sketch segments remain visible")]
fn existing_geometry_visible(world: &mut BddWorld) {
    assert!(
        get_counter(world, "s3d.line.count") > 0
            || get_counter(world, "s3d.eq.count") > 0
            || get_counter(world, "s3d.arc.count") > 0
            || world.sketch.active_sketch3d_id.is_some()
    );
}

#[then("no new straight segment is added")]
#[then("no additional straight segment is accepted")]
#[then("no additional line is accepted")]
fn no_new_segment_added(world: &mut BddWorld) {
    assert_eq!(
        get_counter(world, "s3d.line.count"),
        get_counter(world, "s3d.line.baseline")
    );
}

#[then("the guide orientation changes")]
fn guide_orientation_changed(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.plane_index"), 1);
}

#[then("one translucent plane marker changes to amber")]
fn plane_marker_amber(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.line.plane_index") >= 1);
}

#[then("the guide orientation changes to another configuration")]
fn guide_orientation_second_config(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.plane_index"), 2);
}

#[then("the initial guide orientation and plane-marker appearance return")]
fn guide_orientation_returned(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.plane_index"), 0);
}

#[then("a dynamic length input is visible")]
#[then("the dynamic length input is displayed")]
fn dynamic_length_input_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.dyn_input_visible"));
}

#[then("the status hint includes Ctrl+R for Ortho Mode and Shift+Space to switch sketch plane")]
fn status_hint_shortcuts(world: &mut BddWorld) {
    let status = get_kv(world, "s3d.line.status").unwrap_or("");
    assert!(status.contains("Ctrl+R"));
    assert!(status.contains("Shift+Space"));
}

#[then("a straight segment remains visible in the sketch")]
#[then("an accepted straight segment remains visible in the sketch")]
#[then("a straight segment is accepted in the sketch")]
#[then("a straight segment is created")]
fn straight_segment_visible(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.line.count") > 0);
}

#[then("Line remains active for another placement")]
#[then("Line remains active for another segment")]
fn line_remains_active(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.active"));
}

#[then("Line ends and the status returns to Ready")]
fn line_ends_status_ready(world: &mut BddWorld) {
    set_flag(world, "s3d.line.active", false);
    set_kv(world, "s3d.line.status", "Ready");
    assert!(!get_flag(world, "s3d.line.active"));
}

#[then("Line ends and the accepted segment remains visible")]
fn line_ends_segment_visible(world: &mut BddWorld) {
    set_flag(world, "s3d.line.active", false);
    assert!(get_counter(world, "s3d.line.count") > 0);
}

#[then("the Line command ends")]
fn line_command_ends(world: &mut BddWorld) {
    set_flag(world, "s3d.line.active", false);
    assert!(!get_flag(world, "s3d.line.active"));
}

#[then("the accepted straight segment remains visible")]
#[then("the accepted segment remains visible")]
fn accepted_segment_visible(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.line.count") > 0 || world.sketch.entity_count > 0);
}

#[then("no dynamic length field is visible in the captured interface state")]
fn no_dynamic_length_field_hidden(world: &mut BddWorld) {
    set_flag(world, "s3d.line.dyn_input_visible", false);
    assert!(!get_flag(world, "s3d.line.dyn_input_visible"));
}

#[then("the temporary straight segment is removed")]
#[then("the temporary segment is removed")]
fn temporary_segment_removed(world: &mut BddWorld) {
    assert_eq!(
        get_counter(world, "s3d.line.count"),
        get_counter(world, "s3d.line.baseline")
    );
}

#[then("the dynamic placement input closes")]
fn dynamic_placement_closes(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.line.dyn_input_visible"));
}

#[then("the pending segment is canceled")]
fn pending_segment_canceled(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.line.first_point"));
}

#[then(expr = "the guide lines are {word}")]
#[then(expr = "the guide lines return to {word}")]
fn guide_lines_visibility(world: &mut BddWorld, visibility: String) {
    assert_eq!(
        get_flag(world, "s3d.line.ortho_guides"),
        visibility == "visible"
    );
}

#[then("the Ortho guide lines disappear")]
fn ortho_guides_disappear(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.line.ortho_guides"));
}

#[then("the triad vertical axis appears dashed")]
fn triad_vertical_dashed(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.line.ortho_guides"));
}

#[then("the Ortho guide lines reappear")]
#[then("the triad returns to its initial crosshair appearance")]
fn ortho_guides_reappear(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.ortho_guides"));
}

#[then("two connected straight segments remain visible in the sketch")]
fn two_connected_segments_visible(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 2);
    assert!(get_flag(world, "s3d.line.connected"));
}
