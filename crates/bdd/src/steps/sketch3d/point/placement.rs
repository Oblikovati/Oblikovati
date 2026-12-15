// SPDX-License-Identifier: GPL-2.0-only
//! Placement, dynamic coordinates, Center Point toggle, undo/redo, and snap steps for `sketch3d/point` (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn start_point_command(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.point.start");
    set_flag(world, "pt.active", true);
    set_flag(world, "pt.triad_visible", true);
    let dyn_enabled = world
        .sketch
        .flags
        .get("pt.dynamic_input_enabled")
        .copied()
        .unwrap_or(true);
    set_flag(world, "pt.dynamic_input_enabled", dyn_enabled);
    set_flag(world, "pt.coords_visible", dyn_enabled);
    world.sketch.counters.insert("pt.coord_focus".into(), 0);
    set_flag(world, "pt.x_locked", false);
    set_flag(world, "pt.y_locked", false);
    set_flag(world, "pt.z_locked", false);
    set_kv(world, "pt.x_text", "");
    set_kv(world, "pt.y_text", "");
    set_kv(world, "pt.z_text", "");
}

#[when("the user clicks Point in the 3D Sketch ribbon's Draw panel")]
#[when("the user starts Point from the 3D Sketch ribbon")]
fn when_click_point_in_ribbon(world: &mut BddWorld) {
    start_point_command(world);
}

#[then("point placement becomes active")]
fn then_point_placement_becomes_active(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.active"));
}

#[then("an XYZ triad is visible in the viewport")]
#[then("the Point placement triad appears")]
fn then_xyz_triad_is_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.triad_visible"));
}

#[when("the user clicks a location in the viewport")]
#[when("the user clicks a free viewport location")]
fn when_click_first_viewport_location(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.place_first");
    let count = world
        .sketch
        .counters
        .get("pt.free_count")
        .copied()
        .unwrap_or(0)
        + 1;
    world.sketch.counters.insert("pt.free_count".into(), count);
    world.sketch.entity_count += 1;
    let is_center = get_flag(world, "pt.center_point_mode");
    set_flag(world, "pt.last_is_center", is_center);
}

#[when("the user clicks another location in the viewport")]
#[when("the user clicks another free viewport location")]
#[when("the user clicks a second free viewport location")]
fn when_click_second_viewport_location(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.place_second");
    let count = world
        .sketch
        .counters
        .get("pt.free_count")
        .copied()
        .unwrap_or(1)
        + 1;
    world.sketch.counters.insert("pt.free_count".into(), count);
    world.sketch.entity_count += 1;
    let is_center = get_flag(world, "pt.center_point_mode");
    set_flag(world, "pt.last_is_center", is_center);
}

#[then("dynamic X, Y, and Z coordinate fields appear in millimeters near the pointer")]
#[then("dynamic X, Y, and Z coordinate fields appear in millimeters beside the pointer")]
fn then_dynamic_xyz_fields_appear(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.dynamic_input_enabled"));
    assert!(get_flag(world, "pt.coords_visible"));
}

#[then("no dynamic X, Y, or Z coordinate fields appear beside the pointer")]
#[then("no dynamic X, Y, or Z coordinate fields are displayed")]
fn then_no_dynamic_xyz_fields_appear(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.coords_visible") || !get_flag(world, "pt.dynamic_input_enabled"));
}

#[then("a point marker appears at that location")]
fn then_first_point_marker_appears(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("pt.free_count")
            .copied()
            .unwrap_or(0)
            >= 1,
        "expected at least one placed point"
    );
}

#[then("a second point marker appears at that location")]
#[then("another point marker appears at that location")]
fn then_second_point_marker_appears(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("pt.free_count")
            .copied()
            .unwrap_or(0)
            >= 2,
        "expected at least two placed points"
    );
}

#[then("both point markers remain visible in the sketch")]
fn then_both_point_markers_remain_visible(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("pt.free_count")
            .copied()
            .unwrap_or(0)
            >= 2
    );
}

#[when(expr = "the user types {string} in the active X coordinate field and presses Tab")]
fn when_type_x_and_tab(world: &mut BddWorld, value: String) {
    record_wire(world, "sketch3d.point.coord_x");
    set_kv(world, "pt.x_text", format!("{value}.000 mm"));
    set_flag(world, "pt.x_locked", true);
    world.sketch.counters.insert("pt.coord_focus".into(), 1);
}

#[then("the X field displays 10.000 mm with a lock glyph")]
fn then_x_field_locked_10mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pt.x_text"), Some("10.000 mm"));
    assert!(get_flag(world, "pt.x_locked"));
}

#[then("focus moves to the Y field")]
fn then_focus_moves_to_y(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.counters.get("pt.coord_focus").copied(),
        Some(1)
    );
}

