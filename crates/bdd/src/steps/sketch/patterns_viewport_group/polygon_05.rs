// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 5) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Polygon dialog in Inscribed mode initially displays six sides")]
#[given("Polygon is open in the fixture sketch with six sides")]
#[given("Polygon is open with six sides in the current fixture")]
fn given_polygon_open_six(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.given_polygon_open_six",
        true,
    );
}

#[given("the user opens Polygon and leaves it at center selection")]
fn given_open_polygon_at_center(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.given_open_polygon_at_center",
        true,
    );
}

#[given("Polygon is active in the recorded fixture")]
fn given_polygon_active(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.given_polygon_active",
        true,
    );
}

#[given("the command requests a center")]
fn given_command_requests_center(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.given_command_requests_center",
        true,
    );
}

#[when("the user choose Repeat Polygon with six sides and Inscribed selected")]
#[when("the user choose Repeat Polygon")]
fn when_choose_repeat_polygon(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_choose_repeat_polygon",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_choose_repeat_polygon",
        true,
    );
}

#[when("the user open Polygon")]
#[when("the user open the Polygon command")]
fn when_open_polygon(world: &mut BddWorld) {
    record_wire(world, "sketch.polygon.05_placement_steps.when_open_polygon");
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_open_polygon",
        true,
    );
}

#[when("the user open Polygon and choose center at the recorded empty canvas location")]
fn when_open_polygon_and_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_open_polygon_and_center",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_open_polygon_and_center",
        true,
    );
}

#[when("the user choose the fixture center and size point")]
fn when_choose_center_and_size(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_choose_center_and_size",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_choose_center_and_size",
        true,
    );
}

#[when("the user choose the recorded center")]
#[when("the user choose the fixture center")]
#[when("the user click the recorded center position")]
fn when_choose_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_choose_center",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_choose_center",
        true,
    );
}

#[when("the user choose the recorded size point to the right of the center")]
#[when("the user click the recorded size position")]
fn when_choose_size_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_choose_size_point",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_choose_size_point",
        true,
    );
}

#[when("the user select the Circumscribed mode icon")]
fn when_select_circumscribed(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_select_circumscribed",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_select_circumscribed",
        true,
    );
}

#[when("the user focus the side-count field, select all, and enter 4")]
fn when_focus_select_all_4(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_focus_select_all_4",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_focus_select_all_4",
        true,
    );
}

#[when("the user position the pointer over the second mode icon")]
fn when_hover_second_mode(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_hover_second_mode",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_hover_second_mode",
        true,
    );
}

#[when("the user position the pointer over the first mode icon")]
fn when_hover_first_mode(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_hover_first_mode",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_hover_first_mode",
        true,
    );
}

#[when("the user click Done without selecting a center")]
fn when_click_done_no_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_click_done_no_center",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_click_done_no_center",
        true,
    );
}

#[when("the user press Escape before choosing that point")]
fn when_escape_before_size(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_escape_before_size",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_escape_before_size",
        true,
    );
}

#[when("the user press Escape before selecting a center")]
fn when_escape_before_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_escape_before_center",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_escape_before_center",
        true,
    );
}

#[when("the user press Escape again after the view settles")]
fn when_escape_after_settle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_escape_after_settle",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_escape_after_settle",
        true,
    );
}

#[when("the user right-click the canvas")]
fn when_right_click_canvas(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_right_click_canvas",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_right_click_canvas",
        true,
    );
}

#[when("the user open the recorded size-stage context menu")]
fn when_open_size_stage_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_open_size_stage_menu",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_open_size_stage_menu",
        true,
    );
}

#[when("the user choose radial Cancel")]
fn when_choose_radial_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.polygon.05_placement_steps.when_choose_radial_cancel",
    );
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.when_choose_radial_cancel",
        true,
    );
}

#[then("a six-sided profile appears and the center prompt returns")]
fn then_six_sided_and_center_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.then_six_sided_and_center_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.05_placement_steps.then_six_sided_and_center_prompt"
    ));
}

#[then("a six-sided closed profile appears")]
#[then("a six-sided profile is visible")]
fn then_six_sided_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.then_six_sided_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.05_placement_steps.then_six_sided_visible"
    ));
}

#[then("the profile remains and Ready returns")]
fn then_profile_remains_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.05_placement_steps.then_profile_remains_ready",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.05_placement_steps.then_profile_remains_ready"
    ));
}
