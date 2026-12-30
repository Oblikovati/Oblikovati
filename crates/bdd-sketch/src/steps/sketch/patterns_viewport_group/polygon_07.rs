// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 7) (#4306).

use super::{ops, polygon_tool};
use crate::steps::expect;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{panel_checks, trace, widget_state};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const ONE_HUNDRED_TWENTY: polygon_tool::Shape = polygon_tool::Shape {
    sides: "120",
    circumscribed: false,
};

#[then("the floating dialog closes and the status is Ready")]
fn then_dialog_closes_status_ready(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

#[then("the placed polygon remains visible")]
fn then_placed_polygon_remains(world: &mut BddWorld) {
    trace::has_result(world);
}

#[given("the user opens Polygon and selects the side-count field")]
fn given_open_polygon_select_sides(world: &mut BddWorld) {
    polygon_tool::open(world);
    ops::click_ui(world, "Sides");
    ops::press_ctrl(world, 'a');
}

#[given("Polygon is open with the side-count field selected")]
fn given_polygon_open_sides_selected(world: &mut BddWorld) {
    widget_state::has_focus(world, "Sides");
}

#[given("the user opens Polygon, selects Inscribed and enters side count 2")]
fn given_open_polygon_inscribed_2(world: &mut BddWorld) {
    polygon_tool::show_clear_places(world);
    polygon_tool::open(world);
    polygon_tool::set_mode(world, false);
    polygon_tool::set_sides(world, "2");
}

#[given("the side-count field shows 2 in red")]
fn given_sides_shows_2_red(world: &mut BddWorld) {
    panel_checks::number_is(world, "Sides", 2.0);
    ops::value_is_red(world, "Sides", true);
}

#[given(
    "the user opens Polygon, enters 121 sides, chooses a center and size point, acknowledges the range warning and leaves the too-many-edges failure open"
)]
fn given_too_many_edges_failure_open(world: &mut BddWorld) {
    polygon_tool::open(world);
    polygon_tool::set_sides(world, "121");
    polygon_tool::place(world);
    ops::dismiss_range_message(world);
}

#[given("the recorded Create Polygon too-many-edges failure is open")]
fn given_recorded_too_many_open(world: &mut BddWorld) {
    expect::text_shown(world, &["too many edges"]);
}

#[given(
    "the user opens Polygon, enters two sides, attempts placement, dismisses the range warning and cancels the resulting creation-failure dialog"
)]
fn given_rejected_two_sides_cancelled(world: &mut BddWorld) {
    polygon_tool::show_clear_places(world);
    polygon_tool::open(world);
    polygon_tool::set_sides(world, "2");
    polygon_tool::place(world);
    ops::dismiss_range_message(world);
    expect::text_shown(world, &["too few edges"]);
    ops::click_ui(world, "Cancel");
}

#[given("the MCAD Software has rejected a two-sided polygon")]
#[given("the user have cancelled the creation-failure dialog")]
fn given_rejected_two_sided_state(world: &mut BddWorld) {
    trace::is_unchanged(world);
    expect::text_absent(world, &["too few edges"]);
}

#[given("the side-count field still has 2 selected")]
fn given_sides_still_2_selected(world: &mut BddWorld) {
    panel_checks::number_is(world, "Sides", 2.0);
}

#[given("the user creates and accepts a 120-sided polygon, then exits Polygon in this session")]
fn given_created_120_and_exited(world: &mut BddWorld) {
    polygon_tool::show_clear_places(world);
    polygon_tool::draw(world, ONE_HUNDRED_TWENTY);
}

#[given("the profile created with input 120 remains")]
fn given_120_profile_remains(world: &mut BddWorld) {
    trace::has_new(world, "line", 120);
}

#[when("the user enter 121 one digit at a time")]
fn when_enter_121_digits(world: &mut BddWorld) {
    ops::type_value(world, "121");
}

#[when("the user enter digits 1, 2 and 1 individually")]
fn when_enter_1_2_1_individually(world: &mut BddWorld) {
    ops::type_value(world, "12");
    panel_checks::number_is(world, "Sides", 12.0);
    ops::value_is_red(world, "Sides", false);
    ops::type_value(world, "1");
}

#[when("the user press Tab and choose a center")]
fn when_tab_and_choose_center(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
    polygon_tool::click_center(world);
}

#[when("the user choose the recorded size point")]
fn when_choose_recorded_size(world: &mut BddWorld) {
    polygon_tool::click_size(world);
}

#[when("the user choose a center and a distinct second placement point")]
#[when("the user select the recorded center and size point")]
fn when_choose_center_and_distinct_second(world: &mut BddWorld) {
    polygon_tool::place(world);
}

#[when("the user dismiss the out-of-range dialog")]
#[when("the user dismiss that dialog")]
fn when_dismiss_range_dialog(world: &mut BddWorld) {
    ops::dismiss_range_message(world);
}

#[when("the user cancel the failure dialog")]
fn when_cancel_failure_dialog(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[when("the user replace it with digit 6")]
#[when("the user replace that value with digit 6 and inspect the field")]
fn when_replace_with_6(world: &mut BddWorld) {
    polygon_tool::set_sides(world, "6");
}

#[when("the user replace the side count with 3")]
fn when_replace_with_3(world: &mut BddWorld) {
    polygon_tool::set_sides(world, "3");
}

#[when("the user retry a size-point click")]
fn when_retry_size_click(world: &mut BddWorld) {
    polygon_tool::click_size(world);
}

#[when("the user click a distinct size-point position")]
fn when_click_distinct_size_pos(world: &mut BddWorld) {
    let [center, size] = polygon_tool::places(world);
    let other = [size[0], center[1] + (size[0] - center[0]) * 0.5];
    pick::click(world, Target::At(other));
}