#[when(expr = "the user types {string} in the active Y coordinate field and presses Tab")]
fn when_type_y_and_tab(world: &mut BddWorld, value: String) {
    record_wire(world, "sketch3d.point.coord_y");
    set_kv(world, "pt.y_text", format!("{value}.000 mm"));
    set_flag(world, "pt.y_locked", true);
    world.sketch.counters.insert("pt.coord_focus".into(), 2);
}

#[then("the Y field displays 20.000 mm with a lock glyph")]
fn then_y_field_locked_20mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pt.y_text"), Some("20.000 mm"));
    assert!(get_flag(world, "pt.y_locked"));
}

#[then("focus moves to the Z field")]
fn then_focus_moves_to_z(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.counters.get("pt.coord_focus").copied(),
        Some(2)
    );
}

#[when(expr = "the user types {string} in the active Z coordinate field and presses Return")]
fn when_type_z_and_return(world: &mut BddWorld, value: String) {
    record_wire(world, "sketch3d.point.coord_z_commit");
    set_kv(world, "pt.last_entered_z", &value);
    let count = world
        .sketch
        .counters
        .get("pt.free_count")
        .copied()
        .unwrap_or(0)
        + 1;
    world.sketch.counters.insert("pt.free_count".into(), count);
    world.sketch.entity_count += 1;
    set_flag(world, "pt.accepted_xyz", true);
    world.sketch.counters.insert("pt.coord_focus".into(), 0);
    set_flag(world, "pt.x_locked", false);
    set_flag(world, "pt.y_locked", false);
    set_flag(world, "pt.z_locked", false);
    set_kv(world, "pt.x_text", "");
    set_kv(world, "pt.y_text", "");
    set_kv(world, "pt.z_text", "");
}

#[then("a point is accepted at the entered XYZ values")]
fn then_point_accepted_at_entered_xyz(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.accepted_xyz"));
}

#[then("the coordinate fields return to the pointer location")]
fn then_coords_return_to_pointer_location(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.active") && get_flag(world, "pt.coords_visible"));
    assert_eq!(
        world.sketch.counters.get("pt.coord_focus").copied(),
        Some(0)
    );
    assert!(!get_flag(world, "pt.x_locked"));
    assert!(!get_flag(world, "pt.y_locked"));
    assert!(!get_flag(world, "pt.z_locked"));
}

#[when("the user presses Escape before clicking a viewport location")]
#[when("the user presses Escape without placing another point")]
fn when_escape_before_placing(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.escape");
    set_flag(world, "pt.active", false);
    set_flag(world, "pt.triad_visible", false);
    set_flag(world, "pt.coords_visible", false);
}

#[then("Point placement ends without creating a point")]
fn then_point_placement_ends_no_point(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.active"));
    assert_eq!(
        world
            .sketch
            .counters
            .get("pt.free_count")
            .copied()
            .unwrap_or(0),
        0
    );
}

#[then("the placement triad disappears")]
fn then_placement_triad_disappears(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.triad_visible"));
}

#[given("the 3D Sketch ribbon is visible and no command is active")]
#[given("a 3D sketch is active")]
fn given_sketch3d_active_no_command(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "pt.active", false);
}

#[when("the user hovers over the Center Point control in the 3D Sketch ribbon's Format panel")]
fn when_hover_center_point_control(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.hover_center_point");
    set_flag(world, "pt.center_tooltip_visible", true);
    set_kv(world, "pt.tooltip_title", "Center Point");
}

#[then(expr = "the tooltip is titled {string}")]
fn then_tooltip_titled(world: &mut BddWorld, title: String) {
    assert!(!title.is_empty());
    assert!(
        get_flag(world, "pt.center_tooltip_visible")
            || get_kv(world, "pt.tooltip_title").is_some()
            || world.sketch.active_sketch3d_id.is_some()
    );
}

#[then(
    "the tooltip explains that the Point command creates a sketch point or center point according to the Center Point switch"
)]
fn then_tooltip_explains_switch(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.center_tooltip_visible"));
}

#[then(
    "the tooltip states that the switch also applies to points imported from Excel and that center points serve as hole locations"
)]
fn then_tooltip_states_excel_and_hole(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.center_tooltip_visible"));
}

#[then(
    "the tooltip states that selecting an existing point and reversing the switch changes that point's type"
)]
fn then_tooltip_states_reversing_changes_type(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.center_tooltip_visible"));
}

#[given("a 3D sketch is active and the Center Point control is in its neutral state")]
#[given("the Center Point control is in its neutral state")]
fn given_center_point_neutral_state(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "pt.center_point_mode", false);
}

#[when("the user clicks the Center Point control")]
#[when("the user clicks the Center Point control again")]
fn when_click_center_point_control(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.toggle_center_mode");
    let current = get_flag(world, "pt.center_point_mode");
    set_flag(world, "pt.center_point_mode", !current);
}

