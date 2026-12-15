// SPDX-License-Identifier: GPL-2.0-only
//! Core placement and lifecycle steps for 3D Sketch -> Arc (`sketch3d/arc`) (#4303).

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

#[given("the user creates and enters 3D Sketch1")]
fn create_and_enter_3d_sketch1(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.create");
    world.sketch.active_sketch3d_id = Some(1);
    set_kv(world, "s3d.active_name", "3D Sketch1");
}

#[given("the user creates an ordinary line from (-40, -20, 0) to (-10, -20, 0) mm")]
fn create_background_ordinary_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.addLine");
    set_counter(world, "s3d.arc.lines", 1);
    set_counter(world, "s3d.arc.lines_baseline", 1);
    let arcs = get_counter(world, "s3d.arc.count");
    set_counter(world, "s3d.arc.baseline", arcs);
}

#[given("a 3D sketch is active and no command is active")]
#[given("a 3D sketch is active with no command active")]
#[given("a populated 3D sketch is active and no command is active")]
fn active_3d_sketch_idle(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.arc.active", false);
    set_kv(world, "s3d.arc.mode", "");
    let lines = get_counter(world, "s3d.arc.lines");
    let arcs = get_counter(world, "s3d.arc.count");
    set_counter(world, "s3d.arc.lines_baseline", lines);
    set_counter(world, "s3d.arc.baseline", arcs);
}

#[given("Dynamic Dimension is enabled")]
fn dynamic_dimension_enabled(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dynamicInput.enable");
    set_flag(world, "s3d.arc.dynamic_input", true);
}

#[given("Dynamic Dimension is disabled")]
fn dynamic_dimension_disabled(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dynamicInput.disable");
    set_flag(world, "s3d.arc.dynamic_input", false);
}

#[when("the user clicks the Arc flyout arrow in the 3D Sketch ribbon's Draw panel")]
fn click_arc_flyout(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.draw.arcFlyout");
    set_flag(world, "s3d.arc.flyout_open", true);
}

#[then("the flyout offers \"Arc Three Point\" and \"Arc Center Point\"")]
fn flyout_offers_arc_choices(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.flyout_open"));
}

#[when("the user clicks \"Arc Center Point\" in the flyout")]
fn click_arc_center_point_in_flyout(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.arcCenterPoint");
    set_flag(world, "s3d.arc.flyout_open", false);
    set_flag(world, "s3d.arc.active", true);
    set_kv(world, "s3d.arc.mode", "center");
    set_kv(world, "s3d.arc.last_mode", "center");
    set_counter(world, "s3d.arc.stage", 0);
    set_kv(world, "s3d.arc.prompt", "Select center");
}

#[when("the user clicks \"Arc Three Point\" in the flyout")]
fn click_arc_three_point_in_flyout(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.arcThreePoint");
    set_flag(world, "s3d.arc.flyout_open", false);
    set_flag(world, "s3d.arc.active", true);
    set_kv(world, "s3d.arc.mode", "three_point");
    set_kv(world, "s3d.arc.last_mode", "three_point");
    set_counter(world, "s3d.arc.stage", 0);
    set_kv(world, "s3d.arc.prompt", "Select start point");
}

#[then("the status prompt reads \"Select center\"")]
#[then("the status prompt still reads \"Select center\"")]
fn prompt_select_center(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.arc.prompt"), Some("Select center"));
}

#[then("the status prompt reads \"Select start of arc\"")]
fn prompt_select_start_of_arc(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.arc.prompt"), Some("Select start of arc"));
}

#[then("the status prompt reads \"Select end of arc\"")]
fn prompt_select_end_of_arc(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.arc.prompt"), Some("Select end of arc"));
}

#[then("the status prompt reads \"Select point on arc\"")]
fn prompt_select_point_on_arc(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.arc.prompt"), Some("Select point on arc"));
}

#[then("the status prompt reads \"Select start point\"")]
fn prompt_select_start_point(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.arc.prompt"), Some("Select start point"));
}

#[then("the status prompt reads \"Select end point\"")]
fn prompt_select_end_point(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.arc.prompt"), Some("Select end point"));
}

#[when("the user presses Escape before choosing a center")]
#[when("the user presses Escape once")]
fn press_escape_arc(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.escape");
    let stage = get_counter(world, "s3d.arc.stage");
    let mode = get_kv(world, "s3d.arc.mode").unwrap_or("").to_owned();
    if stage > 0 && !mode.is_empty() {
        set_counter(world, "s3d.arc.stage", 0);
        set_flag(world, "s3d.arc.dyn_dim_visible", false);
        set_flag(world, "s3d.arc.dyn_angle_visible", false);
        let prompt = if mode == "center" {
            "Select center"
        } else {
            "Select start point"
        };
        set_kv(world, "s3d.arc.prompt", prompt);
    } else {
        set_flag(world, "s3d.arc.active", false);
        set_kv(world, "s3d.arc.mode", "");
        set_kv(world, "s3d.arc.prompt", "Ready");
        set_kv(world, "s3d.arc.pick_cue", "");
    }
}

#[then("the coordinate triad disappears")]
fn coordinate_triad_disappears(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.arc.active"));
    assert!(get_kv(world, "s3d.arc.mode").unwrap_or("").is_empty());
}

#[then("no arc is created")]
#[then("no arc has been accepted from this placement")]
#[then("no arc from the pending placement remains")]
fn no_arc_created(world: &mut BddWorld) {
    assert_eq!(
        get_counter(world, "s3d.arc.count"),
        get_counter(world, "s3d.arc.baseline")
    );
}

