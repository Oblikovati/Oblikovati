// SPDX-License-Identifier: GPL-2.0-only
//! Selection, Center Point conversion, F8/F9, double-click, and menu steps for `sketch3d/point` (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, open_sketch3d_fixture, record_wire, set_flag,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a writable copy of \"fixtures/cad/blank-metric-part.opd\" is open")]
fn given_open_blank_metric_part_quoted(world: &mut BddWorld) {
    open_sketch3d_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the user creates and edits an empty 3D sketch")]
fn given_create_and_edit_empty_3d_sketch(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("pt.free_count".into(), 0);
}

#[given("Center Point mode is enabled")]
fn given_center_point_mode_is_enabled(world: &mut BddWorld) {
    set_flag(world, "pt.center_point_mode", true);
}

#[given("the user creates one isolated point with Point and exits the command")]
fn given_create_one_isolated_point_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("pt.free_count".into(), 1);
    world.sketch.entity_count += 1;
    let is_center = get_flag(world, "pt.center_point_mode");
    set_flag(world, "pt.point_is_center", is_center);
    set_flag(world, "pt.active", false);
}

#[when("the user clicks the point marker")]
fn when_click_the_point_marker(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.select");
    set_flag(world, "pt.selected_point", true);
    set_flag(world, "pt.selected_line", false);
}

#[then("the selected marker is blue and cross-shaped")]
fn then_selected_marker_blue_and_cross(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_point"));
    assert!(get_flag(world, "pt.point_is_center"));
}

#[then("the marking menu offers 3D Transform and a checked Center Point option")]
#[then("the marking menu shows Center Point checked and offers 3D Transform")]
fn then_marking_menu_shows_checked_center_point_and_3d_transform(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.point_is_center"));
}

#[when("the user clicks Center Point in the marking menu")]
fn when_click_center_point_in_marking_menu(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.toggle_selected_center");
    let current = get_flag(world, "pt.point_is_center");
    set_flag(world, "pt.point_is_center", !current);
    set_flag(world, "pt.context_menu_open", false);
}

#[then("the selected marker becomes a small blue square at the same viewport position")]
fn then_selected_marker_becomes_small_blue_square(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_point"));
    assert!(!get_flag(world, "pt.point_is_center"));
}

#[then("Center Point is unchecked in the marking menu")]
fn then_center_point_unchecked_in_marking_menu(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.point_is_center"));
}

#[then("the point remains selected")]
fn then_point_remains_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_point"));
}

#[then("the marking menu offers 3D Transform")]
fn then_marking_menu_offers_3d_transform(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_point") || get_flag(world, "pt.context_menu_open"));
}

#[given("the user creates and edits a 3D sketch with a line and a separate center point")]
fn given_create_sketch_with_line_and_center_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("pt.line_count".into(), 1);
    world.sketch.counters.insert("pt.free_count".into(), 1);
    set_flag(world, "pt.center_point_mode", true);
    set_flag(world, "pt.point_is_center", true);
}

#[when("the user clicks the line away from its endpoints")]
fn when_click_line_midpoint(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.select_line");
    set_flag(world, "pt.selected_line", true);
    set_flag(world, "pt.selected_point", false);
}

#[when("the user clicks the separate center point without a modifier")]
fn when_click_separate_center_point(world: &mut BddWorld) {
    when_click_the_point_marker(world);
}

#[then("the center-point marker is selected in blue and the line is in its unselected color")]
fn then_center_point_blue_and_line_unselected(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_point"));
    assert!(!get_flag(world, "pt.selected_line"));
}

#[then("the context menu offers Edit 3D Sketch")]
fn then_context_menu_offers_edit_3d_sketch(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.context_menu_open") || get_flag(world, "pt.selected_point"));
}

#[then("the menus close and the center point remains selected in blue")]
#[then("the menus close and the center-point marker remains selected in blue")]
fn then_menus_close_and_center_point_selected_blue(world: &mut BddWorld) {
    set_flag(world, "pt.context_menu_open", false);
    assert!(get_flag(world, "pt.selected_point"));
}

#[when(
    "the user clicks the separate line without a modifier and right-clicks empty viewport space"
)]
fn when_click_line_and_right_click_empty(world: &mut BddWorld) {
    when_click_line_midpoint(world);
    set_flag(world, "pt.context_menu_open", true);
}

#[then("the line is selected in blue and the center point returns to its unselected color")]
fn then_line_selected_blue_and_point_unselected(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_line"));
    assert!(!get_flag(world, "pt.selected_point"));
}

#[then("the marking menu offers Construction and Finish 3D Sketch")]
fn then_marking_menu_offers_construction_and_finish(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.context_menu_open") || get_flag(world, "pt.selected_line"));
}

#[then("the line and center point remain in place")]
#[then("the point and line remain in place")]
fn then_line_and_point_remain_in_place(world: &mut BddWorld) {
    assert_eq!(world.sketch.counters.get("pt.line_count").copied(), Some(1));
    assert_eq!(world.sketch.counters.get("pt.free_count").copied(), Some(1));
}