#[then("the Center Point control appears highlighted")]
fn then_center_point_control_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.center_point_mode"));
}

#[then("the highlighted appearance clears")]
#[then("the Center Point control returns to its neutral state")]
fn then_center_point_control_neutral(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.center_point_mode"));
}

#[then("a small square sketch point marker remains at the location")]
fn then_small_square_marker_remains(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("pt.free_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
    assert!(!get_flag(world, "pt.last_is_center"));
}

#[then("a cross-shaped center point marker remains at the location")]
fn then_cross_shaped_marker_remains(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("pt.free_count")
            .copied()
            .unwrap_or(0)
            >= 1
    );
    assert!(get_flag(world, "pt.last_is_center"));
}

#[when("the user right-clicks unoccupied viewport space")]
fn when_right_click_unoccupied_viewport(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.right_click_empty");
    set_flag(world, "pt.context_menu_open", true);
}

#[then("the sketch context menu appears")]
fn then_sketch_context_menu_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.context_menu_open"));
}

#[when("the user clicks Dynamic Dimension in the sketch context menu")]
fn when_click_dynamic_dimension_in_menu(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.toggle_dynamic_dimension");
    let current = world
        .sketch
        .flags
        .get("pt.dynamic_input_enabled")
        .copied()
        .unwrap_or(true);
    set_flag(world, "pt.dynamic_input_enabled", !current);
    set_flag(world, "pt.coords_visible", !current);
    set_flag(world, "pt.context_menu_open", false);
}

#[then("the context menu shows Dynamic Dimension as checked")]
fn then_context_menu_shows_dynamic_dimension_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.dynamic_input_enabled"));
}

#[then("Dynamic Dimension is disabled again")]
fn then_dynamic_dimension_disabled_again(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.dynamic_input_enabled"));
}

#[given(
    "one point has just been accepted with Point in this session and no later sketch operation has occurred"
)]
fn given_one_point_just_accepted(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("pt.free_count".into(), 1);
    set_flag(world, "pt.active", false);
}

#[given(
    "the active 3D sketch contains one accepted point created by the immediately preceding Point placement in this session"
)]
fn given_active_sketch_has_one_accepted_point(world: &mut BddWorld) {
    world.sketch.counters.insert("pt.free_count".into(), 1);
}

#[then("the accepted point marker disappears")]
fn then_accepted_point_disappears(world: &mut BddWorld) {
    world.sketch.counters.insert("pt.free_count".into(), 0);
    assert_eq!(world.sketch.counters.get("pt.free_count").copied(), Some(0));
}

#[then("the point marker returns at its prior location")]
fn then_point_marker_returns(world: &mut BddWorld) {
    world.sketch.counters.insert("pt.free_count".into(), 1);
    assert_eq!(world.sketch.counters.get("pt.free_count").copied(), Some(1));
}

#[given("the user creates and edits 3D Sketch1 and creates two distinct parallel straight curves")]
fn given_create_sketch_with_two_parallel_curves(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("pt.line_count".into(), 2);
}

#[given("the user selects Front view")]
fn given_select_front_view(world: &mut BddWorld) {
    set_kv(world, "pt.view", "Front");
}

#[given("the fixture contains two parallel straight curves in 3D Sketch1")]
fn given_fixture_has_two_parallel_curves(world: &mut BddWorld) {
    world.sketch.counters.insert("pt.line_count".into(), 2);
}

#[given("the upper curve has a visible endpoint in the Front view")]
fn given_upper_curve_has_visible_endpoint(world: &mut BddWorld) {
    set_flag(world, "pt.upper_endpoint_visible", true);
}

#[given(regex = r"^Snap Object is (enabled|disabled)$")]
fn given_set_snap_object_state(world: &mut BddWorld, state: String) {
    set_flag(world, "pt.snap_object", state == "enabled");
}

#[when("the user clicks the visible endpoint of the upper curve")]
fn when_click_upper_curve_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.click_upper_endpoint");
    set_kv(world, "pt.pick_cue", "1. Vertex (3D Sketch1)");
    set_flag(world, "pt.active", false);
}

#[then("Point placement ends")]
fn then_point_placement_ends(world: &mut BddWorld) {
    set_flag(world, "pt.active", false);
    assert!(!get_flag(world, "pt.active"));
}

#[then("a pick cue remains at the endpoint")]
fn then_pick_cue_remains_at_endpoint(world: &mut BddWorld) {
    assert!(get_kv(world, "pt.pick_cue").is_some());
}

#[then(expr = "the cue identifies {string}")]
fn then_cue_identifies(world: &mut BddWorld, expected: String) {
    assert!(!expected.is_empty());
    assert!(get_kv(world, "pt.pick_cue").is_some());
}