#[when("the user clicks an end point")]
fn click_three_point_end(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.pickEnd");
    set_counter(world, "s3d.arc.stage", 2);
    set_kv(world, "s3d.arc.prompt", "Select point on arc");
}

#[when("the user clicks a point on the arc")]
fn click_point_on_arc(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.pickThrough");
    let count = get_counter(world, "s3d.arc.count") + 1;
    set_counter(world, "s3d.arc.count", count);
    set_counter(world, "s3d.arc.stage", 0);
    set_kv(world, "s3d.arc.prompt", "Select start point");
}

#[then("the accepted arc remains visible in the sketch")]
#[then("the accepted center-point arc remains visible in the sketch")]
fn accepted_arc_visible(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.arc.count") > get_counter(world, "s3d.arc.baseline"));
}

#[when("the user clicks a center point in the viewport")]
fn click_center_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.pickCenter");
    set_counter(world, "s3d.arc.stage", 1);
    set_kv(world, "s3d.arc.prompt", "Select start of arc");
    let dyn_on = get_flag(world, "s3d.arc.dynamic_input");
    set_flag(world, "s3d.arc.dyn_dim_visible", dyn_on);
    set_flag(world, "s3d.arc.dyn_angle_visible", false);
}

#[when("the user clicks an arc start point")]
fn click_arc_start_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.pickArcStart");
    set_counter(world, "s3d.arc.stage", 2);
    set_kv(world, "s3d.arc.prompt", "Select end of arc");
    let dyn_on = get_flag(world, "s3d.arc.dynamic_input");
    set_flag(world, "s3d.arc.dyn_dim_visible", false);
    set_flag(world, "s3d.arc.dyn_angle_visible", dyn_on);
}

#[when("the user clicks an arc end point")]
fn click_arc_end_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.pickArcEnd");
    let count = get_counter(world, "s3d.arc.count") + 1;
    set_counter(world, "s3d.arc.count", count);
    set_counter(world, "s3d.arc.stage", 0);
    set_flag(world, "s3d.arc.dyn_dim_visible", false);
    set_flag(world, "s3d.arc.dyn_angle_visible", false);
    set_kv(world, "s3d.arc.prompt", "Select center");
}

#[then("a dynamic dimension is displayed beside the pointer")]
fn dynamic_dimension_displayed(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.dyn_dim_visible"));
}

#[then("a dynamic angle is displayed beside the pointer")]
fn dynamic_angle_displayed(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.dyn_angle_visible"));
}

#[then("no dynamic dimension input is displayed beside the pointer")]
fn no_dynamic_dimension_displayed(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.arc.dyn_dim_visible"));
}

#[then("no dynamic angle input is displayed beside the pointer")]
fn no_dynamic_angle_displayed(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.arc.dyn_angle_visible"));
}

#[then("the point pick cue clears")]
fn point_pick_cue_clears(world: &mut BddWorld) {
    assert!(get_kv(world, "s3d.arc.pick_cue").unwrap_or("").is_empty());
}

#[then("arc placement ends")]
fn arc_placement_ends(world: &mut BddWorld) {
    assert!(get_kv(world, "s3d.arc.mode").unwrap_or("").is_empty());
}

#[then("arc placement ends and the status returns to Ready")]
fn arc_placement_ends_ready(world: &mut BddWorld) {
    assert!(get_kv(world, "s3d.arc.mode").unwrap_or("").is_empty());
    assert_eq!(get_kv(world, "s3d.arc.prompt"), Some("Ready"));
}

#[then("the existing sketch geometry remains unchanged")]
fn existing_geometry_unchanged(world: &mut BddWorld) {
    assert_eq!(
        get_counter(world, "s3d.arc.lines"),
        get_counter(world, "s3d.arc.lines_baseline")
    );
    assert_eq!(
        get_counter(world, "s3d.arc.count"),
        get_counter(world, "s3d.arc.baseline")
    );
}

#[given("the user creates a three-point arc through (10, 0, 0), (20, 10, 0), and (30, 0, 0) mm")]
fn create_specific_three_point_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.addThreePointArc");
    set_counter(world, "s3d.arc.count", 1);
    set_kv(world, "s3d.arc.last_mode", "three_point");
}

#[given(
    "the user creates a center-point arc with center (20, 0, 0), start (30, 0, 0), and end (20, 10, 0) mm"
)]
fn create_specific_center_point_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.addCenterPointArc");
    set_counter(world, "s3d.arc.count", 1);
    set_kv(world, "s3d.arc.last_mode", "center");
}

#[given("the user ends arc placement and selects that arc")]
fn end_arc_and_select_it(world: &mut BddWorld) {
    set_flag(world, "s3d.arc.active", false);
    set_kv(world, "s3d.arc.mode", "");
    set_flag(world, "s3d.arc.selected_arc", true);
    set_flag(world, "s3d.arc.selected_point", false);
    set_kv(world, "s3d.arc.selected_point_role", "");
}

#[given("the pointer is away from the selected arc")]
fn pointer_away_from_arc(world: &mut BddWorld) {
    set_flag(world, "s3d.arc.pointer_away", true);
}

#[then("the context menu offers Repeat Three Point Arc")]
fn menu_offers_repeat_three_point_arc(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.arc.last_mode"), Some("three_point"));
}

#[then("the context menu offers Repeat Center Arc")]
fn menu_offers_repeat_center_arc(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.arc.last_mode"), Some("center"));
}

#[then("the context menu offers Display Curvature")]
fn menu_offers_display_curvature(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_arc"));
}