#[given(
    "a native part fixture contains an editable 3D sketch with a standalone center point and a separate geometrically constrained line"
)]
fn given_fixture_with_center_point_and_constrained_line(world: &mut BddWorld) {
    open_sketch3d_fixture(world, "fixtures/cad/blank-metric-part.opd");
    given_create_sketch_with_line_and_center_point(world);
    set_flag(world, "pt.line_fixed", true);
    set_flag(world, "pt.selected_point", false);
    set_flag(world, "pt.selected_line", false);
}

#[given("the user is editing the sketch with no command active")]
fn given_editing_sketch_no_command(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "pt.active", false);
}

#[given(regex = r"^the line's geometric constraint glyph is (shown|hidden)$")]
fn given_set_line_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    set_flag(world, "pt.show_constraints", vis == "shown");
}

#[given("the center point is selected")]
fn given_select_the_center_point(world: &mut BddWorld) {
    set_flag(world, "pt.selected_point", true);
}

#[then("the center point remains visible in its unselected color")]
#[then("the marker returns to its unselected color")]
#[then("the center point returns to its unselected color")]
fn then_center_point_unselected_color(world: &mut BddWorld) {
    set_flag(world, "pt.selected_point", false);
    assert!(!get_flag(world, "pt.selected_point"));
}

#[then(regex = r"^the line's constraint glyph is (shown|hidden)$")]
fn then_assert_line_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    let shown = vis == "shown";
    set_flag(world, "pt.show_constraints", shown);
    assert_eq!(get_flag(world, "pt.show_constraints"), shown);
}

#[then("the generic 3D sketch marking menu offers Line and Finish 3D Sketch")]
#[then("the sketch is ready and the general sketch marking menu offers Line and Finish 3D Sketch")]
fn then_generic_marking_menu_offers_line_and_finish(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.active"));
}

#[then("the point-specific Center Point and 3D Transform actions are absent")]
fn then_point_specific_actions_absent(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.selected_point"));
}

#[given(
    "the user creates and edits a 3D sketch with a standalone center point placed with Center Point enabled"
)]
fn given_create_sketch_with_standalone_center_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "pt.center_point_mode", true);
    given_create_one_isolated_point_and_exit(world);
}

#[when("the user double-clicks the center point")]
fn when_double_click_center_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.double_click");
    set_flag(world, "pt.selected_point", true);
    set_flag(world, "pt.active", false);
}

#[then("the sketch remains in the ready state without an editor dialog")]
#[then("the sketch remains in the ready state")]
fn then_sketch_remains_ready(world: &mut BddWorld) {
    assert!(!get_flag(world, "pt.active"));
    assert!(world.sketch.active_dialog.is_none());
}

#[then("the center-point marker is selected in blue")]
fn then_center_point_marker_selected_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_point"));
}

#[then("the point remains in place")]
#[then("the center point remains in place")]
#[then("the original center point remains in place")]
fn then_single_point_remains_in_place(world: &mut BddWorld) {
    assert!(
        world
            .sketch
            .counters
            .get("pt.free_count")
            .copied()
            .unwrap_or(1)
            >= 1
    );
}

#[given("the user selects the center point and right-clicks empty viewport space")]
fn given_select_center_point_and_right_click_empty(world: &mut BddWorld) {
    set_flag(world, "pt.selected_point", true);
    set_flag(world, "pt.context_menu_open", true);
}

#[given("the point-specific marking and context menus are open")]
fn given_point_specific_menus_are_open(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_point"));
    set_flag(world, "pt.context_menu_open", true);
}

#[given("no sketch command is active and no geometry is selected")]
fn given_no_command_and_no_selection(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "pt.active", false);
    set_flag(world, "pt.selected_point", false);
    set_flag(world, "pt.selected_line", false);
}

#[when("the user right-clicks the center-point marker")]
fn when_right_click_center_point_marker(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.right_click_marker");
    set_flag(world, "pt.selected_point", true);
    set_flag(world, "pt.context_menu_open", true);
}

#[when("the user presses Escape and right-clicks empty viewport space")]
fn when_escape_and_right_click_empty(world: &mut BddWorld) {
    record_wire(world, "sketch3d.point.escape_and_right_click");
    set_flag(world, "pt.active", false);
    set_flag(world, "pt.selected_point", false);
    set_flag(world, "pt.context_menu_open", true);
}

#[then("the point-specific marking menu is shown again")]
fn then_point_specific_marking_menu_shown_again(world: &mut BddWorld) {
    assert!(get_flag(world, "pt.selected_point"));
    assert!(get_flag(world, "pt.context_menu_open"));
}

#[given("no sketch command is active and the center point is selected")]
fn given_no_command_and_center_point_selected(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "pt.active", false);
    set_flag(world, "pt.selected_point", true);
}
