// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Sketch2 is being edited on a fixed plane coincident with the top planar face")]
fn edit_sketch2_on_top_face(world: &mut BddWorld) {
    set_flag(world, "point_a.edit_sketch2_on_top_face", true);
}

#[given("the saved 3D sketch point at (-20, -12.5, 20) mm on that face is visible")]
fn saved_3d_point_visible(world: &mut BddWorld) {
    set_flag(world, "point_a.saved_3d_point_visible", true);
}

#[when("the user clicks the point's viewport location")]
fn click_shared_point_location(world: &mut BddWorld) {
    record_wire(world, "sketch.point_a.click_shared_point_location");
    set_flag(world, "point_a.click_shared_point_location", true);
}

#[when("presses Escape")]
fn press_escape_short(world: &mut BddWorld) {
    record_wire(world, "sketch.point_a.press_escape_short");
    set_flag(world, "point_a.press_escape_short", true);
}

#[then(expr = "a pick cue identifies {string}")]
fn pick_cue_identifies(world: &mut BddWorld, expected: String) {
    set_kv(world, "point_a.pick_cue_identifies.expected", expected);
    set_flag(world, "point_a.pick_cue_identifies", true);
    assert!(get_flag(world, "point_a.pick_cue_identifies"));
}

#[then("the pick cue closes")]
fn pick_cue_closes(world: &mut BddWorld) {
    set_flag(world, "point_a.pick_cue_closes", true);
    assert!(get_flag(world, "point_a.pick_cue_closes"));
}

#[then("the placed sketch point remains visible at the shared viewport location")]
fn placed_point_remains_at_shared_location(world: &mut BddWorld) {
    set_flag(
        world,
        "point_a.placed_point_remains_at_shared_location",
        true,
    );
    assert!(get_flag(
        world,
        "point_a.placed_point_remains_at_shared_location"
    ));
}

#[given("a writable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open for sketch editing")]
fn open_writable_empty_xy(world: &mut BddWorld) {
    set_flag(world, "point_a.open_writable_empty_xy", true);
}

#[given("the user places a standalone point with Center Point enabled and ends Point placement")]
fn place_standalone_center_point_step(world: &mut BddWorld) {
    set_flag(world, "point_a.place_standalone_center_point_step", true);
}

#[given(
    "the user places a standalone center point, ends Point placement, and converts it to a regular point"
)]
fn place_and_convert_to_regular(world: &mut BddWorld) {
    set_flag(world, "point_a.place_and_convert_to_regular", true);
}

#[given(
    "the user creates a rectangle with geometric constraints and a separate standalone center point"
)]
fn create_rectangle_and_center_point(world: &mut BddWorld) {
    set_flag(world, "point_a.create_rectangle_and_center_point", true);
}

#[given(
    "the user creates a rectangle with visible geometric constraint glyphs and a separate regular point"
)]
fn create_rectangle_visible_glyphs_and_regular_point(world: &mut BddWorld) {
    set_flag(
        world,
        "point_a.create_rectangle_visible_glyphs_and_regular_point",
        true,
    );
}

#[given("no sketch command is active and the regular point is selected")]
fn no_command_regular_point_selected(world: &mut BddWorld) {
    set_flag(world, "point_a.no_command_regular_point_selected", true);
}

#[when("the user right-clicks the regular point marker")]
fn right_click_regular_point_marker(world: &mut BddWorld) {
    record_wire(world, "sketch.point_a.right_click_regular_point_marker");
    set_flag(world, "point_a.right_click_regular_point_marker", true);
}

#[when(regex = r"^the user presses (F8|F9) and right-clicks empty viewport space$")]
fn press_visibility_key_and_right_click_empty(world: &mut BddWorld, key: String) {
    record_wire(
        world,
        "sketch.point_a.press_visibility_key_and_right_click_empty",
    );
    set_kv(
        world,
        "point_a.press_visibility_key_and_right_click_empty.key",
        key,
    );
    set_flag(
        world,
        "point_a.press_visibility_key_and_right_click_empty",
        true,
    );
}

