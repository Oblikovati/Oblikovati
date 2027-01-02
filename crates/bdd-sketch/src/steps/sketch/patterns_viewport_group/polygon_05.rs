// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 5) (#4306).

use super::{ops, polygon_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::slots_modify_group::slot_variants;
use crate::steps::sketch::{panel_checks, shared, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Polygon dialog in Inscribed mode initially displays six sides")]
#[given("Polygon is open in the fixture sketch with six sides")]
#[given("Polygon is open with six sides in the current fixture")]
fn given_polygon_open_six(world: &mut BddWorld) {
    if world.find_widget("Sides").is_err() {
        polygon_tool::open(world);
    }
    panel_checks::number_is(world, "Sides", 6.0);
    expect::widget_checked(world, &["Circumscribed"], false);
}

#[given("the user opens Polygon and leaves it at center selection")]
fn given_open_polygon_at_center(world: &mut BddWorld) {
    polygon_tool::open(world);
}

#[given("Polygon is active in the recorded fixture")]
fn given_polygon_active(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], true);
}

#[given("the command requests a center")]
fn given_command_requests_center(world: &mut BddWorld) {
    expect::status(world, &["center"]);
}

#[when("the user choose Repeat Polygon with six sides and Inscribed selected")]
#[when("the user choose Repeat Polygon")]
fn when_choose_repeat_polygon(world: &mut BddWorld) {
    trace::note_start(world);
    pick::right_click(world, Target::Empty);
    annotation::choose_row(world, "Repeat Polygon");
    polygon_tool::set_shape(world, polygon_tool::SIX_INSCRIBED);
}

#[when("the user open the Polygon command")]
fn when_click_polygon_in_ribbon(world: &mut BddWorld) {
    // The pointer stays on the button, thus the ribbon shows its tooltip.
    shared::open_ribbon_tool(world, "Sketch", "Polygon");
}

#[when("the user open Polygon")]
fn when_open_polygon(world: &mut BddWorld) {
    polygon_tool::open(world);
}

#[when("the user open Polygon and choose center at the recorded empty canvas location")]
fn when_open_polygon_and_center(world: &mut BddWorld) {
    polygon_tool::open(world);
    polygon_tool::click_center(world);
}

#[when("the user choose the fixture center and size point")]
fn when_choose_center_and_size(world: &mut BddWorld) {
    polygon_tool::place(world);
}

#[when("the user choose the recorded center")]
#[when("the user choose the fixture center")]
#[when("the user click the recorded center position")]
fn when_choose_center(world: &mut BddWorld) {
    polygon_tool::click_center(world);
}

#[when("the user choose the recorded size point to the right of the center")]
#[when("the user click the recorded size position")]
fn when_choose_size_point(world: &mut BddWorld) {
    polygon_tool::click_size(world);
}

#[when("the user select the Circumscribed mode icon")]
fn when_select_circumscribed(world: &mut BddWorld) {
    polygon_tool::set_mode(world, true);
}

#[when("the user focus the side-count field, select all, and enter 4")]
fn when_focus_select_all_4(world: &mut BddWorld) {
    polygon_tool::set_sides(world, "4");
}

#[when("the user position the pointer over the second mode icon")]
fn when_hover_second_mode(world: &mut BddWorld) {
    let shown = world.hover_widget("Circumscribed");
    shown.unwrap_or_else(|cause| panic!("Circumscribed icon: {cause}"));
}

#[when("the user position the pointer over the first mode icon")]
fn when_hover_first_mode(world: &mut BddWorld) {
    let shown = world.hover_widget("Inscribed");
    shown.unwrap_or_else(|cause| panic!("Inscribed icon: {cause}"));
}

#[when("the user click Done without selecting a center")]
fn when_click_done_no_center(world: &mut BddWorld) {
    // The panel has no Done. Cancel ends the command, as for the other steps with Done.
    ops::click_ui(world, "Cancel");
}

#[when("the user press Escape before choosing that point")]
fn when_escape_before_size(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user press Escape before selecting a center")]
fn when_escape_before_center(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user press Escape again after the view settles")]
fn when_escape_after_settle(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user right-click the canvas")]
fn when_right_click_canvas(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
}

#[when("the user open the recorded size-stage context menu")]
fn when_open_size_stage_menu(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
}

#[when("the user choose radial Cancel")]
fn when_choose_radial_cancel(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("a six-sided profile appears and the center prompt returns")]
fn then_six_sided_and_center_prompt(world: &mut BddWorld) {
    trace::has_new(world, "line", 6);
    expect::status(world, &["center"]);
}

#[then("a six-sided closed profile appears")]
#[then("a six-sided profile is visible")]
fn then_six_sided_visible(world: &mut BddWorld) {
    trace::has_new(world, "line", 6);
}

#[then("the profile remains and Ready returns")]
fn then_profile_remains_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    if slot_variants::has_arc_slot_command(world) {
        return slot_variants::arc_slot_drawn(world);
    }
    trace::has_new(world, "line", 6);
}