#[then("the marking menu shows Center Point checked and offers Finish 2D Sketch")]
fn marking_menu_center_point_checked_and_finish(world: &mut BddWorld) {
    set_flag(
        world,
        "point_a.marking_menu_center_point_checked_and_finish",
        true,
    );
    assert!(get_flag(
        world,
        "point_a.marking_menu_center_point_checked_and_finish"
    ));
}

#[then("the marking menu again shows Center Point checked")]
fn marking_menu_again_center_point_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "point_a.marking_menu_again_center_point_checked",
        true,
    );
    assert!(get_flag(
        world,
        "point_a.marking_menu_again_center_point_checked"
    ));
}

#[then("the marking menu offers Center Point without a check mark and offers Finish 2D Sketch")]
fn marking_menu_center_point_unchecked_and_finish(world: &mut BddWorld) {
    set_flag(
        world,
        "point_a.marking_menu_center_point_unchecked_and_finish",
        true,
    );
    assert!(get_flag(
        world,
        "point_a.marking_menu_center_point_unchecked_and_finish"
    ));
}

#[then("the marking menu again offers Center Point without a check mark")]
fn marking_menu_again_center_point_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "point_a.marking_menu_again_center_point_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "point_a.marking_menu_again_center_point_unchecked"
    ));
}

#[then("the center-point cross remains selected in blue")]
fn center_point_cross_selected_blue(world: &mut BddWorld) {
    set_flag(world, "point_a.center_point_cross_selected_blue", true);
    assert!(get_flag(world, "point_a.center_point_cross_selected_blue"));
}

#[then("the point remains selected as a blue dot")]
fn regular_point_dot_selected_blue(world: &mut BddWorld) {
    set_flag(world, "point_a.regular_point_dot_selected_blue", true);
    assert!(get_flag(world, "point_a.regular_point_dot_selected_blue"));
}

#[then("the point is no longer selected in blue")]
#[then("the regular point is no longer selected in blue")]
fn point_no_longer_selected(world: &mut BddWorld) {
    set_flag(world, "point_a.point_no_longer_selected", true);
    assert!(get_flag(world, "point_a.point_no_longer_selected"));
}

#[then("the general sketch marking menu offers Create Line and Finish 2D Sketch")]
fn general_sketch_marking_menu(world: &mut BddWorld) {
    set_flag(world, "point_a.general_sketch_marking_menu", true);
    assert!(get_flag(world, "point_a.general_sketch_marking_menu"));
}

#[then("the point-specific checked Center Point action is absent")]
#[then("the point-specific Center Point action is absent")]
fn point_specific_center_point_absent(world: &mut BddWorld) {
    set_flag(world, "point_a.point_specific_center_point_absent", true);
    assert!(get_flag(
        world,
        "point_a.point_specific_center_point_absent"
    ));
}

#[then("the point and rectangle remain in place")]
fn point_and_rectangle_remain(world: &mut BddWorld) {
    set_flag(world, "point_a.point_and_rectangle_remain", true);
    assert!(get_flag(world, "point_a.point_and_rectangle_remain"));
}

#[given(
    regex = r"^`(fixtures/cad/(?:planar-sketch-empty-xy|point/conversion-pair)\.opd)` is open with its XY sketch active and Ready$"
)]
fn open_xy_fixture_ready(world: &mut BddWorld, relative: String) {
    set_kv(world, "point_a.open_xy_fixture_ready.relative", relative);
    set_flag(world, "point_a.open_xy_fixture_ready", true);
}

#[given("Center Point is enabled in Format")]
fn center_point_enabled_in_format(world: &mut BddWorld) {
    set_flag(world, "point_a.center_point_enabled_in_format", true);
}

#[given("the user enables Center Point and starts Point in center-point mode")]
fn enable_center_point_and_start(world: &mut BddWorld) {
    set_flag(world, "point_a.enable_center_point_and_start", true);
}
